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
    Metallic,
    RoyalBlue,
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
    ChatGpt,
}

/// ChatGPT 인증 방식. 다른 회사는 API 키만 쓴다.
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Auth {
    Key,
    Subscription,
}

impl Provider {
    #[cfg(any(target_os = "macos", windows))]
    pub fn account(self) -> &'static str {
        match self {
            Provider::Claude => "Claude",
            Provider::Gemini => "Gemini",
            Provider::ChatGpt => "OpenAI",
        }
    }
}

/// API 키는 여기에 넣지 않는다. 키체인에만 저장한다.
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub language: String,
    pub send_language: String, // 내 번역 언어로 쓴 글을 번역할 때
    pub send_languages: std::collections::BTreeMap<String, String>, // 앱(번들 ID)별로 마지막에 고른 것
    pub ui_language: UiLanguage,
    pub engine: Engine,
    pub theme: Theme,
    pub result_opacity: u8, // 퍼센트
    pub provider: Provider,
    pub claude_model: String,
    pub gemini_model: String,
    pub openai_model: String,
    pub chatgpt_auth: Auth,
    pub text_shortcut: String,
    pub image_shortcut: String,
    pub copy_shortcut: String,
    pub page_shortcut: String,
}

/// Windows 에서 Alt+Shift 는 입력 언어 전환이라 Ctrl+Alt 를 쓴다.
fn shortcut(key: &str) -> String {
    let modifiers = if cfg!(windows) { "Control+Alt" } else { "Alt+Shift" };
    format!("{modifiers}+Key{key}")
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: crate::i18n::system_translation_language().into(),
            send_language: if crate::i18n::system_translation_language() == "English" {
                "Korean".into()
            } else {
                "English".into()
            },
            send_languages: Default::default(),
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
            openai_model: "gpt-6-luna".into(),
            chatgpt_auth: Auth::Key,
            text_shortcut: shortcut("T"),
            image_shortcut: shortcut("I"),
            copy_shortcut: "Alt+Shift+KeyM".into(),
            page_shortcut: "Alt+Shift+KeyH".into(),
        }
    }
}

impl Settings {
    pub fn model(&self) -> &str {
        match self.provider {
            Provider::Claude => &self.claude_model,
            Provider::Gemini => &self.gemini_model,
            Provider::ChatGpt => &self.openai_model,
        }
    }

    /// 구독 로그인으로 번역하는지
    pub fn uses_subscription(&self) -> bool {
        self.provider == Provider::ChatGpt && self.chatgpt_auth == Auth::Subscription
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

#[cfg(any(target_os = "macos", windows))]
pub mod keychain {
    use super::Provider;
    use keyring::Entry;

    /// 이름을 바꾸기 전에 저장한 키
    const OLD_SERVICE: &str = "snaptranslate";

    fn entry(p: Provider) -> Result<Entry, String> {
        Entry::new("snapi", p.account()).map_err(|e| e.to_string())
    }

    fn password(service: &str, p: Provider) -> Option<String> {
        Entry::new(service, p.account()).ok()?.get_password().ok()
    }

    pub fn read(p: Provider) -> String {
        if let Some(key) = password("snapi", p) {
            return key;
        }
        // 예전 이름의 키는 새 이름으로 옮기고 지운다.
        let Some(key) = password(OLD_SERVICE, p) else {
            return String::new();
        };
        if save(p, &key).is_ok() {
            if let Ok(old) = Entry::new(OLD_SERVICE, p.account()) {
                let _ = old.delete_credential();
            }
        }
        key
    }

    pub fn save(p: Provider, key: &str) -> Result<(), String> {
        entry(p)?.set_password(key).map_err(|e| e.to_string())
    }

    /// ChatGPT 로그인 토큰
    fn session() -> Result<Entry, String> {
        Entry::new("snapi", "chatgpt-session").map_err(|e| e.to_string())
    }

    pub fn read_session() -> String {
        session().ok().and_then(|e| e.get_password().ok()).unwrap_or_default()
    }

    pub fn save_session(value: &str) -> Result<(), String> {
        session()?.set_password(value).map_err(|e| e.to_string())
    }

    pub fn delete(p: Provider) -> Result<(), String> {
        entry(p)?.delete_credential().map_err(|e| e.to_string())
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
pub mod keychain {
    use super::Provider;

    pub fn read(_: Provider) -> String {
        String::new()
    }

    pub fn delete(_: Provider) -> Result<(), String> {
        Ok(())
    }

    pub fn read_session() -> String {
        String::new()
    }

    pub fn save_session(_: &str) -> Result<(), String> {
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
        assert_eq!(s.engine, if crate::apple::available() { Engine::Apple } else { Engine::Ai });
        assert_eq!(s.model(), "gemini-3.8-flash");
        assert_eq!(s.text_shortcut, shortcut("T"));
    }
}
