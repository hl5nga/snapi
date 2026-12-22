use crate::i18n::UiLanguage;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    System,
    Light,
    Dark,
    Purple,
}

/// 글자를 읽을 수 있게 결과 창 불투명도는 이 값 아래로 내리지 않는다.
const MIN_OPACITY: u8 = 50;

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Engine {
    Apple,
    Ai,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Claude,
    Gemini,
}

impl Provider {
    #[cfg(target_os = "macos")]
    pub fn account(self) -> &'static str {
        match self {
            Provider::Claude => "Claude",
            Provider::Gemini => "Gemini",
        }
    }
}

/// API 키는 여기에 넣지 않는다. 키체인에만 저장한다.
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub language: String,
    pub ui_language: UiLanguage,
    pub engine: Engine,
    pub theme: Theme,
    pub result_opacity: u8, // 퍼센트
    pub provider: Provider,
    pub claude_model: String,
    pub gemini_model: String,
    pub text_shortcut: String,
    pub image_shortcut: String,
    pub copy_shortcut: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: crate::i18n::system_translation_language().into(),
            ui_language: UiLanguage::system(),
            engine: if crate::apple::available() {
                Engine::Apple
            } else {
                Engine::Ai
            },
            theme: Theme::System,
            result_opacity: 100,
            provider: Provider::Claude,
            claude_model: "claude-haiku-5-5".into(),
            gemini_model: "gemini-3.8-flash".into(),
            text_shortcut: "Alt+Shift+KeyT".into(),
            image_shortcut: "Alt+Shift+KeyI".into(),
            copy_shortcut: "Alt+Shift+KeyM".into(),
        }
    }
}

impl Settings {
    pub fn model(&self) -> &str {
        match self.provider {
            Provider::Claude => &self.claude_model,
            Provider::Gemini => &self.gemini_model,
        }
    }

    /// 결과 창 불투명도 (0.5 ~ 1.0)
    pub fn result_alpha(&self) -> f64 {
        f64::from(self.result_opacity.clamp(MIN_OPACITY, 100)) / 100.0
    }

    pub fn load(path: &Path) -> Self {
        let mut settings: Self = fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if !crate::apple::available() {
            settings.engine = Engine::Ai; // 구버전 macOS 에서는 항상 실패하므로
        }
        settings
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }
}

#[cfg(target_os = "macos")]
pub mod keychain {
    use super::Provider;
    use keyring::Entry;

    fn entry(p: Provider) -> Result<Entry, String> {
        Entry::new("snaptranslate", p.account()).map_err(|e| e.to_string())
    }

    pub fn read(p: Provider) -> String {
        entry(p)
            .ok()
            .and_then(|e| e.get_password().ok())
            .unwrap_or_default()
    }

    pub fn save(p: Provider, key: &str) -> Result<(), String> {
        entry(p)?.set_password(key).map_err(|e| e.to_string())
    }

    pub fn delete(p: Provider) -> Result<(), String> {
        entry(p)?.delete_credential().map_err(|e| e.to_string())
    }
}

#[cfg(not(target_os = "macos"))]
pub mod keychain {
    use super::Provider;

    pub fn read(_: Provider) -> String {
        String::new()
    }

    pub fn delete(_: Provider) -> Result<(), String> {
        Ok(())
    }

    pub fn save(_: Provider, _: &str) -> Result<(), String> {
        Err(crate::i18n::tr(
            "이 운영체제는 아직 지원하지 않습니다.",
            "This operating system is not supported yet.",
            "Hệ điều hành này chưa được hỗ trợ.",
        )
        .into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opacity_stays_readable() {
        let mut s = Settings::default();
        s.result_opacity = 0;
        assert_eq!(s.result_alpha(), 0.5);
        s.result_opacity = 200;
        assert_eq!(s.result_alpha(), 1.0);
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let s: Settings =
            serde_json::from_str(r#"{"language":"English","provider":"gemini"}"#).unwrap();
        assert_eq!(s.language, "English");
        assert_eq!(s.engine, Engine::Apple);
        assert_eq!(s.model(), "gemini-3.8-flash");
        assert_eq!(s.text_shortcut, "Alt+Shift+KeyT");
    }
}
