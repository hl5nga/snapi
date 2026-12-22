//! 화면 언어(한국어, 영어, 베트남어). 문구는 쓰는 곳에 `tr(ko, en, vi)` 로 적는다.
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum UiLanguage {
    Ko,
    En,
    Vi,
}

impl UiLanguage {
    /// 저장된 값이 없을 때는 macOS 의 첫 번째 선호 언어를 따른다. 셋에 없으면 영어.
    pub fn system() -> Self {
        preferred_locale().map_or(Self::En, |code| Self::from_code(&code))
    }

    #[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
    fn from_code(code: &str) -> Self {
        match code.split('-').next() {
            Some("ko") => Self::Ko,
            Some("vi") => Self::Vi,
            _ => Self::En,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Ko => "ko",
            Self::En => "en",
            Self::Vi => "vi",
        }
    }
}

fn preferred_locale() -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        objc2_foundation::NSLocale::preferredLanguages()
            .firstObject()
            .map(|code| code.to_string())
    }
    #[cfg(windows)]
    {
        let mut name = [0u16; 85];
        let length = unsafe {
            windows_sys::Win32::Globalization::GetUserDefaultLocaleName(name.as_mut_ptr(), name.len() as i32)
        };
        (length > 1).then(|| String::from_utf16_lossy(&name[..length as usize - 1]))
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    None
}

/// 번역 언어의 기본값. macOS 선호 언어를 따르고, 목록에 없으면 영어.
pub fn system_translation_language() -> &'static str {
    translation_language(preferred_locale().as_deref().unwrap_or("en"))
}

fn translation_language(code: &str) -> &'static str {
    match code.split('-').next() {
        Some("ko") => "Korean",
        Some("vi") => "Vietnamese",
        Some("ja") => "Japanese",
        Some("zh") => "Simplified Chinese",
        _ => "English",
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0); // 0 = ko

pub fn set(language: UiLanguage) {
    CURRENT.store(language as u8, Ordering::Relaxed);
}

pub fn current() -> UiLanguage {
    match CURRENT.load(Ordering::Relaxed) {
        1 => UiLanguage::En,
        2 => UiLanguage::Vi,
        _ => UiLanguage::Ko,
    }
}

pub fn tr(ko: &'static str, en: &'static str, vi: &'static str) -> &'static str {
    match current() {
        UiLanguage::Ko => ko,
        UiLanguage::En => en,
        UiLanguage::Vi => vi,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translation_language_follows_locale() {
        assert_eq!(translation_language("vi-VN"), "Vietnamese");
        assert_eq!(translation_language("zh-Hans-CN"), "Simplified Chinese");
        assert_eq!(translation_language("fr-FR"), "English");
    }

    #[test]
    fn locale_codes_map_to_ui_language() {
        assert_eq!(UiLanguage::from_code("ko-KR"), UiLanguage::Ko);
        assert_eq!(UiLanguage::from_code("vi-VN"), UiLanguage::Vi);
        assert_eq!(UiLanguage::from_code("ja-JP"), UiLanguage::En);
    }
}
