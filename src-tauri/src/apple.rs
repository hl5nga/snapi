//! Apple 내장 번역. 실제 구현은 swift/AppleTranslate.swift 에 있다.
use crate::{
    i18n::{self, tr},
    translator::{Failure, Input, Translation},
};

#[cfg(target_os = "macos")]
pub fn translate(input: Input, language: &str) -> Result<Translation, Failure> {
    use std::ffi::{c_char, CStr, CString};

    extern "C" {
        fn st_apple_translate(
            kind: i32,
            data: *const u8,
            length: isize,
            target: *const c_char,
            ui: *const c_char,
        ) -> *mut c_char;
        fn st_apple_free(pointer: *mut c_char);
    }

    let (kind, data) = match &input {
        Input::Text(text) => (0, text.as_bytes()),
        Input::Image(png) => (1, png.as_slice()),
    };
    let target = CString::new(language_code(language)?).map_err(|e| e.to_string())?;
    let ui = CString::new(i18n::current().code()).map_err(|e| e.to_string())?;
    let reply = unsafe {
        let pointer = st_apple_translate(kind, data.as_ptr(), data.len() as isize, target.as_ptr(), ui.as_ptr());
        if pointer.is_null() {
            return Err(tr(
                "Apple 번역 결과를 받지 못했습니다.",
                "Apple Translation returned nothing.",
                "Apple Translation không trả về kết quả.",
            )
            .to_string()
            .into());
        }
        let reply = CStr::from_ptr(pointer).to_string_lossy().into_owned();
        st_apple_free(pointer);
        reply
    };
    parse_reply(&reply)
}

#[cfg(not(target_os = "macos"))]
pub fn translate(_: Input, language: &str) -> Result<Translation, Failure> {
    language_code(language)?;
    Err(tr(
        "Apple 번역은 macOS 에서만 쓸 수 있습니다.",
        "Apple Translation is only available on macOS.",
        "Apple Translation chỉ dùng được trên macOS.",
    )
    .to_string()
    .into())
}

/// 한글 낱말마다 영어 낱말 하나(아니면 빈 글)를 돌려준다. 영어 언어팩이 없으면 None.
#[cfg(target_os = "macos")]
pub fn english_words(words: &[String]) -> Option<Vec<String>> {
    use std::ffi::{c_char, CStr, CString};
    extern "C" {
        fn st_apple_english(json: *const c_char) -> *mut c_char;
        fn st_apple_free(pointer: *mut c_char);
    }
    let json = CString::new(serde_json::to_string(words).ok()?).ok()?;
    let pointer = unsafe { st_apple_english(json.as_ptr()) };
    if pointer.is_null() {
        return None;
    }
    let reply = serde_json::from_str(&unsafe { CStr::from_ptr(pointer) }.to_string_lossy()).ok();
    unsafe { st_apple_free(pointer) };
    reply
}

#[cfg(not(target_os = "macos"))]
pub fn english_words(_: &[String]) -> Option<Vec<String>> {
    None
}

/// 음성 입력의 답: 받아쓴 글 또는 실패
#[cfg(target_os = "macos")]
fn voice_reply(pointer: *mut std::ffi::c_char) -> Result<String, Failure> {
    extern "C" {
        fn st_apple_free(pointer: *mut std::ffi::c_char);
    }
    #[derive(serde::Deserialize)]
    struct Reply {
        text: String,
        error: Option<String>,
        fix: Option<crate::translator::Fix>,
    }
    if pointer.is_null() {
        return Ok(String::new());
    }
    let json = unsafe { std::ffi::CStr::from_ptr(pointer) }.to_string_lossy().into_owned();
    unsafe { st_apple_free(pointer) };
    let reply: Reply = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    match reply.error {
        Some(message) => Err(Failure { message, fix: reply.fix, engine: None }),
        None => Ok(reply.text),
    }
}

/// 마이크 녹음을 시작한다.
#[cfg(target_os = "macos")]
pub fn voice_start() -> Result<(), Failure> {
    extern "C" {
        fn st_voice_start(ui: *const std::ffi::c_char) -> *mut std::ffi::c_char;
    }
    let ui = std::ffi::CString::new(i18n::current().code()).map_err(|e| e.to_string())?;
    voice_reply(unsafe { st_voice_start(ui.as_ptr()) }).map(|_| ())
}

/// 음성 인식 언어를 정한다. fixed 가 없으면 입력 소스를 따르고, 한·영이 아닌 입력 소스면 fallback 을 쓴다.
#[cfg(target_os = "macos")]
pub fn voice_language(fixed: Option<&str>, fallback: &str) {
    extern "C" {
        fn st_voice_language(fixed: i32, fallback: i32);
    }
    let code = |locale: &str| if locale.starts_with("ko") { 1 } else { 2 };
    unsafe { st_voice_language(fixed.map_or(0, code), code(fallback)) }
}

/// 지금 받아 적을 언어
#[cfg(target_os = "macos")]
pub fn voice_locale() -> &'static str {
    extern "C" {
        fn st_voice_code() -> i32;
    }
    if unsafe { st_voice_code() } == 1 { "ko-KR" } else { "en-US" }
}

#[cfg(not(target_os = "macos"))]
pub fn voice_language(_: Option<&str>, _: &str) {}

#[cfg(not(target_os = "macos"))]
pub fn voice_locale() -> &'static str {
    "en-US"
}

/// 녹음을 끝내고 받아쓴 글을 돌려준다. 메인 스레드에서 부르지 않는다.
#[cfg(target_os = "macos")]
pub fn voice_stop(locale: &str) -> Result<String, Failure> {
    extern "C" {
        fn st_voice_stop(language: *const std::ffi::c_char, ui: *const std::ffi::c_char) -> *mut std::ffi::c_char;
    }
    let locale = std::ffi::CString::new(locale).map_err(|e| e.to_string())?;
    let ui = std::ffi::CString::new(i18n::current().code()).map_err(|e| e.to_string())?;
    voice_reply(unsafe { st_voice_stop(locale.as_ptr(), ui.as_ptr()) })
}

/// 마지막으로 받아 적은 녹음의 길이(초)와 가장 큰 소리(0...1)
#[cfg(target_os = "macos")]
pub fn voice_measure() -> (f64, f64) {
    extern "C" {
        fn st_voice_seconds() -> f64;
        fn st_voice_peak() -> f64;
    }
    unsafe { (st_voice_seconds(), st_voice_peak()) }
}

#[cfg(not(target_os = "macos"))]
pub fn voice_measure() -> (f64, f64) {
    (0.0, 0.0)
}

/// 언어("ko", "en")의 음성 목록(JSON)
#[cfg(target_os = "macos")]
pub fn tts_voices(language: &str) -> String {
    extern "C" {
        fn st_tts_voices(language: *const std::ffi::c_char) -> *mut std::ffi::c_char;
        fn free(pointer: *mut std::ffi::c_void);
    }
    let Ok(language) = std::ffi::CString::new(language) else { return "[]".into() };
    let pointer = unsafe { st_tts_voices(language.as_ptr()) };
    if pointer.is_null() {
        return "[]".into();
    }
    let json = unsafe { std::ffi::CStr::from_ptr(pointer) }.to_string_lossy().into_owned();
    unsafe { free(pointer.cast()) };
    json
}

/// voice 는 tts_voices 의 id, rate 는 보통이 1
#[cfg(target_os = "macos")]
pub fn tts_speak(text: &str, voice: &str, rate: f32) {
    extern "C" {
        fn st_tts_speak(text: *const std::ffi::c_char, voice: *const std::ffi::c_char, rate: f32);
    }
    let (Ok(text), Ok(voice)) = (std::ffi::CString::new(text), std::ffi::CString::new(voice)) else { return };
    unsafe { st_tts_speak(text.as_ptr(), voice.as_ptr(), rate) }
}

#[cfg(target_os = "macos")]
pub fn tts_stop() {
    extern "C" {
        fn st_tts_stop();
    }
    unsafe { st_tts_stop() }
}

#[cfg(not(target_os = "macos"))]
pub fn tts_voices(_: &str) -> String {
    "[]".into()
}

#[cfg(not(target_os = "macos"))]
pub fn tts_speak(_: &str, _: &str, _: f32) {}

#[cfg(not(target_os = "macos"))]
pub fn tts_stop() {}

#[cfg(target_os = "macos")]
pub fn voice_cancel() {
    extern "C" {
        fn st_voice_cancel();
    }
    unsafe { st_voice_cancel() }
}

/// Fn 키를 지켜보기 시작한다. 여러 번 불러도 한 번만 건다.
#[cfg(target_os = "macos")]
pub fn fn_watch(callback: extern "C" fn(i32)) {
    extern "C" {
        fn st_fn_watch(callback: extern "C" fn(i32));
    }
    unsafe { st_fn_watch(callback) }
}

#[cfg(not(target_os = "macos"))]
pub fn fn_watch(_: extern "C" fn(i32)) {}

/// 음성 입력 효과음. 0 시작, 1 완료, 2 시간 임박
#[cfg(target_os = "macos")]
pub fn sound(kind: i32) {
    extern "C" {
        fn st_sound(kind: i32);
    }
    unsafe { st_sound(kind) }
}

#[cfg(not(target_os = "macos"))]
pub fn sound(_: i32) {}

/// 메뉴가 열릴 때 이름이 title 인 항목 오른쪽에 badge 를 적게 한다. badge 가 비면 적지 않는다.
#[cfg(target_os = "macos")]
pub fn menu_badge(title: &str, badge: &str) {
    extern "C" {
        fn st_menu_badge(title: *const std::ffi::c_char, badge: *const std::ffi::c_char);
    }
    let (Ok(title), Ok(badge)) = (std::ffi::CString::new(title), std::ffi::CString::new(badge)) else { return };
    unsafe { st_menu_badge(title.as_ptr(), badge.as_ptr()) }
}

/// 화면 아래 목록의 줄을 눌렀을 때 부를 함수
#[cfg(target_os = "macos")]
pub fn indicator_picks(callback: extern "C" fn(i32)) {
    extern "C" {
        fn st_indicator_picks(callback: extern "C" fn(i32));
    }
    unsafe { st_indicator_picks(callback) }
}

#[cfg(not(target_os = "macos"))]
pub fn indicator_picks(_: extern "C" fn(i32)) {}

/// 화면 아래 표시를 바꾼다. state: 0 숨김, 1 듣는 중, 2 처리 중, 3 알림, 4 목록(label 은 한 줄에 하나), 5 시간 임박
#[cfg(target_os = "macos")]
pub fn indicator(state: i32, theme: &str, label: &str, quiet: &str) {
    use std::ffi::{c_char, CString};
    extern "C" {
        fn st_indicator(state: i32, theme: *const c_char, label: *const c_char, quiet: *const c_char);
    }
    let text = |s: &str| CString::new(s.replace('\0', "")).unwrap_or_default();
    let (theme, label, quiet) = (text(theme), text(label), text(quiet));
    unsafe { st_indicator(state, theme.as_ptr(), label.as_ptr(), quiet.as_ptr()) }
}

#[cfg(not(target_os = "macos"))]
pub fn indicator(_: i32, _: &str, _: &str, _: &str) {}

#[cfg(not(target_os = "macos"))]
pub fn voice_start() -> Result<(), Failure> {
    Err(tr("음성 입력은 macOS 에서만 쓸 수 있습니다.", "Voice input is only available on macOS.", "Nhập bằng giọng nói chỉ có trên macOS.").to_string().into())
}

#[cfg(not(target_os = "macos"))]
pub fn voice_stop(_: &str) -> Result<String, Failure> {
    Ok(String::new())
}

#[cfg(not(target_os = "macos"))]
pub fn voice_cancel() {}

/// 첫 글자 인식이 오래 걸리지 않게 뒤에서 미리 준비한다.
pub fn warm_up() {
    // 시스템이 캐시를 비우면 읽기가 실패하므로 켜져 있는 동안에도 가끔 확인한다. 준비돼 있으면 1초도 걸리지 않는다.
    #[cfg(target_os = "macos")]
    std::thread::spawn(|| loop {
        prepare();
        std::thread::sleep(std::time::Duration::from_secs(30 * 60));
    });
}

/// 글자 인식 모델을 준비한다. 처음이거나 시스템이 캐시를 비웠으면 수십 초 걸린다.
#[cfg(target_os = "macos")]
pub fn prepare() {
    extern "C" {
        fn st_apple_warm_up();
    }
    unsafe { st_apple_warm_up() }
}

/// 이미지의 글자를 기기 안에서 읽는다.
#[cfg(target_os = "macos")]
pub fn recognize(png: &[u8]) -> Result<String, String> {
    use std::ffi::{c_char, CStr, CString};

    extern "C" {
        fn st_apple_recognize(data: *const u8, length: isize, ui: *const c_char) -> *mut c_char;
        fn st_apple_free(pointer: *mut c_char);
    }

    let ui = CString::new(i18n::current().code()).map_err(|e| e.to_string())?;
    let reply = unsafe {
        let pointer = st_apple_recognize(png.as_ptr(), png.len() as isize, ui.as_ptr());
        if pointer.is_null() {
            return Err("Vision".into());
        }
        let reply = CStr::from_ptr(pointer).to_string_lossy().into_owned();
        st_apple_free(pointer);
        reply
    };
    parse_reply(&reply).map(|t| t.original).map_err(|e| e.message)
}

#[cfg(not(target_os = "macos"))]
pub fn recognize(_: &[u8]) -> Result<String, String> {
    Err("macOS only".into())
}

/// 화면 영역의 글과 표를 읽는다. 기기 안에서 처리한다.
#[cfg(target_os = "macos")]
pub fn extract(png: &[u8]) -> Result<Vec<crate::clip::Block>, String> {
    use std::ffi::{c_char, CStr, CString};

    extern "C" {
        fn st_apple_extract(data: *const u8, length: isize, ui: *const c_char) -> *mut c_char;
        fn st_apple_free(pointer: *mut c_char);
    }

    let ui = CString::new(i18n::current().code()).map_err(|e| e.to_string())?;
    let reply = unsafe {
        let pointer = st_apple_extract(png.as_ptr(), png.len() as isize, ui.as_ptr());
        if pointer.is_null() {
            return Err("Vision".into());
        }
        let reply = CStr::from_ptr(pointer).to_string_lossy().into_owned();
        st_apple_free(pointer);
        reply
    };
    let value: serde_json::Value = serde_json::from_str(&reply).map_err(|e| e.to_string())?;
    match value["error"].as_str() {
        Some(error) => Err(error.into()),
        None => {
            let lines: Vec<crate::list::Line> = serde_json::from_value(value["lines"].clone()).unwrap_or_default();
            if let Some(rows) = crate::list::table(&lines) {
                return Ok(vec![crate::clip::Block { text: None, rows: Some(rows) }]);
            }
            serde_json::from_value(value["blocks"].clone()).map_err(|e| e.to_string())
        }
    }
}

#[cfg(windows)]
pub fn extract(png: &[u8]) -> Result<Vec<crate::clip::Block>, String> {
    crate::ocr::read(png)
}

#[cfg(not(any(target_os = "macos", windows)))]
pub fn extract(_: &[u8]) -> Result<Vec<crate::clip::Block>, String> {
    Err("macOS only".into())
}

/// 화면 영역의 QR·바코드. 기기 안에서 처리한다.
#[cfg(target_os = "macos")]
pub fn codes(png: &[u8]) -> Vec<crate::codes::Code> {
    use std::ffi::{c_char, CStr};

    extern "C" {
        fn st_apple_codes(data: *const u8, length: isize) -> *mut c_char;
        fn st_apple_free(pointer: *mut c_char);
    }

    unsafe {
        let pointer = st_apple_codes(png.as_ptr(), png.len() as isize);
        if pointer.is_null() {
            return Vec::new();
        }
        let codes = serde_json::from_slice(CStr::from_ptr(pointer).to_bytes()).unwrap_or_default();
        st_apple_free(pointer);
        codes
    }
}

#[cfg(not(target_os = "macos"))]
pub fn codes(png: &[u8]) -> Vec<crate::codes::Code> {
    crate::barcode::read(png)
}

/// 기기 내 모델의 상태
#[cfg(target_os = "macos")]
pub fn model_status() -> &'static str {
    extern "C" {
        fn st_apple_model_status() -> i32;
    }
    match unsafe { st_apple_model_status() } {
        0 => "ready",
        1 => "off",
        2 => "preparing",
        _ => "unsupported",
    }
}

#[cfg(not(target_os = "macos"))]
pub fn model_status() -> &'static str {
    "unsupported"
}

/// 기기 내 모델에 글을 맡긴다. `structured` 면 할 일 목록 JSON 이 온다.
#[cfg(target_os = "macos")]
pub fn respond(system: &str, text: &str, structured: bool) -> Result<String, String> {
    use std::ffi::{c_char, CStr, CString};

    extern "C" {
        fn st_apple_respond(
            system: *const c_char,
            text: *const u8,
            length: isize,
            structured: bool,
            ui: *const c_char,
        ) -> *mut c_char;
        fn st_apple_free(pointer: *mut c_char);
    }

    let system = CString::new(system.replace('\0', "")).map_err(|e| e.to_string())?;
    let ui = CString::new(i18n::current().code()).map_err(|e| e.to_string())?;
    let reply = unsafe {
        let pointer = st_apple_respond(system.as_ptr(), text.as_ptr(), text.len() as isize, structured, ui.as_ptr());
        if pointer.is_null() {
            return Err("FoundationModels".into());
        }
        let reply = CStr::from_ptr(pointer).to_string_lossy().into_owned();
        st_apple_free(pointer);
        reply
    };
    parse_reply(&reply).map(|t| t.translation).map_err(|e| e.message)
}

#[cfg(not(target_os = "macos"))]
pub fn respond(_: &str, _: &str, _: bool) -> Result<String, String> {
    Err("macOS only".into())
}

/// Apple 번역을 쓸 수 있는 macOS 인지.
pub fn available() -> bool {
    #[cfg(target_os = "macos")]
    {
        extern "C" {
            fn st_apple_available() -> bool;
        }
        unsafe { st_apple_available() }
    }
    #[cfg(not(target_os = "macos"))]
    false
}

/// 설정 화면에 보여줄 언어팩 상태. 원문은 알 수 없어 영어(번역 언어가 영어면 화면 언어)를 기준으로 한다.
pub fn pack_status(language: &str) -> (&'static str, &'static str) {
    let Ok(target) = language_code(language) else {
        return ("en", "unsupported");
    };
    let source = match (target, i18n::current().code()) {
        ("en", "en") => "ko",
        ("en", ui) => ui,
        _ => "en",
    };
    (source, raw_pack_status(source, target))
}

#[cfg(target_os = "macos")]
fn raw_pack_status(source: &str, target: &str) -> &'static str {
    use std::ffi::{c_char, CString};

    extern "C" {
        fn st_apple_pack_status(source: *const c_char, target: *const c_char) -> i32;
    }
    let (Ok(source), Ok(target)) = (CString::new(source), CString::new(target)) else {
        return "unsupported";
    };
    match unsafe { st_apple_pack_status(source.as_ptr(), target.as_ptr()) } {
        0 => "installed",
        1 => "needed",
        _ => "unsupported",
    }
}

#[cfg(not(target_os = "macos"))]
fn raw_pack_status(_: &str, _: &str) -> &'static str {
    "unsupported"
}

/// 설정의 번역 언어 이름을 언어 코드로 바꾼다.
fn language_code(language: &str) -> Result<&'static str, String> {
    match language {
        "Korean" => Ok("ko"),
        "English" => Ok("en"),
        "Vietnamese" => Ok("vi"),
        "Japanese" => Ok("ja"),
        "Simplified Chinese" => Ok("zh-Hans"),
        other => {
            let label = tr(
                "Apple 번역에서 지원하지 않는 번역 언어",
                "Apple Translation does not support this language",
                "Apple Translation không hỗ trợ ngôn ngữ này",
            );
            Err(format!("{label}: {other}"))
        }
    }
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn parse_reply(json: &str) -> Result<Translation, Failure> {
    let value: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    if let Some(error) = value["error"].as_str() {
        return Err(Failure {
            message: error.into(),
            fix: serde_json::from_value(value["fix"].clone()).ok(),
            engine: None,
        });
    }
    let field = |name: &str| value[name].as_str().unwrap_or_default().trim().to_string();
    Ok(Translation {
        translation: field("translation"),
        original: field("original"),
        source: value["source"].as_str().map(str::to_string),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reply_error_becomes_err() {
        let e = parse_reply(r#"{"translation":"","original":"x","error":"언어팩 필요","fix":"language"}"#);
        assert_eq!(e.unwrap_err().fix, Some(crate::translator::Fix::Language));
        let e = parse_reply(r#"{"error":"실패"}"#);
        assert_eq!(e, Err("실패".to_string().into()));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn todo_schema_is_accepted() {
        extern "C" {
            fn st_apple_schema_ok() -> bool;
        }
        assert!(unsafe { st_apple_schema_ok() });
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn ids_do_not_change_the_detected_language() {
        extern "C" {
            fn st_apple_detect(text: *const std::ffi::c_char) -> *mut std::ffi::c_char;
            fn st_apple_free(pointer: *mut std::ffi::c_char);
        }
        let detect = |text: &str| unsafe {
            let text = std::ffi::CString::new(text).unwrap();
            let found = st_apple_detect(text.as_ptr());
            let code = std::ffi::CStr::from_ptr(found).to_string_lossy().into_owned();
            st_apple_free(found);
            code
        };
        // ID 와 비밀값은 모두 지어낸 값이다.
        let ids = "Tenant ID : 0a1b2c3d-1e97-4b2b-b513-12345b3f6abc\nApplication ID : 1fd23bb4-6cfe-4aeb-9572-b123c9055e0b\nClient secret : AbC1D~EFgHiJ2klmnoPQr3St~UvwXyzab_CD0.eFg";
        for (code, text) in [
            ("en", ids),
            ("en", "Application ID : 1fd23bb4-6cfe-4aeb-9572-b123c9055e0b"),
            ("en", "Open"),
            ("ko", "API 키 abc123 확인"),
            ("ja", "2026年12月25日に会議"),
            ("vi", "Cuộc họp lúc 10 giờ ngày 25/12"),
            ("nl", "De vergadering is morgen om 10 uur"),
            ("nl", "Dank je wel"),
            ("fr", "Merci beaucoup"),
        ] {
            assert_eq!(detect(text), code, "{text}");
        }
    }

    /// 기기 내 모델이 준비된 Mac 에서: cargo test on_device_model -- --ignored --nocapture
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore]
    fn on_device_model() {
        use crate::translator::{task_prompt, Task};
        println!("{}", model_status());
        let text = "Minh: please send the sales report by Friday. An: I will book the room tomorrow at 3 PM.";
        for task in [Task::Summary, Task::Tasks] {
            let system = task_prompt(task, "Korean", "2026-12-22", "");
            println!("{:?}", crate::local::analyze(task, text, &system, || true));
        }
    }

    /// 실제 Apple 번역과 OCR 을 호출한다. 메인 루프와 언어팩이 필요해 기본 실행에서는 뺀다.
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore]
    fn live_translation() {
        let text = "The meeting starts at 3 PM.\n\n- Please bring your laptop.";
        println!("{:?}", translate(Input::Text(text.into()), "Korean"));
        if let Ok(path) = std::env::var("SNAP_TEST_PNG") {
            let png = std::fs::read(path).unwrap();
            println!("{:?}", translate(Input::Image(png), "Korean"));
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
mod code_tests {
    /// SNAPI_OCR_PNG=파일 cargo test text_from_file -- --ignored --nocapture
    #[test]
    #[ignore]
    fn text_from_file() {
        let png = std::fs::read(std::env::var("SNAPI_OCR_PNG").unwrap()).unwrap();
        let start = std::time::Instant::now();
        println!("{:?} {:?}", super::recognize(&png), start.elapsed());
    }

    /// 준비할 때 그린 글자가 실제로 읽히는지: cargo test warm_up -- --ignored --nocapture
    #[test]
    #[ignore]
    fn warm_up_makes_reading_fast() {
        for _ in 0..2 {
            let start = std::time::Instant::now();
            super::prepare();
            println!("warm up {:?}", start.elapsed());
        }
    }

    /// SNAPI_TABLE_PNG=파일[:파일…] cargo test table_from_file -- --ignored --nocapture
    #[test]
    #[ignore]
    fn table_from_file() {
        for path in std::env::var("SNAPI_TABLE_PNG").unwrap().split(':') {
            let blocks = super::extract(&std::fs::read(path).unwrap()).unwrap();
            println!("== {path}\n-- read\n{blocks:?}");
            println!("-- result\n{}", crate::clip::plain(&crate::clip::tidy(blocks)));
        }
    }

    /// SNAPI_CODES_PNG=파일 cargo test codes_from_file -- --ignored --nocapture
    #[test]
    #[ignore]
    fn codes_from_file() {
        let png = std::fs::read(std::env::var("SNAPI_CODES_PNG").unwrap()).unwrap();
        println!("{:?}", super::codes(&png));
    }
}
