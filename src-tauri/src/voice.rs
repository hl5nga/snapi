//! 음성 입력(⌥⇧V). 누르면 녹음하고, 다시 누르면(길게 눌렀으면 떼면) 받아 적어 커서 자리에 넣는다.
//! Enter 는 누르지 않는다. 음성은 기기 밖으로 보내지 않고, 설정에서 켠 경우에만 받아쓴 글을 Gemini 로 다듬는다.
use crate::{
    apple, english,
    i18n::tr,
    keychain, selection,
    settings::{Provider, VoiceTidy, FN_KEY},
    voice_history::{command, Command},
    show_failure, show_panel, translator, AppState, Panel, TRAY,
};
use std::{
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Mutex, OnceLock,
    },
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// 이보다 오래 누르고 있다가 떼면 녹음을 끝낸다.
const HOLD: Duration = Duration::from_millis(600);
const CANCEL: &str = "Escape";
/// 듣는 동안 누르면 받아쓴 글을 번역창으로 보낸다
const TRANSLATE: &str = "KeyT";
/// 한 번에 말할 수 있는 길이. 되면 거기까지 받아 적는다.
const LONGEST: Duration = Duration::from_secs(120);
/// 끝나기 전에 알리는 시간. Indicator.swift 의 남은 초도 같은 값이다.
const WARNING: Duration = Duration::from_secs(10);
/// 목록이 떠 있는 동안에만 가로채는 숫자 키
const PICKS: [&str; crate::voice_history::LISTED] = ["Digit1", "Digit2", "Digit3", "Digit4", "Digit5"];
/// 고르지 않으면 목록을 닫는다. 숫자 키를 오래 붙잡지 않는다.
const LIST_TIME: Duration = Duration::from_secs(10);

/// 화면 아래에 떠 있는 기록 목록
pub struct List {
    id: u64,
    origin: Option<selection::Origin>,
    items: Vec<String>,
}

#[derive(Default)]
pub enum Phase {
    #[default]
    Idle,
    Recording {
        since: Instant,
        origin: Option<selection::Origin>, // 말을 시작할 때 앞에 있던 앱
    },
    Working,
}

fn hangul(c: char) -> bool {
    ('가'..='힣').contains(&c)
}

/// 앞말 없이는 쓸 수 없는 말. 이 말 앞에서는 문장이 끝나지 않는다.
const LEANING: [&str; 17] = [
    "거", "거지", "거야", "거예요", "거죠", "거니", "거냐", "건지", "건데", "건가", "걸", "걸까", "걸로", "것", "것은", "것이", "것도",
];

/// 뒤의 말을 꾸미는 끝(는, 던, 받침 ㄴ·ㄹ)
fn modifies(c: char) -> bool {
    c == '는' || c == '던' || (hangul(c) && matches!((c as u32 - '가' as u32) % 28, 4 | 8))
}

/// "어떻게 되는? 거지"처럼 꾸미는 말과 그 뒤의 말 사이에서 쉬면 찍히는 부호를 지운다.
fn join_leaning(text: &str) -> String {
    let words: Vec<&str> = text.split(' ').collect();
    let mut out = Vec::with_capacity(words.len());
    for (at, &word) in words.iter().enumerate() {
        let next = words.get(at + 1).map(|w| w.trim_end_matches(|c: char| !c.is_alphanumeric()));
        let cut = word
            .strip_suffix(['?', '.', ','])
            .filter(|w| w.chars().last().is_some_and(modifies) && next.is_some_and(|n| LEANING.contains(&n)));
        out.push(cut.unwrap_or(word));
    }
    out.join(" ")
}

/// 낱말 중간에 잠깐 쉬면 인식기가 그 자리에 점을 찍는다("통.과"). 띄어쓰기 없이 한글 사이에 낀 점은
/// 지우고, 문장 끝 글자 뒤라면 띄어쓰기를 넣는다.
pub fn mend_breaks(text: &str) -> String {
    let text: Vec<char> = text.chars().collect();
    let mut out = String::new();
    for (at, &c) in text.iter().enumerate() {
        let between = c == '.' && at > 0 && hangul(text[at - 1]) && text.get(at + 1).is_some_and(|&n| hangul(n));
        if !between {
            out.push(c);
        } else if "다요죠까".contains(text[at - 1]) {
            out.push_str(". ");
        }
    }
    join_leaning(&out)
}

/// 한글이 있으면 영어로, 없으면 한국어로 번역한다.
fn translation_target(text: &str) -> &'static str {
    if text.chars().any(hangul) {
        "English"
    } else {
        "Korean"
    }
}

/// 단축키를 눌렀거나 메뉴에서 골랐을 때
pub fn press(app: &AppHandle) {
    let state = app.state::<AppState>();
    let recording = match *state.voice.lock().unwrap() {
        Phase::Working => return,
        Phase::Recording { .. } => true,
        Phase::Idle => false,
    };
    if recording {
        finish(app, false);
    } else {
        begin(app);
    }
}

pub fn release(app: &AppHandle) {
    let held = matches!(*app.state::<AppState>().voice.lock().unwrap(), Phase::Recording { since, .. } if since.elapsed() >= HOLD);
    if held {
        finish(app, false);
    }
}

static FN_ON: AtomicBool = AtomicBool::new(false);
static FN_STARTED: AtomicBool = AtomicBool::new(false); // 이번에 누른 Fn 이 녹음을 시작했는지
static APP: OnceLock<AppHandle> = OnceLock::new();

/// 음성 입력 단축키가 Fn 일 때만 켠다.
pub fn watch_fn(app: &AppHandle, on: bool) {
    FN_ON.store(on, Ordering::SeqCst);
    if on {
        APP.get_or_init(|| app.clone());
        apple::fn_watch(fn_event);
    }
}

extern "C" fn fn_event(kind: i32) {
    let Some(app) = APP.get().filter(|_| FN_ON.load(Ordering::SeqCst)) else { return };
    match kind {
        0 => {
            let idle = matches!(*app.state::<AppState>().voice.lock().unwrap(), Phase::Idle);
            FN_STARTED.store(idle, Ordering::SeqCst);
            press(app);
        }
        1 => release(app),
        // Fn+방향키, Fn+Delete 처럼 조합으로 쓴 것이면 방금 시작한 녹음을 버린다.
        _ => {
            if FN_STARTED.swap(false, Ordering::SeqCst) {
                cancel(app);
            }
        }
    }
}

fn begin(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.busy.load(Ordering::SeqCst) {
        return;
    }
    if !selection::ensure_permission() {
        return show_failure(app, tr(
            "받아쓴 글을 넣으려면 권한이 필요합니다.\n개인정보 보호 및 보안 > 기기 제어 및 데이터 접근(이전 macOS: 손쉬운 사용)에서 Snapi를 허용하세요.",
            "Permission is needed to type for you.\nAllow Snapi in Privacy & Security > Device Control and Data Access (Accessibility on older macOS).",
            "Cần quyền để nhập chữ.\nHãy cho phép Snapi trong Quyền riêng tư & Bảo mật > Điều khiển thiết bị và truy cập dữ liệu (macOS cũ: Trợ năng).",
        ), Some(translator::Fix::Accessibility));
    }
    // 목록이 떠 있었으면 닫고 바로 듣는다. 표시는 숨기지 않고 그대로 바꾼다.
    let listed = app.state::<AppState>().voice_list.lock().unwrap().take().is_some();
    // 알림이나 결과 창 때문에 Snapi 가 앞에 있으면 원래 앱에 초점을 돌려준다.
    // 그렇지 않으면 받아쓴 글을 넣을 곳을 잃는다.
    let shown = |label| app.get_webview_window(label).is_some_and(|w| w.is_visible().unwrap_or(false));
    let ours = shown("main") || (selection::origin().is_none() && !shown("settings") && !shown("practice"));
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    #[cfg(target_os = "macos")]
    if ours {
        let _ = app.hide();
    }
    let _ = ours;
    let origin = selection::origin(); // 아직 None 이면 말이 끝날 때 다시 본다
    {
        let settings = state.settings.lock().unwrap();
        apple::voice_language(settings.voice_fixed(), settings.voice_locale());
    }
    if state.settings.lock().unwrap().voice_tidy == VoiceTidy::Gemini {
        tauri::async_runtime::spawn(translator::warm_tidy());
    }
    if let Err(failure) = apple::voice_start() {
        if listed {
            mark(app, Mark::Hidden, "");
            sync_keys(app);
        }
        return show_panel(app, Panel::Failure(failure));
    }
    let since = Instant::now();
    *state.voice.lock().unwrap() = Phase::Recording { since, origin };
    sound(app, 0);
    watch_time(app, since);
    show_status(app, tr("● 듣는 중", "● Listening", "● Đang nghe"));
    mark(app, Mark::Listening, tr("듣는 중 · T 번역", "Listening · T translates", "Đang nghe · T để dịch"));
    sync_keys(app);
}

/// 끝나기 10초 전에 알리고, 시간이 다 되면 받아 적는다. 그 전에 끝난 녹음은 건드리지 않는다.
fn watch_time(app: &AppHandle, started: Instant) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let same = |app: &AppHandle| {
            matches!(*app.state::<AppState>().voice.lock().unwrap(), Phase::Recording { since, .. } if since == started)
        };
        tokio::time::sleep(LONGEST - WARNING).await;
        if !same(&app) {
            return;
        }
        sound(&app, 2);
        mark(&app, Mark::Ending, tr("{}초 남음", "{}s left", "Còn {} giây"));
        tokio::time::sleep(WARNING).await;
        if same(&app) {
            finish(&app, false);
        }
    });
}

/// Esc: 녹음을 버린다.
pub fn cancel(app: &AppHandle) {
    {
        let state = app.state::<AppState>();
        let mut phase = state.voice.lock().unwrap();
        if !matches!(*phase, Phase::Recording { .. }) {
            return;
        }
        *phase = Phase::Idle;
    }
    apple::voice_cancel();
    show_status(app, "");
    mark(app, Mark::Hidden, "");
    sync_keys(app);
}

fn finish(app: &AppHandle, translate: bool) {
    let state = app.state::<AppState>();
    let origin = match std::mem::replace(&mut *state.voice.lock().unwrap(), Phase::Working) {
        Phase::Recording { origin, .. } => origin.or_else(selection::origin),
        other => {
            *state.voice.lock().unwrap() = other;
            return;
        }
    };
    sync_keys(app);
    // 말하는 중에 입력 소스를 바꿨을 수 있어 끝날 때의 언어로 받아 적는다.
    let language = apple::voice_locale();
    show_status(app, tr("… 받아쓰는 중", "… Transcribing", "… Đang chuyển thành chữ"));
    mark(app, Mark::Working, tr("받아쓰는 중", "Transcribing", "Đang chép"));
    let settings = state.settings.lock().unwrap().clone();
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let heard = tauri::async_runtime::spawn_blocking(move || apple::voice_stop(language)).await;
        // 기록을 부르는 말이면 다듬지 않고 바로 처리한다.
        if let Ok(Ok(raw)) = &heard {
            if let Some(command) = command(raw) {
                show_status(&app, "");
                run(&app, origin, command).await;
                *app.state::<AppState>().voice.lock().unwrap() = Phase::Idle;
                return;
            }
        }
        match heard {
            // T 로 끝냈으면 입력하지 않고 번역창으로 보낸다. 다듬기와 원어 표시는 하지 않는다.
            Ok(Ok(raw)) if translate && raw.chars().any(char::is_alphanumeric) => {
                let raw = mend_breaks(&raw);
                app.state::<AppState>().voice_history.lock().unwrap().push(raw.clone());
                crate::refresh_tray(&app);
                let target = translation_target(&raw);
                crate::translate_spoken(&app, raw, target);
            }
            Ok(Ok(raw)) if raw.chars().any(char::is_alphanumeric) => {
                let raw = mend_breaks(&raw);
                let mut text = raw.clone();
                let mut problem = None;
                if settings.voice_english {
                    let heard = raw.clone();
                    let converted = tauri::async_runtime::spawn_blocking(move || english::convert(&heard, apple::english_words)).await;
                    match converted {
                        Ok(Some(converted)) => text = converted,
                        _ => problem = Some(tr(
                            "영어 단어를 바꾸지 못했습니다. 영어 번역 언어팩을 확인하세요.",
                            "Couldn’t write English words. Check the English translation language.",
                            "Không chuyển được từ tiếng Anh. Hãy kiểm tra gói ngôn ngữ tiếng Anh.",
                        ).to_string()),
                    }
                }
                if settings.voice_tidy == VoiceTidy::Gemini {
                    show_status(&app, tr("… 다듬는 중", "… Tidying", "… Đang chỉnh"));
                    mark(&app, Mark::Working, tr("다듬는 중", "Tidying", "Đang chỉnh"));
                    let key = keychain::read(Provider::Gemini);
                    if key.is_empty() {
                        problem = Some(tr("Gemini API 키가 없습니다.", "There is no Gemini API key.", "Chưa có khóa API Gemini.").to_string());
                    } else {
                        match translator::tidy(&text, &key, &settings).await {
                            Ok(tidied) => text = tidied,
                            Err(e) => problem = Some(e),
                        }
                    }
                }
                app.state::<AppState>().voice_history.lock().unwrap().push(text.clone());
                crate::refresh_tray(&app);
                put(&app, origin, text, problem).await;
            }
            // 아무 말도 하지 않았으면 창을 띄우지 않고 조용히 끝낸다. 입력 칸은 그대로다.
            Ok(Ok(_)) => {}
            Ok(Err(failure)) => show_panel(&app, Panel::Failure(failure)),
            Err(_) => {}
        }
        *app.state::<AppState>().voice.lock().unwrap() = Phase::Idle;
        show_status(&app, "");
        mark(&app, Mark::Hidden, "");
    });
}

/// "이전 거", "목록"처럼 기록을 부르는 말
async fn run(app: &AppHandle, origin: Option<selection::Origin>, command: Command) {
    let state = app.state::<AppState>();
    let none = tr("받아쓴 기록이 없습니다", "Nothing dictated yet", "Chưa có nội dung nào");
    match command {
        Command::Recall(back) => {
            let found = state.voice_history.lock().unwrap().get(back);
            match found {
                Some(text) => {
                    mark(app, Mark::Hidden, "");
                    put(app, origin, text, None).await;
                }
                // 기록은 있는데 그만큼 앞의 것이 없을 때
                None if state.voice_history.lock().unwrap().get(1).is_some() => mark(app, Mark::Notice, tr(
                    "그만큼 앞의 기록이 없습니다",
                    "Nothing that far back",
                    "Không có nội dung xa đến thế",
                )),
                None => mark(app, Mark::Notice, none),
            }
        }
        Command::List => {
            let items = state.voice_history.lock().unwrap().recent();
            if items.is_empty() {
                mark(app, Mark::Notice, none);
            } else {
                open_list(app, origin, items);
            }
        }
    }
}

static LISTS: AtomicU64 = AtomicU64::new(0);

fn open_list(app: &AppHandle, origin: Option<selection::Origin>, items: Vec<String>) {
    let id = LISTS.fetch_add(1, Ordering::SeqCst) + 1;
    APP.get_or_init(|| app.clone());
    // 한 줄에 하나씩 보낸다.
    let lines: Vec<String> = items.iter().map(|item| item.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
    *app.state::<AppState>().voice_list.lock().unwrap() = Some(List { id, origin, items });
    apple::indicator_picks(picked);
    mark(app, Mark::List, &lines.join("\n"));

    sync_keys(app);

    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(LIST_TIME).await;
        let still = app.state::<AppState>().voice_list.lock().unwrap().as_ref().is_some_and(|list| list.id == id);
        if still {
            close_list(&app);
        }
    });
}

/// 목록을 닫고 가로채던 키를 돌려놓는다. 닫은 목록을 돌려준다.
fn close_list(app: &AppHandle) -> Option<List> {
    let list = app.state::<AppState>().voice_list.lock().unwrap().take()?;
    mark(app, Mark::Hidden, "");
    sync_keys(app);
    Some(list)
}

fn pick(app: &AppHandle, index: usize) {
    let Some(mut list) = close_list(app) else { return };
    if index >= list.items.len() {
        return;
    }
    let text = list.items.swap_remove(index);
    let app = app.clone();
    tauri::async_runtime::spawn(async move { put(&app, list.origin, text, None).await });
}

/// 목록의 줄을 눌렀을 때
extern "C" fn picked(index: i32) {
    if let (Some(app), Ok(index)) = (APP.get(), usize::try_from(index)) {
        pick(app, index);
    }
}

/// 말을 시작한 앱이 아직 앞이면 커서 자리에 넣고, 아니면 클립보드에 둔다.
async fn put(app: &AppHandle, origin: Option<selection::Origin>, text: String, problem: Option<String>) {
    let busy = &app.state::<AppState>().busy;
    let pasted = match origin {
        Some(origin) if !busy.swap(true, Ordering::SeqCst) => {
            let text = text.clone();
            let pasted = tauri::async_runtime::spawn_blocking(move || selection::insert(origin.pid, &text))
                .await
                .unwrap_or(false);
            busy.store(false, Ordering::SeqCst);
            pasted
        }
        _ => false,
    };
    if !pasted {
        selection::copy_text(&text);
        note(app, tr(
            "붙여 넣지 못해 복사했습니다. ⌘V 로 붙여 넣으세요.",
            "Couldn’t paste. The text is copied; paste with ⌘V.",
            "Không dán được. Đã sao chép, hãy dán bằng ⌘V.",
        ).into(), text);
        return;
    }
    sound(app, 1);
    if let Some(problem) = problem {
        let summary = tr("일부를 처리하지 못하고 넣었습니다.", "Typed, but not fully processed.", "Đã nhập nhưng chưa xử lý hết.");
        note(app, format!("{summary} {problem}"), String::new());
    }
}

fn note(app: &AppHandle, summary: String, preview: String) {
    let id = crate::flow::begin(&app.state::<AppState>());
    show_panel(app, Panel::Note { summary, preview, tools: false, page: None });
    crate::hide_later(app.clone(), id);
}

/// 설정에서 끄지 않았으면 효과음을 낸다. 0 시작, 1 완료, 2 시간 임박
fn sound(app: &AppHandle, kind: i32) {
    if app.state::<AppState>().settings.lock().unwrap().voice_sound {
        apple::sound(kind);
    }
}

#[derive(Clone, Copy)]
enum Mark {
    Hidden,
    Listening,
    Working,
    Notice, // 잠깐 알리고 사라진다
    List,   // 받아쓴 기록
    Ending, // 말할 시간이 곧 끝난다
}

/// 화면 아래의 표시. 색은 설정의 테마를 따른다.
fn mark(app: &AppHandle, mark: Mark, label: &str) {
    let theme = app.state::<AppState>().settings.lock().unwrap().theme;
    let theme = serde_json::to_value(theme).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_default();
    let quiet = tr("소리가 안 들려요", "Can’t hear you", "Không nghe thấy");
    let extra = match mark {
        Mark::List if app.state::<AppState>().settings.lock().unwrap().voice_shortcut == FN_KEY => tr(
            "숫자·클릭으로 넣기 · Fn 다시 말하기 · Esc 닫기",
            "Number or click to type · Fn to speak · Esc to close",
            "Số hoặc bấm để nhập · Fn để nói · Esc để đóng",
        ),
        Mark::List => tr(
            "숫자·클릭으로 넣기 · 음성 키로 다시 말하기 · Esc 닫기",
            "Number or click to type · voice key to speak · Esc to close",
            "Số hoặc bấm để nhập · phím nói để nói · Esc để đóng",
        ),
        _ => quiet,
    };
    apple::indicator(mark as i32, &theme, label, extra);
}

/// 초점을 건드리지 않도록 메뉴 막대 아이콘 옆에 상태를 보여준다.
fn show_status(app: &AppHandle, text: &str) {
    let text = text.to_string();
    let target = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(tray) = target.tray_by_id(TRAY) {
            let _ = tray.set_title(Some(text));
        }
    });
}

/// Esc 는 녹음 중이거나 목록이 떠 있을 때만, 숫자 키는 목록이 떠 있을 때만 가로챈다.
/// 등록과 해제의 순서가 엇갈리지 않도록 지금 상태를 보고 한 번에 맞춘다.
/// 단축키 처리 안에서 바로 바꾸면 멈출 수 있어 뒤로 넘긴다.
fn sync_keys(app: &AppHandle) {
    static ORDER: Mutex<()> = Mutex::new(());
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let _order = ORDER.lock().unwrap();
        let state = app.state::<AppState>();
        let rows = state.voice_list.lock().unwrap().as_ref().map_or(0, |list| list.items.len());
        let recording = matches!(*state.voice.lock().unwrap(), Phase::Recording { .. });
        let keys = app.global_shortcut();
        for key in PICKS.iter().chain([&CANCEL, &TRANSLATE]) {
            let _ = keys.unregister(*key);
        }
        if recording {
            let _ = keys.on_shortcut(TRANSLATE, |app, _, event| {
                if event.state == ShortcutState::Pressed {
                    finish(app, true);
                }
            });
        }
        if recording || rows > 0 {
            let _ = keys.on_shortcut(CANCEL, |app, _, event| {
                if event.state == ShortcutState::Pressed && close_list(app).is_none() {
                    cancel(app);
                }
            });
        }
        for (index, key) in PICKS.iter().take(rows).enumerate() {
            let _ = keys.on_shortcut(*key, move |app, _, event| {
                if event.state == ShortcutState::Pressed {
                    pick(app, index);
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn korean_goes_to_english_and_the_rest_to_korean() {
        assert_eq!(translation_target("이번 sprint에서 fix 합시다."), "English");
        assert_eq!(translation_target("Let's meet at 3."), "Korean");
    }

    #[test]
    fn dots_left_by_a_pause_inside_a_word_are_removed() {
        assert_eq!(mend_breaks("테스트가 통.과했습니다."), "테스트가 통과했습니다.");
        assert_eq!(mend_breaks("끝났습니다.그리고"), "끝났습니다. 그리고");
        assert_eq!(mend_breaks("버전 1.2, main.rs, 네. 맞아요."), "버전 1.2, main.rs, 네. 맞아요.");
    }

    #[test]
    fn marks_before_a_word_that_needs_the_one_before_it_are_removed() {
        assert_eq!(mend_breaks("처음 시작하면 어떻게 되는? 거지 문제 없나?"), "처음 시작하면 어떻게 되는 거지 문제 없나?");
        assert_eq!(mend_breaks("이게 맞을. 걸까?"), "이게 맞을 걸까?");
        for kept in ["어디 있어? 거기 말고.", "정말 되는? 그럼 좋지.", "끝났어? 거지 같네.", "그렇게 됐다. 것보다 말이야."] {
            assert_eq!(mend_breaks(kept), kept);
        }
    }
}
