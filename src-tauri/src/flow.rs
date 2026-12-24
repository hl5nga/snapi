//! 번역 한 건의 흐름: 글자 읽기 → 엔진 호출(받는 대로 표시) → 결과·실패 → 최근 번역.
use super::*;
use crate::{
    history::{Archive, Place},
    settings::Tone,
    translator::Refined,
};
use std::time::{Duration, Instant};

/// 받는 중인 번역문을 화면에 보내는 간격
const PARTIAL_EVERY: Duration = Duration::from_millis(80);

/// 번역할 내용과 결과 창에서 고른 것. 메모리에만 둔다.
#[derive(Clone)]
pub struct Job {
    pub input: Input,
    pub read: Option<String>, // 이미지에서 기기로 읽은 글자
    pub send_image: bool,     // 사용자가 이미지 전송을 골랐다
    pub language: Option<String>,
    pub engine: Option<String>,
    pub tone: Option<Tone>, // 고르지 않았으면 설정을 따른다
}

impl Job {
    pub fn new(input: Input, language: Option<String>) -> Self {
        // 기기에서 글자를 읽을 수 없는 Windows 는 이미지를 보낸다.
        let send_image = matches!(input, Input::Image(_)) && !cfg!(target_os = "macos");
        Self { input, read: None, send_image, language, engine: None, tone: None }
    }
}

#[derive(Clone)]
pub struct Entry {
    result: Translation,
    job: Job,
    source: Option<Source>,
    codes: Vec<codes::Code>,
}

impl Archive for Entry {
    fn archive(&mut self) {
        self.source = None;
        self.job.tone = Some(self.result.tone); // 앱을 잊어도 같은 말투로 다시 번역한다
        self.codes.clear();
        self.result.replaceable = false;
        self.result.from_image = false;
        if matches!(self.job.input, Input::Image(_)) {
            let original = &self.result.original;
            let text = if original.is_empty() { &self.result.translation } else { original };
            self.job = Job {
                input: Input::Text(text.clone()),
                read: None,
                send_image: false,
                ..self.job.clone()
            };
        }
    }
}

/// 새 요청을 시작한다. 진행 중이던 번역은 연결까지 끊는다.
pub fn begin(state: &AppState) -> u64 {
    let id = state.request.fetch_add(1, Ordering::SeqCst) + 1;
    if let Some(task) = state.task.lock().unwrap().take() {
        task.abort();
    }
    id
}

pub fn is_current(app: &AppHandle, id: u64) -> bool {
    app.state::<AppState>().request.load(Ordering::SeqCst) == id
}

pub fn launch(app: &AppHandle, job: Job, settings: Settings, api_key: String, id: u64) {
    let state = app.state::<AppState>();
    let mut task = state.task.lock().unwrap();
    if !is_current(app, id) {
        return;
    }
    *state.retry.lock().unwrap() = Some(Retry::Translate(job.clone()));
    *task = Some(tauri::async_runtime::spawn(run(app.clone(), job, settings, api_key, id)));
}

/// 결과 창을 닫는다. 보던 번역은 멈춘다.
#[tauri::command]
pub fn close_panel(app: AppHandle, state: State<AppState>) {
    begin(&state);
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

/// 엔진 하나로 번역한다.
async fn translate(
    input: Input,
    settings: &Settings,
    api_key: String,
    tone: Tone,
    on_text: impl Fn(&str),
) -> Result<Translation, Failure> {
    let result = match settings.engine {
        Engine::Apple => {
            let language = settings.language.clone();
            tauri::async_runtime::spawn_blocking(move || apple::translate(input, &language))
                .await
                .unwrap_or_else(|e| Err(e.to_string().into()))
        }
        Engine::Ai => match access_key(settings, api_key).await {
            Ok(key) => {
                let config = Config { tone, ..Config::new(settings, key) };
                translator::translate(input, config, on_text).await
            }
            Err(message) => Err(Failure { fix: Some(Fix::Settings), ..message.into() }),
        },
    };
    let engine = settings.engine_name().to_string();
    match result {
        Ok(t) => Ok(Translation { engine, target: settings.language.clone(), ..t }),
        Err(e) => Err(Failure { engine: Some(engine), ..e }),
    }
}

/// 구독 로그인은 요청 직전에 토큰을 받는다.
pub async fn access_key(settings: &Settings, api_key: String) -> Result<String, String> {
    if !settings.uses_subscription() {
        return Ok(api_key);
    }
    // refresh token 은 한 번만 쓸 수 있다. 번역을 취소해도 갱신과 저장은 끝까지 하도록 따로 돌린다.
    tauri::async_runtime::spawn(chatgpt::access_token()).await.map_err(|e| e.to_string())?
}

async fn run(app: AppHandle, mut job: Job, settings: Settings, api_key: String, id: u64) {
    let state = app.state::<AppState>();
    show_panel(&app, Panel::Loading);

    let image = match &job.input {
        Input::Image(png) if job.read.is_none() && !job.send_image => Some(png.clone()),
        _ => None,
    };
    // Windows 는 이미지를 보내 번역하지만 코드는 기기에서 읽는다.
    if cfg!(windows) && state.codes.lock().unwrap().is_empty() {
        if let Input::Image(png) = &job.input {
            let png = png.clone();
            let codes = tauri::async_runtime::spawn_blocking(move || apple::codes(&png)).await.unwrap_or_default();
            if !is_current(&app, id) {
                return;
            }
            *state.codes.lock().unwrap() = codes;
        }
    }
    if let Some(png) = image {
        let found = tauri::async_runtime::spawn_blocking(move || (apple::recognize(&png), apple::codes(&png))).await;
        if !is_current(&app, id) {
            return;
        }
        let (text, codes) = found.unwrap_or_else(|e| (Err(e.to_string()), Vec::new()));
        let has_codes = !codes.is_empty();
        *state.codes.lock().unwrap() = codes;
        match text {
            Ok(text) => {
                job.read = Some(text);
                *state.retry.lock().unwrap() = Some(Retry::Translate(job.clone()));
            }
            Err(_) if has_codes => return show_codes_only(&app),
            Err(message) => {
                let fix = (settings.engine == Engine::Ai).then_some(Fix::Image);
                return show_failure(&app, &message, fix);
            }
        }
    }

    let from_image = job.read.is_some() && !job.send_image;
    let input = match &job.read {
        Some(text) if from_image => Input::Text(text.clone()),
        _ => job.input.clone(),
    };
    let source = state.source.lock().unwrap().clone();
    let tone = match &source {
        _ if settings.engine == Engine::Apple => Tone::Default, // 말투를 지원하지 않는다
        _ if job.tone.is_some() => job.tone.unwrap_or_default(),
        Some(s) if s.composing() => settings.tone_for(&s.origin.app),
        _ => settings.tone,
    };

    let sent = Mutex::new(None::<Instant>);
    let target = app.clone();
    let on_text = move |text: &str| {
        let mut sent = sent.lock().unwrap();
        if text.is_empty() || sent.is_some_and(|at| at.elapsed() < PARTIAL_EVERY) || !is_current(&target, id) {
            return;
        }
        *sent = Some(Instant::now());
        let _ = target.emit_to("main", "partial", text);
    };
    let result = translate(input, &settings, api_key, tone, on_text).await;

    // 그사이 새 요청이 있었거나 창을 닫았으면 버린다.
    let visible = app.get_webview_window("main").is_some_and(|w| w.is_visible().unwrap_or(false));
    if !is_current(&app, id) || !visible {
        return;
    }
    match result {
        Ok(t) => {
            let result = Translation {
                replaceable: can_replace(source.as_ref(), &t),
                tone,
                from_image: from_image && settings.engine == Engine::Ai,
                ..t
            };
            show_result(&app, result, job, source);
        }
        Err(e) => show_panel(&app, Panel::Failure(e)),
    }
}

/// 입력창인지 알 수 없으면, 내가 쓴 글일 때만 바꿔 넣게 한다.
fn can_replace(source: Option<&Source>, t: &Translation) -> bool {
    source.is_some_and(|s| s.origin.editable.unwrap_or(s.writing) && s.text.trim() != t.translation) && !t.truncated
}

/// 결과를 최근 번역에 넣고 보여준다.
fn show_result(app: &AppHandle, result: Translation, job: Job, source: Option<Source>) {
    let state = app.state::<AppState>();
    let codes = state.codes.lock().unwrap().clone();
    let first = {
        let mut history = state.history.lock().unwrap();
        history.push(Entry { result: result.clone(), job, source, codes });
        history.place().count == 1
    };
    show_panel(app, Panel::Success(result));
    if first {
        refresh_tray(app); // "최근 번역" 메뉴가 생긴다
    }
}

/// 선택한 글을 번역하지 않고 보여준다. 형식을 고르기 전에는 아무 데도 보내지 않는다.
pub fn show_draft(app: &AppHandle, text: String) {
    let language = LANGUAGES.iter().map(|(name, _)| *name).find(|name| translator::written_in(&text, name));
    *app.state::<AppState>().retry.lock().unwrap() = Some(Retry::Translate(Job::new(Input::Text(text.clone()), None)));
    show_panel(app, Panel::Success(Translation {
        translation: text.clone(),
        original: text,
        target: language.unwrap_or_default().into(), // 소리 내어 읽을 때 쓴다
        draft: true,
        ..Default::default()
    }));
}

/// 보고 있는 번역문을 고른 형식으로 다듬는다. 다듬기 전 글은 최근 번역에 남는다.
/// 실패하면 이유를 돌려주고 결과 창은 그대로 둔다.
#[tauri::command]
pub async fn refine(app: AppHandle, style: String) -> Result<(), String> {
    let state = app.state::<AppState>();
    let Panel::Success(shown) = state.panel.lock().unwrap().clone() else {
        return Err(String::new());
    };
    let Some(Retry::Translate(job)) = state.retry.lock().unwrap().clone() else {
        return Err(String::new());
    };
    let settings = state.settings.lock().unwrap().clone();
    // 내가 쓴 글은 늘 처음 글에서 다듬어 형식끼리 비교할 수 있게 한다.
    let (text, language) = if shown.draft { (&shown.original, "") } else { (&shown.translation, shown.target.as_str()) };
    let text = text.clone();
    let Some(system) = translator::refine_prompt(&style, &text, language, &settings) else {
        return Err(tr("설정에서 지운 형식입니다.", "This style was removed in Settings.", "Kiểu này đã bị xóa trong Cài đặt.").into());
    };
    let id = begin(&state);
    let engine = refine_engine(&settings, &shown.engine);
    let (engine, (reply, truncated)) = if engine == Some("apple") {
        let target = app.clone();
        let work = tauri::async_runtime::spawn_blocking(move || local::rewrite(&text, &system, || is_current(&target, id)));
        ("apple", work.await.map_err(|e| e.to_string())??)
    } else {
        let config = ai_config(&app, &settings, engine).await.map_err(|e| e.message)?;
        (config.provider.name(), translator::analyze(text, config, &system).await.map_err(|e| e.message)?)
    };
    let visible = app.get_webview_window("main").is_some_and(|w| w.is_visible().unwrap_or(false));
    if !is_current(&app, id) || !visible {
        return Err(String::new());
    }
    let source = state.source.lock().unwrap().clone();
    let mut result = Translation {
        translation: reply.trim().into(),
        truncated: truncated || shown.truncated,
        refined: Some(Refined { style, engine }),
        ..shown
    };
    result.replaceable = can_replace(source.as_ref(), &result);
    show_result(&app, result, job, source);
    Ok(())
}

/// 글 없이 QR·바코드만 있는 영역
fn show_codes_only(app: &AppHandle) {
    show_panel(app, Panel::Note {
        summary: tr("코드를 읽었습니다", "Code found", "Đã đọc mã").into(),
        preview: String::new(),
        tools: false,
        page: None,
    });
}

/// 다시 번역한다. 언어·엔진·말투를 바꾸거나, 읽은 글자 대신 이미지를 보낼 수 있다.
#[tauri::command]
pub fn retry(
    app: AppHandle,
    state: State<AppState>,
    language: Option<String>,
    engine: Option<String>,
    tone: Option<Tone>,
    image: Option<bool>,
) {
    let retry = state.retry.lock().unwrap().clone(); // 아래에서 다시 잠그므로 먼저 푼다
    match retry {
        None => {}
        Some(Retry::Translate(mut job)) => {
            if let Some(tone) = tone {
                remember_tone(&state, tone);
                job.tone = Some(tone);
            }
            let mut settings = state.settings.lock().unwrap().clone();
            job.language = language.filter(|l| LANGUAGES.iter().any(|(v, _)| v == l)).or(job.language);
            if let Some(language) = &job.language {
                settings.language = language.clone(); // 내 번역 언어는 바꾸지 않는다
                remember_send_language(&state, language);
            }
            job.engine = engine.or(job.engine);
            if let Some(engine) = &job.engine {
                use_engine(&mut settings, engine); // 저장하지 않는다
            }
            job.send_image |= image == Some(true) && matches!(job.input, Input::Image(_));
            let Some(api_key) = api_key_or_settings(&app, &settings) else {
                return;
            };
            let id = begin(&state);
            launch(&app, job, settings, api_key, id);
        }
        Some(Retry::Start(action)) => {
            // 글을 선택했던 앱으로 초점을 돌려준 뒤 처음부터 다시 한다.
            #[cfg(target_os = "macos")]
            let _ = app.hide();
            tauri::async_runtime::spawn(async move {
                let _ = tauri::async_runtime::spawn_blocking(|| std::thread::sleep(Duration::from_millis(250))).await;
                let target = app.clone();
                let _ = app.run_on_main_thread(move || start(&target, action));
            });
        }
    }
}

/// 말투는 글을 쓰던 앱별로 기억한다.
fn remember_tone(state: &AppState, tone: Tone) {
    let source = state.source.lock().unwrap().clone();
    let Some(source) = source.filter(Source::composing) else {
        return;
    };
    let mut settings = state.settings.lock().unwrap();
    settings.tones.insert(source.origin.app, tone);
    let _ = settings.save(&state.path);
}

#[tauri::command]
pub fn get_history(state: State<AppState>) -> Place {
    state.history.lock().unwrap().place()
}

/// 이전(-1)·다음(1) 번역을 보여준다. 0 은 보던 자리.
#[tauri::command]
pub fn history_step(app: AppHandle, state: State<AppState>, step: i32) {
    let entry = state.history.lock().unwrap().step(step);
    show_entry(&app, entry);
}

/// 메뉴 막대에서 마지막 번역을 연다.
pub fn open_recent(app: &AppHandle) {
    let entry = app.state::<AppState>().history.lock().unwrap().latest();
    show_entry(app, entry);
}

fn show_entry(app: &AppHandle, entry: Option<Entry>) {
    let Some(entry) = entry else {
        return;
    };
    let state = app.state::<AppState>();
    begin(&state);
    *state.view.lock().unwrap() = None;
    *state.source.lock().unwrap() = entry.source;
    *state.codes.lock().unwrap() = entry.codes;
    *state.retry.lock().unwrap() = Some(Retry::Translate(entry.job));
    show_panel(app, Panel::Success(entry.result));
}

/// 가져온 글을 설정한 엔진으로 번역한다. 원래 결과는 그대로 둔다.
pub async fn translate_below(app: &AppHandle, text: String, settings: Settings, tone: Option<Tone>, id: u64) -> Result<Extra, String> {
    let Some(api_key) = api_key_or_settings(app, &settings) else {
        return Err(String::new());
    };
    let tone = match settings.engine {
        Engine::Apple => Tone::Default,
        Engine::Ai => tone.unwrap_or(settings.tone),
    };
    let result = translate(Input::Text(text), &settings, api_key, tone, |_| {}).await.map_err(|e| e.message)?;
    if !is_current(app, id) {
        return Err(String::new());
    }
    Ok(Extra { text: result.translation, engine: settings.engine_name(), truncated: result.truncated, tone: Some(tone), target: settings.language, todos: None })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archived_entry_keeps_text_but_not_image_or_source() {
        let mut entry = Entry {
            result: Translation {
                translation: "안녕".into(),
                original: "Hello".into(),
                replaceable: true,
                from_image: true,
                tone: Tone::Polite,
                ..Default::default()
            },
            job: Job { read: Some("Hello".into()), send_image: true, ..Job::new(Input::Image(vec![1]), Some("Korean".into())) },
            source: None,
            codes: Vec::new(),
        };
        entry.archive();
        assert!(matches!(&entry.job.input, Input::Text(t) if t == "Hello"));
        assert!(!entry.job.send_image && entry.job.read.is_none());
        assert_eq!(entry.job.language.as_deref(), Some("Korean"));
        assert!(!entry.result.replaceable && !entry.result.from_image);
        assert_eq!(entry.job.tone, Some(Tone::Polite));
    }

    #[test]
    fn only_a_complete_new_text_in_an_input_can_be_replaced() {
        let source = |editable, writing| Source {
            origin: selection::Origin { app: "a".into(), pid: 1, editable },
            text: " Hi ".into(),
            writing,
        };
        let text = |text: &str, truncated| Translation { translation: text.into(), truncated, ..Default::default() };
        assert!(can_replace(Some(&source(Some(true), false)), &text("Hello", false)));
        assert!(can_replace(Some(&source(None, true)), &text("Hello", false)));
        assert!(!can_replace(Some(&source(None, false)), &text("Hello", false)));
        assert!(!can_replace(Some(&source(Some(true), false)), &text("Hi", false)));
        assert!(!can_replace(Some(&source(Some(true), false)), &text("Hello", true)));
        assert!(!can_replace(None, &text("Hello", false)));
    }

    #[test]
    fn captured_image_is_not_sent_by_default_on_mac() {
        assert_eq!(Job::new(Input::Image(vec![]), None).send_image, !cfg!(target_os = "macos"));
        assert!(!Job::new(Input::Text("a".into()), None).send_image);
    }
}
