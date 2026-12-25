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

/// 첫 글자 인식이 오래 걸리지 않게 뒤에서 미리 준비한다.
pub fn warm_up() {
    #[cfg(target_os = "macos")]
    {
        extern "C" {
            fn st_apple_warm_up();
        }
        std::thread::spawn(|| unsafe { st_apple_warm_up() });
    }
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
        extern "C" {
            fn st_apple_warm_up();
        }
        for _ in 0..2 {
            let start = std::time::Instant::now();
            unsafe { st_apple_warm_up() };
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
