mod apple;
#[cfg(any(test, not(target_os = "macos")))]
mod barcode;
mod basket;
mod capture;
mod chatgpt;
mod clip;
mod codes;
mod columns;
mod flow;
mod history;
mod i18n;
mod list;
mod local;
mod page;
mod save;
mod selection;
mod settings;
mod todo;
mod translator;
mod update;
mod voice;
mod english;
mod voice_history;
mod practice;
#[cfg(windows)]
#[path = "windows/ocr.rs"]
mod ocr;
#[cfg(any(test, windows))]
#[path = "windows/ocr_text.rs"]
mod ocr_text;

use i18n::tr;
use settings::{FN_KEY, VOICE_BACKUP, keychain, Auth, Engine, Provider, Settings, Theme};
use std::{
    path::PathBuf,
    str::FromStr,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Mutex,
    },
};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, PhysicalPosition, State, WindowEvent,
};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_dialog::DialogExt as _;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use translator::{Config, Failure, Fix, Input, Task, Translation};

/// 결과 창에 보여줄 상태
#[derive(Clone, Default, serde::Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "lowercase")]
enum Panel {
    #[default]
    Loading,
    Success(Translation),
    Failure(Failure),
    /// 짧은 알림. preview 가 비어 있으면 읽는 중. tools 면 글을 이어서 다룰 수 있다.
    Note { summary: String, preview: String, tools: bool, page: Option<PageSteps> },
}

/// 본문 범위를 넓히거나 좁힐 수 있는지
#[derive(Clone, Copy, serde::Serialize)]
struct PageSteps {
    wider: bool,
    narrower: bool,
    table: bool, // 본문이 아니라 표
}

/// "다시 시도"가 할 일
#[derive(Clone)]
enum Retry {
    Start(Action),      // 선택·캡처부터
    // 읽어 둔 내용을 다시 번역
    Translate(flow::Job),
}

const TRAY: &str = "tray";

struct AppState {
    path: PathBuf,
    settings: Mutex<Settings>,
    panel: Mutex<Panel>,
    retry: Mutex<Option<Retry>>,
    busy: AtomicBool,
    request: AtomicU64, // 새 요청이 오면 이전 결과는 버린다
    task: Mutex<Option<tauri::async_runtime::JoinHandle<()>>>, // 진행 중인 번역
    history: Mutex<history::History<flow::Entry>>,
    notice: Mutex<Option<Notice>>,
    source: Mutex<Option<Source>>, // 교체하기가 돌아갈 곳
    page: Mutex<Option<page::Levels>>, // 가져온 본문 후보
    view: Mutex<Option<View>>, // 결과 창에 보이는 복사 내용
    basket: Mutex<Vec<Vec<clip::Block>>>, // 더 담기 목록. 메모리에만 둔다
    codes: Mutex<Vec<codes::Code>>,
    todos: Mutex<Vec<todo::Todo>>, // 마지막으로 뽑은 할 일
    update: Mutex<Option<String>>, // 받을 수 있는 새 버전
    saving: AtomicBool, // 저장 창이 떠 있다
    voice: Mutex<voice::Phase>,
    voice_history: Mutex<voice_history::History>,
    voice_list: Mutex<Option<voice::List>>, // 화면 아래에 기록 목록이 떠 있을 때
}

#[derive(Clone)]
enum View {
    Capture(Vec<clip::Block>),
    Basket,
}

#[derive(Clone)]
struct Source {
    origin: selection::Origin,
    text: String,
    writing: bool, // 내 번역 언어로 쓴 글을 보낼 언어로 옮기는 중
}

impl Source {
    /// 읽는 글이 아니라 보낼 글인지
    fn composing(&self) -> bool {
        self.writing || self.origin.editable == Some(true)
    }
}

#[derive(Clone, Copy)]
enum Action {
    Text,
    Refine, // 선택한 글을 번역 없이 다듬는다
    Image,
    Copy, // 화면 영역의 글자를 클립보드로
    Page, // 마우스 아래 웹 페이지의 본문
    More, // 영역을 읽어 담기 목록에 더한다
    Voice, // 음성 입력
}

/// 번역 언어 목록. 앞은 설정 값, 뒤는 그 언어로 쓴 이름.
const LANGUAGES: [(&str, &str); 5] = [
    ("Korean", "한국어"),
    ("English", "English"),
    ("Vietnamese", "Tiếng Việt"),
    ("Japanese", "日本語"),
    ("Simplified Chinese", "中文(简体)"),
];

fn language_name(language: &str) -> &str {
    match language {
        "Korean" => tr("한국어", "Korean", "Tiếng Hàn"),
        "English" => tr("영어", "English", "Tiếng Anh"),
        "Vietnamese" => tr("베트남어", "Vietnamese", "Tiếng Việt"),
        "Japanese" => tr("일본어", "Japanese", "Tiếng Nhật"),
        "Simplified Chinese" => tr("중국어(간체)", "Chinese (Simplified)", "Tiếng Trung (giản thể)"),
        other => other,
    }
}

/// 결과 창 제목: "영어 → 한국어"
fn panel_title(panel: &Panel, language: &str) -> String {
    match panel {
        Panel::Success(t) if t.draft => tr("다듬기", "Refine", "Trau chuốt").into(),
        Panel::Success(t) => match &t.source {
            Some(source) => format!("{source} → {}", language_name(&t.target)),
            None => format!("→ {}", language_name(&t.target)),
        },
        Panel::Loading => format!("→ {}", language_name(language)),
        Panel::Failure(_) => tr("번역", "Translation", "Bản dịch").into(),
        Panel::Note { page: Some(_), .. } => tr("본문", "Page Text", "Nội dung trang").into(),
        Panel::Note { tools: true, .. } => tr("글자 복사", "Copy Text", "Sao chép chữ").into(),
        Panel::Note { .. } => tr("번역", "Translation", "Bản dịch").into(),
    }
}

fn show_panel(app: &AppHandle, panel: Panel) {
    // 복사 알림은 붙여 넣을 앱에서 초점을 뺏지 않는다.
    // 본문은 읽어야 하므로 초점을 받는다.
    let quiet = matches!(panel, Panel::Note { page: None, .. });
    *app.state::<AppState>().panel.lock().unwrap() = panel.clone();
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let language = app.state::<AppState>().settings.lock().unwrap().language.clone();
    let _ = window.set_title(&panel_title(&panel, &language));
    let _ = app.emit_to("main", "panel", panel);
    if !window.is_visible().unwrap_or(false) {
        place_near_mouse(app, &window);
        #[cfg(target_os = "macos")]
        let _ = app.show(); // "다시 시도"에서 숨긴 앱을 되돌린다
        let _ = window.show();
    }
    if !quiet {
        let _ = window.set_focus();
    }
}

/// 마우스 근처에 띄우되 화면 밖으로 나가지 않게 한다.
fn place_near_mouse(app: &AppHandle, window: &tauri::WebviewWindow) {
    let Ok(mouse) = app.cursor_position() else {
        return;
    };
    let Ok(size) = window.outer_size() else {
        return;
    };
    let Ok(Some(monitor)) = app.monitor_from_point(mouse.x, mouse.y) else {
        return;
    };
    let (origin, area) = (monitor.position(), monitor.size());
    let max_x = origin.x as f64 + area.width as f64 - size.width as f64;
    let max_y = origin.y as f64 + area.height as f64 - size.height as f64;
    let x = (mouse.x + 12.0).min(max_x).max(origin.x as f64);
    let y = (mouse.y + 12.0).min(max_y).max(origin.y as f64);
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

fn show_practice(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(practice::WINDOW) {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn show_settings(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn show_failure(app: &AppHandle, message: &str, fix: Option<Fix>) {
    show_panel(app, Panel::Failure(Failure { message: message.into(), fix, engine: None }));
}

/// 설정 창을 열 때 보여줄 화면과 이유
#[derive(Clone, serde::Serialize)]
struct Notice {
    pane: &'static str,
    message: String,
}

fn show_settings_for(app: &AppHandle, pane: &'static str, message: String) {
    *app.state::<AppState>().notice.lock().unwrap() = Some(Notice { pane, message });
    show_settings(app);
    let _ = app.emit_to("settings", "notice", ());
}

fn missing_key_notice(app: &AppHandle) {
    let message = tr(
        "API 키를 입력하거나 로그인하세요. 번역 엔진이 AI 모델로 되어 있습니다.",
        "Enter an API key or sign in. The translation engine is set to AI model.",
        "Hãy nhập khóa API hoặc đăng nhập. Công cụ dịch đang là Mô hình AI.",
    );
    show_settings_for(app, "translate", message.into());
}

#[tauri::command]
fn take_notice(state: State<AppState>) -> Option<Notice> {
    state.notice.lock().unwrap().take()
}

/// 번역에 쓸 API 키. AI 방식인데 키가 없으면 설정 창을 열고 None.
fn api_key_or_settings(app: &AppHandle, settings: &Settings) -> Option<String> {
    if settings.engine == Engine::Apple {
        return Some(String::new());
    }
    if settings.uses_subscription() {
        // access token 은 요청 직전에 받아 온다.
        if chatgpt::signed_in() {
            return Some(String::new());
        }
        missing_key_notice(app);
        return None;
    }
    let key = keychain::read(settings.provider);
    if key.is_empty() {
        missing_key_notice(app);
        return None;
    }
    Some(key)
}

fn start(app: &AppHandle, action: Action) {
    // 음성 입력은 누를 때마다 녹음을 시작하거나 끝내는 별도의 흐름이다.
    if matches!(action, Action::Voice) {
        return voice::press(app);
    }
    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap().clone();
    // 글자 복사는 기기에서만 처리해 API 키가 필요 없다. 다듬기는 형식을 고른 뒤에 확인한다.
    let api_key = if matches!(action, Action::Copy | Action::Page | Action::More | Action::Refine) {
        String::new()
    } else {
        match api_key_or_settings(app, &settings) {
            Some(key) => key,
            None => return,
        }
    };
    *state.retry.lock().unwrap() = Some(Retry::Start(action));
    match action {
        Action::Text | Action::Refine | Action::Page if !selection::ensure_permission() => {
            return show_failure(app, tr(
                "선택한 텍스트를 읽을 수 없습니다.\n개인정보 보호 및 보안 > 기기 제어 및 데이터 접근(이전 macOS: 손쉬운 사용)에서 Snapi를 허용하세요.",
                "Can’t read the selected text.\nAllow Snapi in Privacy & Security > Device Control and Data Access (Accessibility on older macOS).",
                "Không đọc được văn bản đã chọn.\nHãy cho phép Snapi trong Quyền riêng tư & Bảo mật > Điều khiển thiết bị và truy cập dữ liệu (macOS cũ: Trợ năng).",
            ), Some(Fix::Accessibility));
        }
        Action::Image | Action::Copy | Action::More if !capture::ensure_permission() => {
            return show_failure(app, tr(
                "화면을 캡처할 수 없습니다.\n개인정보 보호 및 보안 > 화면 및 시스템 오디오 녹음에서 Snapi를 허용한 뒤 앱을 다시 실행하세요.",
                "Can’t capture the screen.\nAllow Snapi in Privacy & Security > Screen & System Audio Recording, then restart the app.",
                "Không chụp được màn hình.\nHãy cho phép Snapi trong Quyền riêng tư & Bảo mật > Bản ghi âm thanh hệ thống & màn hình rồi mở lại ứng dụng.",
            ), Some(Fix::Screen));
        }
        _ => {}
    }
    if state.busy.swap(true, Ordering::SeqCst) {
        return;
    }
    let id = flow::begin(&state);
    let _ = app.emit_to("main", "quiet", ()); // 읽던 소리를 멈춘다
    state.history.lock().unwrap().archive(); // 이전 결과의 이미지와 교체할 곳은 잊는다
    *state.source.lock().unwrap() = None;
    *state.view.lock().unwrap() = None;
    state.codes.lock().unwrap().clear();
    // 결과 창이 뜨기 전에, 글을 선택한 앱을 기억한다.
    let origin = matches!(action, Action::Text | Action::Refine).then(selection::origin).flatten();
    // 마우스 위치는 결과 창이 움직이기 전에 읽는다.
    let mouse = matches!(action, Action::Page).then(page::mouse).flatten();
    if matches!(action, Action::Image | Action::Copy | Action::Page | Action::More) {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.hide(); // 결과 창이 캡처를 가리지 않게
        }
    }

    let app = app.clone();
    if matches!(action, Action::Page) {
        tauri::async_runtime::spawn(page_and_show(app, mouse, id));
        return;
    }
    tauri::async_runtime::spawn(async move {
        let handle = app.clone();
        let input = tauri::async_runtime::spawn_blocking(move || match action {
            Action::Text | Action::Refine => selection::read().map(Input::Text),
            Action::Image | Action::Copy | Action::More => capture::select_region(&handle).map(Input::Image),
            Action::Page | Action::Voice => None,
        })
        .await
        .ok()
        .flatten();
        let state = app.state::<AppState>();
        state.busy.store(false, Ordering::SeqCst);

        let Some(input) = input else {
            if matches!(action, Action::Text) {
                show_failure(&app, tr(
                    "선택한 텍스트가 없습니다.\n텍스트를 선택한 뒤 다시 시도하세요. 이미지 속 글자는 ‘화면 영역 번역’을 사용하세요.",
                    "No text is selected.\nSelect text and try again. For text in images, use Translate Screen Area.",
                    "Chưa chọn văn bản.\nChọn văn bản rồi thử lại. Với chữ trong ảnh, hãy dùng “Dịch vùng màn hình”.",
                ), Some(Fix::Capture));
            }
            if matches!(action, Action::Refine) {
                show_failure(&app, tr(
                    "선택한 글이 없습니다.\n다듬을 글을 선택한 뒤 다시 시도하세요.",
                    "No text is selected.\nSelect the text to refine and try again.",
                    "Chưa chọn văn bản.\nChọn văn bản cần trau chuốt rồi thử lại.",
                ), None);
            }
            if matches!(action, Action::More) {
                show_basket(&app); // 담기를 그만두면 지금까지 담은 것을 보여준다
            }
            return; // 영역 선택은 Esc 로 취소한 것
        };

        if let (Action::Copy | Action::More, Input::Image(png)) = (action, &input) {
            copy_and_show(app.clone(), png.clone(), id, matches!(action, Action::More)).await;
            return;
        }
        if let (Action::Refine, Input::Text(text)) = (action, &input) {
            if flow::is_current(&app, id) {
                *state.source.lock().unwrap() = origin.map(|origin| Source { origin, text: text.clone(), writing: true });
                flow::show_draft(&app, text.clone());
            }
            return;
        }
        let mut settings = settings;
        let mut chosen = None;
        if let Input::Text(text) = &input {
            let writing = translator::written_in(text, &settings.language);
            if let Some(origin) = origin {
                if writing {
                    let language = settings.send_languages.get(&origin.app).unwrap_or(&settings.send_language).clone();
                    settings.language = language.clone();
                    chosen = Some(language);
                }
                *state.source.lock().unwrap() = Some(Source { origin, text: text.clone(), writing });
            }
        }
        flow::launch(&app, flow::Job::new(input, chosen), settings, api_key, id);
    });
}

/// 음성으로 받아쓴 글을 번역창으로 보낸다. 바꿔 넣을 선택 글이 없으므로 결과를 보여주기만 한다.
fn translate_spoken(app: &AppHandle, text: String, target: &str) {
    let state = app.state::<AppState>();
    let mut settings = state.settings.lock().unwrap().clone();
    settings.language = target.into();
    let Some(api_key) = api_key_or_settings(app, &settings) else { return };
    let id = flow::begin(&state);
    let _ = app.emit_to("main", "quiet", ()); // 읽던 소리를 멈춘다
    state.history.lock().unwrap().archive();
    *state.source.lock().unwrap() = None;
    *state.view.lock().unwrap() = None;
    state.codes.lock().unwrap().clear();
    let chosen = Some(settings.language.clone());
    flow::launch(app, flow::Job::new(Input::Text(text), chosen), settings, api_key, id);
}

/// 마우스 아래 페이지의 본문을 클립보드에 넣고 보여준다.
async fn page_and_show(app: AppHandle, mouse: Option<(f64, f64)>, id: u64) {
    let levels = tauri::async_runtime::spawn_blocking(move || {
        // 시작할 곳을 선택해 두었으면 거기서부터 가져온다.
        let selected = selection::read();
        mouse.and_then(|point| page::read(point, selected.as_deref()))
    })
        .await
        .ok()
        .flatten();
    let state = app.state::<AppState>();
    state.busy.store(false, Ordering::SeqCst);
    if state.request.load(Ordering::SeqCst) != id {
        return;
    }
    let found = levels.is_some();
    *state.page.lock().unwrap() = levels;
    if found {
        show_page(&app);
    } else {
        show_failure(&app, tr(
            "본문을 찾지 못했습니다.\n웹 페이지의 글 위에 마우스를 올리고 다시 누르세요. 그림 속 글자는 ‘화면 영역 글자 복사’를 사용하세요.",
            "No article text found.\nPoint at text on a web page and try again. For text in images, use Copy Text from Screen Area.",
            "Không tìm thấy nội dung.\nĐưa chuột lên chữ trên trang web rồi thử lại. Với chữ trong ảnh, hãy dùng “Sao chép chữ từ vùng màn hình”.",
        ), None);
    }
}

/// 복사한 표의 크기를 알리는 문구
fn table_summary(rows: usize, columns: usize) -> String {
    match i18n::current().code() {
        "ko" => format!("✓ 표를 복사했습니다 ({rows}행 × {columns}열)"),
        "vi" => format!("✓ Đã sao chép bảng ({rows} hàng × {columns} cột)"),
        _ => format!("✓ Table copied ({rows} rows × {columns} columns)"),
    }
}

/// 웹 페이지에서 가져온 표를 클립보드에 넣고 보여준다.
fn show_table(app: &AppHandle, blocks: Vec<clip::Block>, steps: PageSteps, cut: bool) {
    let target = app.clone();
    let _ = app.run_on_main_thread(move || {
        if !clip::write(&blocks) {
            return show_failure(&target, tr(
                "클립보드에 복사하지 못했습니다.",
                "Could not copy to the clipboard.",
                "Không sao chép được vào bộ nhớ tạm.",
            ), None);
        }
        let (rows, columns) = clip::table_size(&blocks).unwrap_or_default();
        let mut summary = table_summary(rows, columns);
        if cut {
            summary.push_str(tr(
                " · 표가 커서 앞부분만 가져왔습니다",
                " · The table is large, so only the first part was copied",
                " · Bảng quá lớn nên chỉ lấy được phần đầu",
            ));
        }
        show_panel(&target, Panel::Note { summary, preview: clip::plain(&blocks), tools: true, page: Some(steps) });
    });
}

fn show_page(app: &AppHandle) {
    let Some(levels) = app.state::<AppState>().page.lock().unwrap().clone() else {
        return;
    };
    let Some(text) = levels.texts.get(levels.at).cloned() else {
        return;
    };
    let steps = PageSteps {
        wider: levels.at + 1 < levels.texts.len(),
        narrower: levels.at > 0,
        table: levels.at == 0 && levels.table.is_some(),
    };
    let blocks = levels.table.filter(|_| steps.table).map(|rows| vec![clip::Block { text: None, rows: Some(rows) }]);
    // 표면 화면에서 읽은 표처럼 저장하고 더 담을 수 있다.
    *app.state::<AppState>().view.lock().unwrap() = blocks.clone().map(View::Capture);
    if let Some(blocks) = blocks {
        return show_table(app, blocks, steps, levels.cut);
    }
    let target = app.clone();
    // 클립보드는 메인 스레드에서 쓴다.
    let _ = app.run_on_main_thread(move || {
        selection::copy_text(&text);
        let count = text.chars().count();
        let summary = match i18n::current().code() {
            "ko" if levels.selected => format!("✓ 선택한 곳부터 복사했습니다 ({count}자)"),
            "vi" if levels.selected => format!("✓ Đã sao chép từ chỗ đã chọn ({count} ký tự)"),
            _ if levels.selected => format!("✓ Copied from your selection ({count} characters)"),
            "ko" => format!("✓ 본문을 복사했습니다 ({count}자)"),
            "vi" => format!("✓ Đã sao chép nội dung ({count} ký tự)"),
            _ => format!("✓ Page text copied ({count} characters)"),
        };
        show_panel(&target, Panel::Note { summary, preview: text, tools: true, page: Some(steps) });
    });
}

/// 본문 범위를 한 단계 넓히거나(1) 좁힌다(-1).
#[tauri::command]
fn page_step(app: AppHandle, state: State<AppState>, step: i32) {
    if let Some(levels) = state.page.lock().unwrap().as_mut() {
        let at = levels.at as i64 + i64::from(step.signum());
        levels.at = at.clamp(0, levels.texts.len() as i64 - 1) as usize;
    }
    show_page(&app);
}

/// 영역의 글과 표를 클립보드에 넣고 잠깐 알려준다. `more` 면 담기 목록에 더한다.
async fn copy_and_show(app: AppHandle, png: Vec<u8>, id: u64, more: bool) {
    show_panel(
        &app,
        Panel::Note {
            summary: tr("글자를 읽는 중…", "Reading text…", "Đang đọc chữ…").into(),
            preview: String::new(),
            tools: true,
            page: None,
        },
    );
    let result = tauri::async_runtime::spawn_blocking(move || (apple::extract(&png), apple::codes(&png))).await;
    let state = app.state::<AppState>();
    if state.request.load(Ordering::SeqCst) != id {
        return;
    }
    let (result, found) = match result {
        Ok(pair) => pair,
        Err(e) => return show_failure(&app, &e.to_string(), None),
    };
    let blocks = match result {
        Ok(blocks) => clip::tidy(blocks),
        // 글은 없고 코드만 있는 영역
        Err(_) if !found.is_empty() => code_blocks(&found),
        Err(message) => return show_failure(&app, &message, None),
    };
    let code_preview = found.iter().map(codes::Code::display).collect::<Vec<_>>().join("\n\n");
    *state.codes.lock().unwrap() = found;
    if more {
        let mut basket = state.basket.lock().unwrap();
        if !blocks.is_empty() && basket.len() < basket::LIMIT {
            basket.push(blocks);
        }
        drop(basket);
        refresh_tray(&app);
        return show_basket(&app);
    }
    *state.view.lock().unwrap() = Some(View::Capture(blocks.clone()));
    // 클립보드는 메인 스레드에서 쓴다.
    let target = app.clone();
    let _ = app.run_on_main_thread(move || {
        if !blocks.is_empty() && !clip::write(&blocks) {
            return show_failure(&target, tr(
                "클립보드에 복사하지 못했습니다.",
                "Could not copy to the clipboard.",
                "Không sao chép được vào bộ nhớ tạm.",
            ), None);
        }
        let summary = match clip::table_size(&blocks) {
            Some((rows, columns)) => table_summary(rows, columns),
            None if blocks.is_empty() => tr("코드를 읽었습니다", "Code found", "Đã đọc mã").into(),
            None => tr("✓ 글자를 복사했습니다", "✓ Text copied", "✓ Đã sao chép chữ").into(),
        };
        let preview = if blocks.is_empty() { code_preview } else { clip::plain(&blocks) };
        show_panel(&target, Panel::Note { summary, preview, tools: true, page: None });
        hide_later(target.clone(), id);
    });
}

/// 코드만 읽었을 때 복사·담기에 쓸 글. 비밀번호가 있는 코드는 자동으로 복사하지 않는다.
fn code_blocks(found: &[codes::Code]) -> Vec<clip::Block> {
    found
        .iter()
        .filter(|c| c.password().is_none())
        .map(|c| clip::Block { text: Some(c.value.clone()), rows: None })
        .collect()
}

/// 결과 창에 보이는 복사 내용
fn viewed_blocks(state: &AppState) -> Option<Vec<clip::Block>> {
    match state.view.lock().unwrap().clone()? {
        View::Capture(blocks) => Some(blocks),
        View::Basket => Some(basket::merge(&state.basket.lock().unwrap())),
    }
}

fn show_basket(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (count, blocks) = {
        let basket = state.basket.lock().unwrap();
        (basket.len(), basket::merge(&basket))
    };
    if count == 0 {
        *state.view.lock().unwrap() = None;
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.hide();
        }
        return;
    }
    *state.view.lock().unwrap() = Some(View::Basket);
    let summary = match i18n::current().code() {
        "ko" => format!("{count}개 담음"),
        "vi" => format!("Đã gom {count} mục"),
        _ => format!("{count} collected"),
    };
    show_panel(app, Panel::Note { summary, preview: clip::plain(&blocks), tools: true, page: None });
}

/// 메뉴 막대에서 담기 목록을 연다.
fn open_basket(app: &AppHandle) {
    let state = app.state::<AppState>();
    flow::begin(&state);
    *state.source.lock().unwrap() = None;
    state.codes.lock().unwrap().clear();
    show_basket(app);
}

#[derive(serde::Serialize)]
struct Copied {
    table: bool,
    /// 담기 목록이면 항목마다 첫 줄
    items: Vec<String>,
    /// 더 담을 수 있다
    room: bool,
}

#[tauri::command]
fn get_copied(state: State<AppState>) -> Option<Copied> {
    let view = state.view.lock().unwrap().clone()?;
    let blocks = viewed_blocks(&state)?;
    let basket = state.basket.lock().unwrap();
    let items = match view {
        View::Capture(_) => Vec::new(),
        View::Basket => basket
            .iter()
            .map(|b| clip::plain(b).lines().next().unwrap_or("").replace('\t', " · ").chars().take(60).collect())
            .collect(),
    };
    Some(Copied { table: clip::table_size(&blocks).is_some(), items, room: basket.len() < basket::LIMIT })
}

#[tauri::command]
fn add_more(app: AppHandle, state: State<AppState>) {
    let view = state.view.lock().unwrap().clone();
    match view {
        // 지금 보는 것부터 담고 다음 영역을 고른다.
        Some(View::Capture(blocks)) if !blocks.is_empty() => {
            let mut basket = state.basket.lock().unwrap();
            if basket.len() < basket::LIMIT {
                basket.push(blocks);
            }
        }
        Some(_) => {}
        None => return,
    }
    refresh_tray(&app);
    start(&app, Action::More);
}

/// 담은 항목을 지우거나(`up` = false) 한 칸 위로 올린다.
#[tauri::command]
fn edit_basket(app: AppHandle, state: State<AppState>, index: usize, up: bool) {
    {
        let mut basket = state.basket.lock().unwrap();
        if index >= basket.len() {
            return;
        }
        if !up {
            basket.remove(index);
        } else if index > 0 {
            basket.swap(index, index - 1);
        }
    }
    refresh_tray(&app);
    show_basket(&app);
}

#[tauri::command]
fn clear_basket(app: AppHandle, state: State<AppState>) {
    state.basket.lock().unwrap().clear();
    refresh_tray(&app);
    show_basket(&app);
}

/// 표의 칸이 나뉘도록 두 형식으로 다시 복사한다. 메인 스레드의 동기 명령이다.
#[tauri::command]
fn copy_copied(state: State<AppState>) -> bool {
    viewed_blocks(&state).is_some_and(|blocks| !blocks.is_empty() && clip::write(&blocks))
}

/// 저장 위치를 묻고 표를 저장한다. 취소하면 None.
#[tauri::command]
async fn save_table(app: AppHandle, excel: bool) -> Result<Option<String>, String> {
    let state = app.state::<AppState>();
    let Some(blocks) = viewed_blocks(&state) else {
        return Ok(None);
    };
    let (extension, kind) = if excel { ("xlsx", "Excel") } else { ("csv", "CSV") };
    ask_and_save(&app, extension, kind, move |path| save::save(&blocks, excel, path)).await
}

/// 저장할 곳을 묻고 `write` 로 쓴다. 저장한 파일 이름을 돌려주고, 취소하면 None.
async fn ask_and_save(
    app: &AppHandle,
    extension: &str,
    kind: &str,
    write: impl FnOnce(&std::path::Path) -> Result<(), String> + Send + 'static,
) -> Result<Option<String>, String> {
    let state = app.state::<AppState>();
    if state.saving.swap(true, Ordering::SeqCst) {
        return Ok(None);
    }
    #[cfg(windows)]
    let now = today().replace('-', "");
    #[cfg(not(windows))]
    let now = date("+%Y%m%d-%H%M");
    let name = format!("Snapi-{now}.{extension}");
    let mut dialog = app.dialog().file().set_file_name(&name).add_filter(kind, &[extension]);
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    let result = tauri::async_runtime::spawn_blocking(move || {
        let Some(path) = dialog.blocking_save_file() else {
            return Ok(None);
        };
        let path = path.into_path().map_err(|e| e.to_string())?;
        write(&path)?;
        Ok(path.file_name().map(|n| n.to_string_lossy().into_owned()))
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));
    state.saving.store(false, Ordering::SeqCst);
    result
}

fn picked_todos(state: &AppState, picked: &[usize]) -> Vec<todo::Todo> {
    let todos = state.todos.lock().unwrap();
    picked.iter().filter_map(|i| todos.get(*i).cloned()).collect()
}

/// 고른 할 일을 체크리스트나 표로 복사한다. 메인 스레드의 동기 명령이다.
#[tauri::command]
fn copy_todos(state: State<AppState>, picked: Vec<usize>, table: bool) {
    let todos = picked_todos(&state, &picked);
    if todos.is_empty() {
        return;
    }
    if !table {
        return selection::copy_text(&todo::checklist(&todos));
    }
    let blocks = [todo::table(&todos)];
    if !clip::write(&blocks) {
        selection::copy_text(&clip::plain(&blocks)); // Windows 는 탭으로 나눈 글만
    }
}

/// 고른 할 일 가운데 기한이 있는 것을 캘린더 파일로 저장한다. 캘린더에 넣는 것은 사용자가 한다.
#[tauri::command]
async fn save_calendar(app: AppHandle, picked: Vec<usize>) -> Result<Option<String>, String> {
    let todos = picked_todos(&app.state::<AppState>(), &picked);
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut seed = [0u8; 8];
    getrandom::getrandom(&mut seed).map_err(|e| e.to_string())?;
    let Some(file) = todo::ics(&todos, stamp, &format!("{:016x}", u64::from_ne_bytes(seed))) else {
        return Ok(None);
    };
    ask_and_save(&app, "ics", "iCalendar", move |path| std::fs::write(path, file).map_err(|e| e.to_string())).await
}

#[tauri::command]
fn get_codes(state: State<AppState>) -> Vec<codes::View> {
    state.codes.lock().unwrap().iter().map(codes::Code::view).collect()
}

/// 코드 하나(또는 모두)를 복사한다. 비밀번호는 webview 를 거치지 않는다.
#[tauri::command]
fn copy_code(state: State<AppState>, index: Option<usize>, password: bool) {
    let found = state.codes.lock().unwrap().clone();
    let text = match index.map(|i| found.get(i)) {
        Some(Some(code)) if password => code.password().unwrap_or_default(),
        Some(Some(code)) => code.copy_text(),
        Some(None) => return,
        None => found.iter().map(codes::Code::copy_text).collect::<Vec<_>>().join("\n"),
    };
    if !text.is_empty() {
        selection::copy_text(&text);
    }
}

/// 사용자가 눌렀을 때만 http/https 주소를 연다.
#[tauri::command]
fn open_code(state: State<AppState>, index: usize) {
    let url = state.codes.lock().unwrap().get(index).and_then(codes::Code::url);
    if let Some(url) = url {
        open_url(url.as_str());
    }
}

/// 사용자가 창을 누르지도, 마우스를 올려 두지도 않으면 잠시 뒤 닫는다.
fn hide_later(app: AppHandle, id: u64) {
    tauri::async_runtime::spawn(async move {
        let mut seconds = 8;
        loop {
            let _ = tauri::async_runtime::spawn_blocking(move || std::thread::sleep(std::time::Duration::from_secs(seconds))).await;
            if app.state::<AppState>().request.load(Ordering::SeqCst) != id {
                return;
            }
            let Some(window) = app.get_webview_window("main") else {
                return;
            };
            if app.state::<AppState>().saving.load(Ordering::SeqCst) {
                seconds = 2;
                continue;
            }
            if window.is_focused().unwrap_or(false) {
                return;
            }
            if !pointer_over(&app, &window) {
                let _ = window.hide();
                return;
            }
            seconds = 2;
        }
    });
}

fn pointer_over(app: &AppHandle, window: &tauri::WebviewWindow) -> bool {
    let (Ok(mouse), Ok(origin), Ok(size)) = (app.cursor_position(), window.outer_position(), window.outer_size()) else {
        return false;
    };
    let (x, y) = (mouse.x - f64::from(origin.x), mouse.y - f64::from(origin.y));
    (0.0..f64::from(size.width)).contains(&x) && (0.0..f64::from(size.height)).contains(&y)
}

const PROVIDERS: [(&str, Provider); 3] = [
    ("claude", Provider::Claude),
    ("gemini", Provider::Gemini),
    ("chatgpt", Provider::ChatGpt),
];

/// 그 AI 를 지금 쓸 수 있으면 인증 방식을 돌려준다. 설정한 방식을 먼저 본다.
fn ai_auth(settings: &Settings, provider: Provider) -> Option<Auth> {
    let key = || (!keychain::read(provider).is_empty()).then_some(Auth::Key);
    if provider != Provider::ChatGpt {
        return key();
    }
    let plan = || chatgpt::signed_in().then_some(Auth::Subscription);
    match settings.chatgpt_auth {
        Auth::Subscription => plan().or_else(key),
        Auth::Key => key().or_else(plan),
    }
}

/// 이번 번역에만 쓸 엔진을 설정에 얹는다.
fn use_engine(settings: &mut Settings, engine: &str) {
    if engine == "apple" {
        settings.engine = Engine::Apple;
        return;
    }
    let Some(&(_, provider)) = PROVIDERS.iter().find(|(name, _)| *name == engine) else {
        return;
    };
    settings.engine = Engine::Ai;
    settings.provider = provider;
    if let Some(auth) = ai_auth(settings, provider) {
        settings.chatgpt_auth = auth;
    }
}

/// 결과 창에서 고를 수 있는 번역 엔진. AI 는 설정한 것이 먼저 온다.
#[tauri::command]
fn get_engines(state: State<AppState>) -> Vec<&'static str> {
    let settings = state.settings.lock().unwrap().clone();
    let apple = apple::available().then_some("apple");
    apple.into_iter().chain(ai_engines(&settings)).collect()
}

/// 지금 쓸 수 있는 AI. 설정한 것이 먼저 온다.
fn ai_engines(settings: &Settings) -> Vec<&'static str> {
    let mut ai: Vec<_> = PROVIDERS.iter().filter(|(_, p)| ai_auth(settings, *p).is_some()).collect();
    ai.sort_by_key(|(_, p)| *p != settings.provider);
    ai.into_iter().map(|(name, _)| *name).collect()
}

/// 번역문을 다듬을 엔진. 보고 있는 번역의 엔진을 따르고, Apple 이면 기기 내 모델을 먼저 쓴다.
fn refine_engine(settings: &Settings, shown: &str) -> Option<&'static str> {
    let mut settings = settings.clone();
    use_engine(&mut settings, shown);
    if uses_local_model(&settings, None) {
        return Some("apple");
    }
    ai_engines(&settings).first().copied()
}

/// 다듬기 메뉴: 글을 보낼 엔진과 사용자가 추가한 형식
#[derive(serde::Serialize)]
struct RefineMenu {
    engine: Option<&'static str>,
    custom: Vec<String>,
}

#[tauri::command]
fn get_refine(state: State<AppState>) -> RefineMenu {
    let settings = state.settings.lock().unwrap().clone();
    let shown = match &*state.panel.lock().unwrap() {
        Panel::Success(t) => t.engine.clone(),
        _ => String::new(),
    };
    RefineMenu { engine: refine_engine(&settings, &shown), custom: settings.styles.into_iter().map(|s| s.name).collect() }
}

/// 쓰는 중에 고른 언어는 앱별로 기억한다.
fn remember_send_language(state: &AppState, language: &str) {
    let source = state.source.lock().unwrap().clone();
    let Some(source) = source.filter(|s| s.writing) else {
        return;
    };
    let mut settings = state.settings.lock().unwrap();
    settings.send_languages.insert(source.origin.app, language.to_string());
    let _ = settings.save(&state.path);
}

/// 결과 창의 번역문을 원래 선택한 곳에 바꿔 넣는다. 못 하면 클립보드에 둔다.
#[tauri::command]
async fn replace_selection(app: AppHandle) {
    let state = app.state::<AppState>();
    let translation = match &*state.panel.lock().unwrap() {
        Panel::Success(t) if t.replaceable => t.translation.clone(),
        _ => return,
    };
    let Some(source) = state.source.lock().unwrap().take() else {
        return; // 한 번만 바꾼다
    };
    if state.busy.swap(true, Ordering::SeqCst) {
        return;
    }
    flow::begin(&state);
    state.history.lock().unwrap().archive();
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    #[cfg(target_os = "macos")]
    let _ = app.hide(); // 초점을 원래 앱에 돌려준다

    let text = translation.clone();
    let replaced = tauri::async_runtime::spawn_blocking(move || {
        selection::replace(source.origin.pid, &source.text, &text)
    })
    .await
    .unwrap_or(false);
    state.busy.store(false, Ordering::SeqCst);
    if replaced {
        return; // 바뀐 글이 그 자리에 보이므로 알림으로 초점을 건드리지 않는다
    }
    selection::copy_text(&translation);
    let id = flow::begin(&state);
    let paste = if cfg!(windows) { "Ctrl+V" } else { "⌘V" };
    show_panel(&app, Panel::Note {
        summary: tr(
            "바꾸지 못해 결과를 복사했습니다. {} 로 붙여 넣으세요.",
            "Couldn’t replace. The result is copied; paste with {}.",
            "Không thay thế được. Đã sao chép kết quả, hãy dán bằng {}.",
        ).replace("{}", paste),
        preview: translation,
        tools: false,
        page: None,
    });
    hide_later(app.clone(), id);
}

/// 요약·할 일·다듬기에 쓸 AI. 번역 엔진이 Apple 이어도 저장해 둔 키나 로그인이 있으면 쓴다.
/// `engine` 은 결과 창에서 고른 AI.
async fn ai_config(app: &AppHandle, settings: &Settings, engine: Option<&str>) -> Result<Config, Failure> {
    let picked = PROVIDERS.iter().find(|(name, _)| Some(*name) == engine).map(|(_, p)| *p);
    let chosen = picked
        .into_iter()
        .chain([settings.provider])
        .chain(PROVIDERS.iter().map(|(_, p)| *p))
        .find_map(|provider| ai_auth(settings, provider).map(|auth| (provider, auth)));
    let Some((provider, auth)) = chosen else {
        let need = tr(
            "요약, 할 일, 다듬기는 AI 모델이 필요합니다. 번역 엔진을 AI 모델로 바꿔 키를 저장하거나 로그인하세요. 그 뒤 Apple 번역으로 돌려도 됩니다.",
            "Summaries, tasks and refining need an AI model. Set the engine to AI model and save a key or sign in. You can switch back to Apple afterwards.",
            "Tóm tắt, tìm việc và trau chuốt cần mô hình AI. Chọn công cụ Mô hình AI rồi lưu khóa hoặc đăng nhập. Sau đó có thể chuyển lại Apple.",
        );
        // 키 없이 쓸 방법이 있으면 함께 알려준다.
        let local = match apple::model_status() {
            "off" => tr(
                " 시스템 설정에서 Apple Intelligence 를 켜면 키 없이도 쓸 수 있습니다.",
                " Or turn on Apple Intelligence in System Settings to use them without a key.",
                " Hoặc bật Apple Intelligence trong Cài đặt hệ thống để dùng mà không cần khóa.",
            ),
            "preparing" => tr(
                " 이 Mac 의 Apple Intelligence 모델이 준비되면 키 없이도 쓸 수 있습니다.",
                " Once this Mac’s Apple Intelligence model is ready, you won’t need a key.",
                " Khi mô hình Apple Intelligence trên máy này sẵn sàng, bạn không cần khóa.",
            ),
            _ => "",
        };
        show_settings_for(app, "translate", format!("{need}{local}"));
        return Err(String::new().into());
    };
    let mut settings = settings.clone();
    settings.provider = provider;
    settings.engine = Engine::Ai;
    settings.chatgpt_auth = auth;
    let api_key = if settings.uses_subscription() { String::new() } else { keychain::read(provider) };
    let api_key = flow::access_key(&settings, api_key).await.map_err(Failure::from)?;
    Ok(Config::new(&settings, api_key))
}

#[derive(serde::Serialize)]
struct Extra {
    text: String,
    engine: &'static str,
    truncated: bool,
    tone: Option<settings::Tone>, // 번역일 때만
    target: String,               // 글의 언어. 소리 내어 읽을 때 쓴다
    todos: Option<Vec<todo::Todo>>, // 할 일일 때만
}

/// 요약·할 일을 기기 내 모델로 할지. 고르지 않았으면 번역 엔진을 따른다.
fn uses_local_model(settings: &Settings, engine: Option<&str>) -> bool {
    match engine {
        Some(engine) => engine == "apple",
        None => {
            apple::model_status() == "ready"
                && (settings.engine == Engine::Apple || PROVIDERS.iter().all(|(_, p)| ai_auth(settings, *p).is_none()))
        }
    }
}

/// 요약·할 일에 고를 수 있는 엔진
#[tauri::command]
fn get_task_engines(state: State<AppState>) -> Vec<&'static str> {
    let settings = state.settings.lock().unwrap().clone();
    let local = (apple::model_status() == "ready").then_some("apple");
    let ai = PROVIDERS.iter().filter(|(_, p)| ai_auth(&settings, *p).is_some()).map(|(name, _)| *name);
    local.into_iter().chain(ai).collect()
}

/// Windows 의 영역 선택 창이 고른 영역을 알린다.
#[tauri::command]
fn finish_capture(app: AppHandle, area: Option<serde_json::Value>) {
    #[cfg(windows)]
    capture::win::finish(&app, area.and_then(|a| serde_json::from_value(a).ok()));
    #[cfg(not(windows))]
    let _ = (app, area);
}

/// 지금 결과의 글로 요약하거나 할 일을 뽑는다. 다시 캡처하지 않는다.
#[tauri::command]
async fn run_task(app: AppHandle, task: Option<Task>, tone: Option<settings::Tone>, engine: Option<String>) -> Result<Extra, String> {
    let state = app.state::<AppState>();
    let text = match &*state.panel.lock().unwrap() {
        Panel::Success(t) if !t.original.is_empty() => t.original.clone(),
        Panel::Success(t) => t.translation.clone(),
        Panel::Note { preview, tools: true, .. } => preview.clone(),
        _ => String::new(),
    };
    if text.is_empty() {
        return Err(String::new());
    }
    let id = state.request.load(Ordering::SeqCst);
    let settings = state.settings.lock().unwrap().clone();
    let Some(task) = task else {
        let mut settings = settings;
        if let Some(engine) = &engine {
            use_engine(&mut settings, engine); // 저장하지 않는다
        }
        return flow::translate_below(&app, text, settings, tone, id).await;
    };
    let system = translator::task_system(task, &text, &settings, &today());
    let (engine, replies, truncated) = if uses_local_model(&settings, engine.as_deref()) {
        let (app, text) = (app.clone(), text.clone());
        let result = tauri::async_runtime::spawn_blocking(move || {
            local::analyze(task, &text, &system, || flow::is_current(&app, id))
        });
        let (replies, truncated) = result.await.map_err(|e| e.to_string())??;
        ("apple", replies, truncated)
    } else {
        let config = ai_config(&app, &settings, engine.as_deref()).await.map_err(|e| e.message)?;
        let engine = config.provider.name();
        let (reply, truncated) = translator::analyze(text.clone(), config, &system).await.map_err(|e| e.message)?;
        (engine, vec![reply], truncated)
    };
    if !flow::is_current(&app, id) {
        return Err(String::new()); // 그사이 다른 결과가 떴다
    }
    let mut extra = Extra { text: String::new(), engine, truncated, tone: None, target: settings.language, todos: None };
    if task == Task::Summary {
        extra.text = replies.concat();
        return Ok(extra);
    }
    let lists: Option<Vec<_>> = replies.iter().map(|reply| todo::parse(reply, &text)).collect();
    let Some(lists) = lists else {
        return Err(tr(
            "할 일 목록을 읽지 못했습니다. 다시 시도하거나 더 적은 글로 해 보세요.",
            "Couldn’t read the task list. Try again or use less text.",
            "Không đọc được danh sách việc. Hãy thử lại hoặc dùng ít văn bản hơn.",
        )
        .into());
    };
    let todos = lists.concat();
    *state.todos.lock().unwrap() = todos.clone();
    extra.todos = Some(todos);
    Ok(extra)
}

/// 기본 브라우저나 시스템 설정으로 연다. 주소는 호출하는 쪽에서 검사한다.
fn open_url(url: &str) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (verb, target) = (wide("open"), wide(url));
        unsafe {
            ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), target.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL);
        }
    }
    #[cfg(not(windows))]
    let _ = std::process::Command::new("/usr/bin/open").arg(url).status();
}

/// 새 버전이 있는지 확인하고 메뉴에 표시한다.
#[tauri::command]
async fn check_update(app: AppHandle) -> Result<Option<String>, String> {
    let found = update::check().await?;
    *app.state::<AppState>().update.lock().unwrap() = found.clone();
    refresh_tray(&app);
    Ok(found)
}

#[tauri::command]
fn open_download() {
    open_url(update::PAGE);
}

/// 켠 직후와 하루에 한 번 확인한다. 설정에서 끌 수 있고, 실패하면 조용히 넘어간다.
fn watch_updates(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(10));
        loop {
            if app.state::<AppState>().settings.lock().unwrap().check_updates {
                let _ = tauri::async_runtime::block_on(check_update(app.clone()));
            }
            std::thread::sleep(std::time::Duration::from_secs(24 * 60 * 60));
        }
    });
}

fn today() -> String {
    #[cfg(windows)]
    {
        let mut now = unsafe { std::mem::zeroed() };
        unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut now) };
        format!("{:04}-{:02}-{:02}", now.wYear, now.wMonth, now.wDay)
    }
    #[cfg(not(windows))]
    date("+%Y-%m-%d (%A)")
}

#[cfg(not(windows))]
fn date(format: &str) -> String {
    std::process::Command::new("/bin/date")
        .arg(format)
        .env("LC_ALL", "C")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

/// 열 수 있는 곳은 정해진 시스템 설정 화면뿐이다.
#[tauri::command]
fn open_system_settings(app: AppHandle, pane: Fix) {
    // 요청한 적이 있어야 권한 목록에 앱이 나타난다.
    match pane {
        Fix::Accessibility => _ = selection::ensure_permission(),
        Fix::Screen => _ = capture::ensure_permission(),
        Fix::Settings => return show_settings(&app),
        _ => {}
    }
    let url = match pane {
        Fix::Accessibility => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
        }
        Fix::Screen => "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture",
        Fix::Microphone => "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone",
        Fix::Language => "x-apple.systempreferences:com.apple.Localization-Settings.extension",
        Fix::Intelligence => "x-apple.systempreferences:com.apple.Siri-Settings.extension",
        Fix::Capture | Fix::Settings | Fix::Image => return, // 시스템 설정 화면이 없는 동작
    };
    open_url(url);
}

#[tauri::command]
fn restart_app(app: AppHandle) {
    app.restart();
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    accessibility: bool,
    screen: bool,
    pack: &'static str,
    pack_source: &'static str,
    model: &'static str, // 기기 내 모델
}

/// 언어팩 확인은 메인 스레드를 막으면 안 되어 async 로 둔다.
#[tauri::command]
async fn get_status(language: String) -> Result<Status, String> {
    let (pack_source, pack) =
        tauri::async_runtime::spawn_blocking(move || apple::pack_status(&language))
            .await
            .map_err(|e| e.to_string())?;
    Ok(Status {
        accessibility: selection::has_permission(),
        screen: capture::has_permission(),
        pack,
        pack_source,
        model: apple::model_status(),
    })
}

/// 결과 창 크기를 내용에 맞춘다. 화면의 80% 를 넘지 않는다.
#[tauri::command]
fn fit_window(app: AppHandle, width: f64, height: f64) {
    if let Some(window) = app.get_webview_window("main") {
        let (widest, limit) = match window.current_monitor() {
            Ok(Some(monitor)) => {
                let area = monitor.work_area().size.to_logical::<f64>(monitor.scale_factor());
                (area.width * 0.95, area.height * 0.8)
            }
            _ => (680.0, 640.0),
        };
        let size = tauri::LogicalSize::new(width.clamp(420.0, widest.max(420.0)), height.clamp(180.0, limit.max(360.0)));
        let _ = window.set_size(size);
        keep_on_screen(&window);
    }
}

/// 설정 창 높이를 선택한 화면의 내용에 맞춘다. 너비는 그대로.
#[tauri::command]
fn fit_settings(app: AppHandle, height: f64) {
    if let Some(window) = app.get_webview_window("settings") {
        let limit = match window.current_monitor() {
            Ok(Some(monitor)) => f64::from(monitor.work_area().size.height) / monitor.scale_factor(),
            _ => 700.0,
        };
        // 사이드바의 항목이 다 보이는 높이는 남긴다.
        let size = tauri::LogicalSize::new(700.0, height.clamp(300.0, limit.max(300.0)));
        let _ = window.set_size(size);
        if window.is_visible().unwrap_or(false) {
            keep_on_screen(&window);
        }
    }
}

/// Dock 과 메뉴 막대를 뺀 영역 안으로 창을 옮긴다.
fn keep_on_screen(window: &tauri::WebviewWindow) {
    let (Ok(Some(monitor)), Ok(position), Ok(size)) =
        (window.current_monitor(), window.outer_position(), window.outer_size())
    else {
        return;
    };
    let area = monitor.work_area();
    let max_x = area.position.x + area.size.width as i32 - size.width as i32;
    let max_y = area.position.y + area.size.height as i32 - size.height as i32;
    let x = position.x.min(max_x).max(area.position.x);
    let y = position.y.min(max_y).max(area.position.y);
    if (x, y) != (position.x, position.y) {
        let _ = window.set_position(PhysicalPosition::new(x, y));
    }
}

#[tauri::command]
fn capture_area(app: AppHandle) {
    start(&app, Action::Image);
}

#[tauri::command]
fn delete_api_key(provider: Provider) -> Result<(), String> {
    keychain::delete(provider)
}

#[tauri::command]
async fn chatgpt_sign_in(app: AppHandle) -> Result<(), String> {
    let result = chatgpt::sign_in().await;
    show_settings(&app); // 브라우저에서 돌아온다
    result
}

#[tauri::command]
async fn chatgpt_sign_out() {
    chatgpt::sign_out().await;
}

#[tauri::command]
fn open_chatgpt_usage() {
    open_url("https://chatgpt.com/settings/usage");
}

/// 단축키를 녹화하는 동안에는 전역 단축키를 끈다.
#[tauri::command]
fn pause_shortcuts(app: AppHandle) {
    voice::watch_fn(&app, false);
    let _ = app.global_shortcut().unregister_all();
}

#[tauri::command]
fn resume_shortcuts(app: AppHandle, state: State<AppState>) {
    let settings = state.settings.lock().unwrap().clone();
    let _ = register_shortcuts(&app, &settings);
}

/// 두 단축키를 새로 등록한다. 실패하면 아무것도 바꾸지 않았다고 볼 수 있게 호출자가 이전 값을 다시 등록한다.
fn register_shortcuts(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let parse = |s: &str| Shortcut::from_str(s).map_err(|_| {
        let label = tr("잘못된 단축키", "Invalid shortcut", "Phím tắt không hợp lệ");
        format!("{label}: {s}")
    });
    let text = parse(&settings.text_shortcut)?;
    let image = parse(&settings.image_shortcut)?;
    let copy = parse(&settings.copy_shortcut)?;
    let refine = parse(&settings.refine_shortcut)?;
    let page = parse(&settings.page_shortcut)?;
    // Fn 은 따로 지켜보고, 같은 때에 ⌥⇧V 도 등록해 둔다.
    let fn_key = cfg!(target_os = "macos") && settings.voice_shortcut == FN_KEY;
    let voice = parse(if settings.voice_shortcut == FN_KEY { VOICE_BACKUP } else { &settings.voice_shortcut })?;
    // 본문 가져오기와 음성 입력은 macOS 에만 있다.
    let count = if cfg!(target_os = "macos") { 6 } else { 4 };
    let mut all = &[text, image, copy, refine, page, voice][..count];
    // ⌥⇧V 를 다른 기능에 쓰고 있으면 음성 입력은 Fn 만 쓴다.
    if fn_key && all[..5].contains(&voice) {
        all = &all[..5];
    }
    if (1..all.len()).any(|i| all[i..].contains(&all[i - 1])) {
        return Err(tr(
            "같은 단축키가 있습니다.",
            "Two shortcuts are the same.",
            "Hai phím tắt trùng nhau.",
        )
        .into());
    }
    let manager = app.global_shortcut();
    manager.unregister_all().map_err(|e| e.to_string())?;
    voice::watch_fn(app, fn_key);
    for (&shortcut, action) in all.iter().zip([Action::Text, Action::Image, Action::Copy, Action::Refine, Action::Page, Action::Voice]) {
        manager
            .on_shortcut(shortcut, move |app, _, event| {
                if event.state == ShortcutState::Pressed {
                    start(app, action);
                } else if matches!(action, Action::Voice) {
                    voice::release(app);
                }
            })
            .map_err(|e| {
                let label = tr("단축키 등록 실패", "Could not register shortcut", "Không đăng ký được phím tắt");
                format!("{label}: {e}")
            })?;
    }
    Ok(())
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SettingsView {
    settings: Settings,
    has_claude_key: bool,
    has_gemini_key: bool,
    has_openai_key: bool,
    chatgpt_signed_in: bool,
    autostart: bool,
    apple_available: bool,
    version: &'static str,
    update: Option<String>,
    first_run: bool,
}

#[tauri::command]
fn get_panel(state: State<AppState>) -> Panel {
    state.panel.lock().unwrap().clone()
}

/// 저장된 API 키 자체는 화면(webview)으로 보내지 않는다.
#[tauri::command]
fn get_settings(app: AppHandle, state: State<AppState>) -> SettingsView {
    SettingsView {
        settings: state.settings.lock().unwrap().clone(),
        has_claude_key: !keychain::read(Provider::Claude).is_empty(),
        has_gemini_key: !keychain::read(Provider::Gemini).is_empty(),
        has_openai_key: !keychain::read(Provider::ChatGpt).is_empty(),
        chatgpt_signed_in: chatgpt::signed_in(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        apple_available: apple::available(),
        version: update::CURRENT,
        update: state.update.lock().unwrap().clone(),
        first_run: !state.path.exists(), // 한 번이라도 저장하면 안내를 다시 띄우지 않는다
    }
}

#[tauri::command]
fn save_settings(
    app: AppHandle,
    state: State<AppState>,
    settings: Settings,
    api_key: String,
    autostart: bool,
) -> Result<(), String> {
    let previous = state.settings.lock().unwrap().clone();
    // 앱별로 기억한 언어와 말투는 화면이 아니라 여기서 지킨다. 기본값을 바꾸면 그 기억은 비운다.
    let mut settings = settings;
    settings.clean_glossary();
    settings.clean_styles();
    settings.tones = if settings.engine == Engine::Apple || settings.tone == previous.tone { previous.tones.clone() } else { Default::default() };
    settings.send_languages = if settings.send_language == previous.send_language {
        previous.send_languages.clone()
    } else {
        Default::default()
    };
    if let Err(e) = register_shortcuts(&app, &settings) {
        let _ = register_shortcuts(&app, &previous);
        return Err(e);
    }
    settings.save(&state.path)?;
    if !api_key.trim().is_empty() {
        keychain::save(settings.provider, api_key.trim())?;
    }
    *state.settings.lock().unwrap() = settings.clone();
    apply_appearance(&app, &settings).map_err(|e| e.to_string())?;

    let launcher = app.autolaunch();
    if autostart != launcher.is_enabled().unwrap_or(false) {
        let result = if autostart {
            launcher.enable()
        } else {
            launcher.disable()
        };
        result.map_err(|e| {
            let label = tr("자동 실행 설정 실패", "Could not change open at login", "Không đổi được tùy chọn mở khi đăng nhập");
            format!("{label}: {e}")
        })?;
    }
    Ok(())
}

/// 설정의 단축키를 메뉴에 함께 보여준다. 표시할 수 없는 조합이면 생략한다.
fn shortcut_item(
    app: &AppHandle,
    id: &str,
    label: &str,
    shortcut: &str,
) -> tauri::Result<MenuItem<tauri::Wry>> {
    // "Fn" 은 메뉴가 받지 못한다. 넘기면 만들 때가 아니라 나중에 오류가 나 앱이 꺼진다.
    let accelerator = Some(shortcut).filter(|s| *s != FN_KEY);
    MenuItem::with_id(app, id, label, true, accelerator)
        .or_else(|_| MenuItem::with_id(app, id, label, true, None::<&str>))
}

fn tray_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let current = app.state::<AppState>().settings.lock().unwrap().clone();
    let text = shortcut_item(
        app,
        "text",
        tr("선택한 텍스트 번역", "Translate Selected Text", "Dịch văn bản đã chọn"),
        &current.text_shortcut,
    )?;
    let refine = shortcut_item(
        app,
        "refine",
        tr("선택한 글 다듬기", "Refine Selected Text", "Trau chuốt văn bản đã chọn"),
        &current.refine_shortcut,
    )?;
    let capture = shortcut_item(
        app,
        "capture",
        tr("화면 영역 번역", "Translate Screen Area", "Dịch vùng màn hình"),
        &current.image_shortcut,
    )?;
    let copy = shortcut_item(
        app,
        "copy",
        tr("화면 영역 글자 복사", "Copy Text from Screen Area", "Sao chép chữ từ vùng màn hình"),
        &current.copy_shortcut,
    )?;
    let page = shortcut_item(
        app,
        "page",
        tr("마우스 아래 본문 가져오기", "Get Page Text Under Pointer", "Lấy nội dung dưới con trỏ"),
        &current.page_shortcut,
    )?;
    // 메뉴는 Fn 을 단축키로 받지 않아, 열릴 때 오른쪽에 "Fn" 을 따로 적는다.
    let voice_label = tr("음성 입력", "Voice Input", "Nhập bằng giọng nói");
    let voice = shortcut_item(app, "voice", voice_label, &current.voice_shortcut)?;
    #[cfg(target_os = "macos")]
    apple::menu_badge(voice_label, if current.voice_shortcut == FN_KEY { "Fn" } else { "" });
    let practice = MenuItem::with_id(app, "practice", tr("발음 연습…", "Pronunciation Practice…", "Luyện phát âm…"), true, None::<&str>)?;
    let languages = Submenu::new(app, tr("번역 언어", "Translate To", "Dịch sang"), true)?;
    for (value, name) in LANGUAGES {
        languages.append(&CheckMenuItem::with_id(
            app,
            format!("lang:{value}"),
            name,
            true,
            current.language == value,
            None::<&str>,
        )?)?;
    }
    let settings = shortcut_item(app, "settings", tr("설정…", "Settings…", "Cài đặt…"), "Super+Comma")?;
    let quit = shortcut_item(
        app,
        "quit",
        tr("Snapi 종료", "Quit Snapi", "Thoát Snapi"),
        "Super+KeyQ",
    )?;
    let first = PredefinedMenuItem::separator(app)?;
    let second = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&text, &refine, &capture, &copy, &page, &voice, &practice, &first, &languages, &second, &settings, &quit])?;
    if !cfg!(target_os = "macos") {
        menu.remove(&page)?;
        menu.remove(&voice)?;
        menu.remove(&practice)?;
    }
    let below_actions = if cfg!(target_os = "macos") { 7 } else { 4 };
    let count = app.state::<AppState>().basket.lock().unwrap().len();
    if count > 0 {
        let label = format!("{} ({count})", tr("담기 목록", "Collected", "Danh sách đã gom"));
        menu.insert(&MenuItem::with_id(app, "basket", label, true, None::<&str>)?, below_actions)?;
    }
    if app.state::<AppState>().history.lock().unwrap().place().count > 0 {
        let label = tr("최근 번역", "Recent Translations", "Bản dịch gần đây");
        menu.insert(&MenuItem::with_id(app, "recent", label, true, None::<&str>)?, below_actions)?;
    }
    if let Some(version) = app.state::<AppState>().update.lock().unwrap().as_ref() {
        let label = format!("{} ({version})", tr("새 버전 받기…", "Get New Version…", "Tải phiên bản mới…"));
        menu.insert(&MenuItem::with_id(app, "update", label, true, None::<&str>)?, 0)?;
        menu.insert(&PredefinedMenuItem::separator(app)?, 1)?;
    }
    Ok(menu)
}

/// 담은 개수를 메뉴에 반영한다.
fn refresh_tray(app: &AppHandle) {
    let target = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let (Some(tray), Ok(menu)) = (target.tray_by_id(TRAY), tray_menu(&target)) {
            let _ = tray.set_menu(Some(menu));
        }
    });
}

/// 메뉴에서 번역 언어를 고르면 저장하고 메뉴와 설정 창을 맞춘다.
fn set_language(app: &AppHandle, language: &str) {
    let state = app.state::<AppState>();
    let settings = {
        let mut settings = state.settings.lock().unwrap();
        settings.language = language.to_string();
        settings.clone()
    };
    let _ = settings.save(&state.path);
    let _ = apply_appearance(app, &settings);
    let _ = app.emit_to("settings", "settings-changed", ());
}

fn set_titles(app: &AppHandle) -> tauri::Result<()> {
    for (label, title) in [
        ("main", tr("번역", "Translation", "Bản dịch")),
        ("settings", tr("Snapi 설정", "Snapi Settings", "Cài đặt Snapi")),
        (practice::WINDOW, tr("발음 연습", "Pronunciation Practice", "Luyện phát âm")),
    ] {
        if let Some(window) = app.get_webview_window(label) {
            window.set_title(title)?;
        }
    }
    Ok(())
}

/// 화면(webview)에 필요한 표시 설정
#[derive(Clone, serde::Serialize)]
struct Appearance {
    mac: bool,
    language: &'static str,
    theme: Theme,
}

/// 창 테두리(타이틀 바)를 테마에 맞추고 결과 창 불투명도를 적용한다.
fn style_windows(app: &AppHandle, settings: &Settings) {
    app.set_theme(match settings.theme {
        Theme::System => None,
        Theme::Light | Theme::Metallic => Some(tauri::Theme::Light),
        Theme::Dark | Theme::Purple | Theme::RoyalBlue => Some(tauri::Theme::Dark),
    });

    #[cfg(target_os = "macos")]
    if let Some(window) = app.get_webview_window("main") {
        let alpha = settings.result_alpha();
        let target = window.clone();
        // NSWindow 는 메인 스레드에서만 다룬다.
        let _ = window.run_on_main_thread(move || {
            if let Ok(pointer) = target.ns_window() {
                let window = unsafe { &*pointer.cast::<objc2_app_kit::NSWindow>() };
                window.setAlphaValue(alpha);
            }
        });
    }
}

/// 메뉴 막대, 창 제목, 테마, 열려 있는 창의 문구를 바꾼다.
fn apply_appearance(app: &AppHandle, settings: &Settings) -> tauri::Result<()> {
    i18n::set(settings.ui_language);
    if let Some(tray) = app.tray_by_id(TRAY) {
        tray.set_menu(Some(tray_menu(app)?))?;
    }
    set_titles(app)?;
    style_windows(app, settings);
    app.emit(
        "appearance",
        Appearance {
            mac: cfg!(target_os = "macos"),
            language: settings.ui_language.code(),
            theme: settings.theme,
        },
    )
}

#[tauri::command]
fn get_appearance(state: State<AppState>) -> Appearance {
    Appearance {
        mac: cfg!(target_os = "macos"),
        language: i18n::current().code(),
        theme: state.settings.lock().unwrap().theme,
    }
}

/// 메뉴 막대는 검정 템플릿, Windows 작업 표시줄은 색 아이콘.
fn tray_icon() -> tauri::image::Image<'static> {
    #[cfg(windows)]
    return tauri::include_image!("icons/32x32.png");
    #[cfg(not(windows))]
    tauri::include_image!("icons/tray.png")
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    TrayIconBuilder::with_id(TRAY)
        .icon_templated(tray_icon())
        .tooltip("Snapi")
        .menu(&tray_menu(app)?)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "text" => start(app, Action::Text),
            "refine" => start(app, Action::Refine),
            "capture" => start(app, Action::Image),
            "copy" => start(app, Action::Copy),
            "page" => start(app, Action::Page),
            "voice" => start(app, Action::Voice),
            "basket" => open_basket(app),
            "recent" => flow::open_recent(app),
            "practice" => show_practice(app),
            "settings" => show_settings(app),
            "update" => open_download(),
            "quit" => app.exit(0),
            id => {
                if let Some(language) = id.strip_prefix("lang:") {
                    set_language(app, language);
                }
            }
        })
        .build(app)?;
    Ok(())
}

pub fn run() {
    // 켜져 있는 앱이 글자 인식 모델을 다시 준비하려고 띄운 프로세스. 창 없이 준비만 하고 끝난다.
    #[cfg(target_os = "macos")]
    if std::env::args().any(|a| a == "--prepare-ocr") {
        return apple::prepare();
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .invoke_handler(tauri::generate_handler![
            get_panel,
            finish_capture,
            get_copied,
            add_more,
            edit_basket,
            clear_basket,
            copy_copied,
            save_table,
            copy_todos,
            save_calendar,
            get_task_engines,
            get_codes,
            copy_code,
            open_code,
            get_appearance,
            practice::practice_voices,
            practice::practice_speak,
            practice::practice_hush,
            practice::practice_guide,
            practice::practice_start,
            practice::practice_stop,
            practice::practice_cancel,
            practice::practice_weak,
            practice::practice_clear,
            get_settings,
            save_settings,
            get_status,
            flow::retry,
            flow::refine,
            get_refine,
            flow::close_panel,
            flow::get_history,
            flow::history_step,
            open_system_settings,
            restart_app,
            pause_shortcuts,
            resume_shortcuts,
            fit_window,
            fit_settings,
            capture_area,
            delete_api_key,
            take_notice,
            chatgpt_sign_in,
            chatgpt_sign_out,
            open_chatgpt_usage,
            replace_selection,
            run_task,
            get_engines,
            page_step,
            check_update,
            open_download
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory); // Dock 아이콘 없음

            let path = app.path().app_config_dir()?.join("settings.json");
            let first_run = !path.exists();
            let (settings, damaged) = Settings::load(&path);
            let handle = app.handle().clone();
            let needs_key = settings.engine == Engine::Ai
                && if settings.uses_subscription() {
                    !chatgpt::signed_in()
                } else {
                    keychain::read(settings.provider).is_empty()
                };
            app.manage(AppState {
                path,
                settings: Mutex::new(settings.clone()),
                panel: Mutex::new(Panel::default()),
                retry: Mutex::new(None),
                busy: AtomicBool::new(false),
                request: AtomicU64::new(0),
                task: Mutex::new(None),
                history: Mutex::new(history::History::new()),
                notice: Mutex::new(None),
                source: Mutex::new(None),
                view: Mutex::new(None),
                basket: Mutex::new(Vec::new()),
                codes: Mutex::new(Vec::new()),
                todos: Mutex::new(Vec::new()),
                update: Mutex::new(None),
                saving: AtomicBool::new(false),
                page: Mutex::new(None),
                voice: Mutex::new(voice::Phase::default()),
                voice_history: Default::default(),
                voice_list: Mutex::new(None),
            });
            i18n::set(settings.ui_language);
            apple::warm_up();
            watch_updates(handle.clone());
            build_tray(&handle)?;
            set_titles(&handle)?;
            style_windows(&handle, &settings);
            if let Err(e) = register_shortcuts(&handle, &settings) {
                show_settings_for(&handle, "shortcuts", e);
            } else if damaged {
                show_settings_for(&handle, "general", tr(
                    "설정 파일 일부를 읽지 못해 그 값만 기본값으로 바꿨습니다. 원본은 settings.broken.json 으로 남겼습니다.",
                    "Part of the settings file couldn’t be read, so those values were reset. The original is kept as settings.broken.json.",
                    "Không đọc được một phần tệp cài đặt nên các giá trị đó đã về mặc định. Bản gốc được giữ ở settings.broken.json.",
                ).into());
            } else if needs_key && !first_run {
                missing_key_notice(&handle);
            } else if first_run {
                show_settings(&handle);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // 창을 닫아도 앱은 메뉴 막대에 남는다.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                #[cfg(windows)]
                if window.label() == capture::win::LABEL {
                    return capture::win::finish(window.app_handle(), None);
                }
                let _ = window.hide();
                if window.label() == practice::WINDOW {
                    practice::cancel(window.app_handle());
                }
                if window.label() == "main" {
                    let _ = window.emit_to("main", "quiet", ());
                    flow::begin(&window.app_handle().state::<AppState>()); // 진행 중인 번역을 멈춘다
                }
                if window.label() == "settings" {
                    // 녹화 중에 닫아도 단축키가 꺼진 채 남지 않게
                    let app = window.app_handle();
                    resume_shortcuts(app.clone(), app.state::<AppState>());
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("Snapi 실행 실패");
}
