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

/// 번역문의 말투. AI 번역에만 쓴다.
#[derive(Clone, Copy, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    #[default]
    Default,
    Polite,
    Casual, // 친근하지만 존대
    Friend, // 친한 친구에게 하는 반말
}

/// ChatGPT 인증 방식. 다른 회사는 API 키만 쓴다.
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Auth {
    Key,
    Subscription,
}

impl Provider {
    /// 화면과 주고받는 이름
    pub fn name(self) -> &'static str {
        match self {
            Provider::Claude => "claude",
            Provider::Gemini => "gemini",
            Provider::ChatGpt => "chatgpt",
        }
    }

    #[cfg(any(target_os = "macos", windows))]
    pub fn account(self) -> &'static str {
        match self {
            Provider::Claude => "Claude",
            Provider::Gemini => "Gemini",
            Provider::ChatGpt => "OpenAI",
        }
    }
}

/// 늘 같은 말로 옮길 용어. language 가 비어 있으면 모든 번역 언어에 쓴다.
#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Term {
    pub from: String,
    pub to: String,
    pub language: String,
}

const MOST_TERMS: usize = 200;
const LONGEST_TERM: usize = 100;

/// 사용자가 추가한 다듬기 형식. how 가 비어 있으면 이름대로 다듬는다.
#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Style {
    pub name: String,
    pub how: String,
}

/// 받아쓴 글을 다듬는 방법. 하나만 고른다.
#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum VoiceTidy {
    #[default]
    #[serde(alias = "words")] // 없앤 "영어 단어 바꾸기"를 골라 둔 설정
    Off,
    Gemini, // 받아쓴 글을 Gemini 에 보내 다듬는다
}

pub const FN_KEY: &str = "Fn";
/// Fn 이 없는 키보드에서도 쓸 수 있게 함께 등록하는 단축키
pub const VOICE_BACKUP: &str = "Alt+Shift+KeyV";

const MOST_STYLES: usize = 20;
const LONGEST_NAME: usize = 30;
const LONGEST_HOW: usize = 300;

/// API 키는 여기에 넣지 않는다. 키체인에만 저장한다.
#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub language: String,
    pub send_language: String, // 내 번역 언어로 쓴 글을 번역할 때
    pub send_languages: std::collections::BTreeMap<String, String>, // 앱(번들 ID)별로 마지막에 고른 것
    pub tone: Tone, // AI 번역의 기본 말투
    pub tones: std::collections::BTreeMap<String, Tone>, // 앱별로 마지막에 고른 말투
    pub glossary: Vec<Term>,
    pub styles: Vec<Style>,
    pub ui_language: UiLanguage,
    pub engine: Engine,
    pub theme: Theme,
    pub result_opacity: u8, // 퍼센트
    pub check_updates: bool,
    pub provider: Provider,
    pub claude_model: String,
    pub gemini_model: String,
    pub openai_model: String,
    pub chatgpt_auth: Auth,
    pub text_shortcut: String,
    pub image_shortcut: String,
    pub copy_shortcut: String,
    pub refine_shortcut: String,
    pub page_shortcut: String,
    pub voice_shortcut: String,
    pub voice_language: String, // 음성 인식 언어: "Korean", "English" 는 고정, 그 밖(비어 있음, "Input")은 입력 소스를 따른다
    pub voice_tidy: VoiceTidy,  // 받아쓴 글을 다듬는 방법. 기본은 사용 안 함
    pub voice_sound: bool,      // 음성 입력의 시작·완료·시간 임박 효과음
    pub voice_english: bool,    // 한글로 받아써진 영어 낱말을 영어로 쓴다. 기본은 꺼짐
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
            tone: Tone::Default,
            tones: Default::default(),
            glossary: Vec::new(),
            styles: Vec::new(),
            ui_language: UiLanguage::system(),
            engine: if crate::apple::available() {
                Engine::Apple
            } else {
                Engine::Ai
            },
            theme: Theme::System,
            result_opacity: 100,
            check_updates: true,
            provider: Provider::Claude,
            claude_model: "claude-haiku-5-5".into(),
            gemini_model: "gemini-3.8-flash".into(),
            openai_model: "gpt-6-luna".into(),
            chatgpt_auth: Auth::Key,
            text_shortcut: shortcut("T"),
            image_shortcut: shortcut("I"),
            copy_shortcut: shortcut("M"),
            refine_shortcut: shortcut("Y"),
            page_shortcut: "Alt+Shift+KeyH".into(),
            // Fn 은 macOS 에서만 감지한다. Fn 을 골라도 VOICE_BACKUP 은 함께 동작한다.
            voice_shortcut: if cfg!(target_os = "macos") { FN_KEY } else { VOICE_BACKUP }.into(),
            voice_language: String::new(),
            voice_tidy: VoiceTidy::Off,
            voice_sound: true,
            voice_english: false,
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

    /// 설정에서 고정한 음성 인식 언어. 없으면 입력 소스를 따른다.
    pub fn voice_fixed(&self) -> Option<&'static str> {
        match self.voice_language.as_str() {
            "Korean" => Some("ko-KR"),
            "English" => Some("en-US"),
            _ => None,
        }
    }

    /// 고정한 언어. 고정하지 않았고 입력 소스가 한·영이 아니면 화면·번역 언어를 따른다.
    pub fn voice_locale(&self) -> &'static str {
        // 시스템 첫 언어가 영어여도 Snapi 를 한국어로 쓰면 한국어로 말한다.
        let korean = self.ui_language == UiLanguage::Ko || self.language == "Korean";
        match self.voice_language.as_str() {
            "Korean" => "ko-KR",
            "English" => "en-US",
            _ if korean => "ko-KR",
            _ => "en-US",
        }
    }

    pub fn engine_name(&self) -> &'static str {
        match self.engine {
            Engine::Apple => "apple",
            Engine::Ai => self.provider.name(),
        }
    }

    /// 앱에서 따로 고른 말투가 없으면 기본 말투
    pub fn tone_for(&self, app: &str) -> Tone {
        self.tones.get(app).copied().unwrap_or(self.tone)
    }

    pub fn terms_for(&self, language: &str) -> Vec<Term> {
        self.glossary.iter().filter(|t| t.language.is_empty() || t.language == language).cloned().collect()
    }

    /// 빈 칸을 빼고 길이와 개수를 제한한다.
    pub fn clean_glossary(&mut self) {
        for term in &mut self.glossary {
            for text in [&mut term.from, &mut term.to] {
                *text = text.trim().chars().take(LONGEST_TERM).collect();
            }
        }
        self.glossary.retain(|t| !t.from.is_empty() && !t.to.is_empty());
        self.glossary.truncate(MOST_TERMS);
    }

    /// 이름 없는 것과 이름이 겹치는 것을 빼고 길이와 개수를 제한한다.
    pub fn clean_styles(&mut self) {
        let clean = |text: &str, most: usize| {
            let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
            line.chars().take(most).collect::<String>().trim().to_string()
        };
        let mut names = std::collections::HashSet::new();
        for style in &mut self.styles {
            *style = Style { name: clean(&style.name, LONGEST_NAME), how: clean(&style.how, LONGEST_HOW) };
        }
        self.styles.retain(|s| !s.name.is_empty() && names.insert(s.name.clone()));
        self.styles.truncate(MOST_STYLES);
    }

    /// 구독 로그인으로 번역하는지
    pub fn uses_subscription(&self) -> bool {
        self.provider == Provider::ChatGpt && self.chatgpt_auth == Auth::Subscription
    }

    /// 결과 창 불투명도 (0.5 ~ 1.0)
    pub fn result_alpha(&self) -> f64 {
        f64::from(self.result_opacity.clamp(MIN_OPACITY, 100)) / 100.0
    }

    /// 읽지 못한 값이 있으면 원본을 옆에 남기고, 읽을 수 있는 값만 살려 true 와 함께 돌려준다.
    pub fn load(path: &Path) -> (Self, bool) {
        let (mut settings, damaged) = match fs::read(path) {
            Ok(bytes) => Self::parse(&bytes),
            Err(_) => (Self::default(), false),
        };
        // 원본을 남기지 못했으면 덮어쓰지 않는다.
        if damaged && fs::copy(path, path.with_extension("broken.json")).is_ok() {
            let _ = settings.save(path);
        }
        if !crate::apple::available() {
            settings.engine = Engine::Ai; // 구버전 macOS 에서는 항상 실패하므로
        }
        if settings.engine == Engine::Apple {
            settings.tone = Tone::Default; // 설정 화면에서도 잠겨 있다
        }
        // 글자 복사가 없던 Windows 버전이 저장한 값
        if cfg!(windows) && settings.copy_shortcut == "Alt+Shift+KeyM" {
            settings.copy_shortcut = shortcut("M");
        }
        (settings, damaged)
    }

    fn parse(bytes: &[u8]) -> (Self, bool) {
        if let Ok(settings) = serde_json::from_slice(bytes) {
            return (settings, false);
        }
        let mut good = serde_json::Map::new();
        if let Ok(serde_json::Value::Object(fields)) = serde_json::from_slice(bytes) {
            for (name, value) in fields {
                let one = serde_json::Map::from_iter([(name.clone(), value.clone())]);
                if serde_json::from_value::<Self>(one.into()).is_ok() {
                    good.insert(name, value);
                }
            }
        }
        (serde_json::from_value(good.into()).unwrap_or_default(), true)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // 쓰는 중에 꺼져도 이전 파일이 남도록, 다 쓴 뒤에 바꾼다.
        let temporary = path.with_extension("tmp");
        fs::write(&temporary, json).map_err(|e| e.to_string())?;
        fs::rename(&temporary, path).map_err(|e| e.to_string())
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
    fn tone_chosen_in_an_app_wins_over_the_default() {
        let mut s = Settings { tone: Tone::Polite, ..Default::default() };
        s.tones.insert("chat".into(), Tone::Default);
        assert_eq!((s.tone_for("mail"), s.tone_for("chat")), (Tone::Polite, Tone::Default));
    }

    #[test]
    fn glossary_follows_the_language_and_drops_blanks() {
        let term = |from: &str, to: &str, language: &str| Term { from: from.into(), to: to.into(), language: language.into() };
        let mut s = Settings {
            glossary: vec![term(" Acme ", "Acme", ""), term("팀장", "trưởng nhóm", "Vietnamese"), term("x", " ", "")],
            ..Default::default()
        };
        s.clean_glossary();
        assert_eq!(s.glossary.len(), 2);
        assert_eq!(s.terms_for("English"), [term("Acme", "Acme", "")]);
        assert_eq!(s.terms_for("Vietnamese").len(), 2);
    }

    #[test]
    fn styles_need_a_unique_name() {
        let style = |name: &str, how: &str| Style { name: name.into(), how: how.into() };
        let mut s = Settings {
            styles: vec![style(" 광고\n문구 ", "짧고\n강하게"), style("", "x"), style("광고 문구", "다른 것"), style("시", "")],
            ..Default::default()
        };
        s.clean_styles();
        assert_eq!(s.styles, [style("광고 문구", "짧고 강하게"), style("시", "")]);
    }

    #[test]
    fn damaged_file_is_kept_and_good_values_survive() {
        let dir = std::env::temp_dir().join(format!("snapi-settings-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        assert!(!Settings::load(&path).1); // 처음 실행

        let original = r#"{"language":"Japanese","theme":"없는테마","resultOpacity":70}"#;
        fs::write(&path, original).unwrap();
        let (s, damaged) = Settings::load(&path);
        assert!(damaged);
        assert_eq!((s.language.as_str(), s.theme, s.result_opacity), ("Japanese", Theme::System, 70));
        assert_eq!(fs::read_to_string(dir.join("settings.broken.json")).unwrap(), original);
        assert!(!Settings::load(&path).1); // 고친 값으로 저장됐다

        fs::write(&path, "{\"language\":").unwrap();
        assert!(Settings::load(&path).1);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn spoken_language_follows_korean_screen_or_translation() {
        let locale = |voice: &str, ui_language, language: &str| {
            Settings { voice_language: voice.into(), ui_language, language: language.into(), ..Default::default() }.voice_locale()
        };
        assert_eq!(locale("", UiLanguage::Ko, "English"), "ko-KR");
        assert_eq!(locale("", UiLanguage::En, "Korean"), "ko-KR");
        assert_eq!(locale("", UiLanguage::En, "Vietnamese"), "en-US");
        assert_eq!(locale("English", UiLanguage::Ko, "Korean"), "en-US");
    }

    // 화면에 없는 id 를 찾으면 그 줄에서 스크립트가 멈춰 메뉴 전환까지 안 된다.
    #[test]
    fn settings_page_has_every_element_the_script_uses() {
        let script = include_str!("../../ui/settings.js");
        let page = include_str!("../../ui/settings.html");
        let missing: Vec<_> = script
            .split("$(\"")
            .skip(1)
            .filter_map(|part| part.split('"').next())
            .filter(|id| !page.contains(&format!("id=\"{id}\"")))
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn missing_fields_fall_back_to_defaults() {
        let s: Settings =
            serde_json::from_str(r#"{"language":"English","provider":"gemini"}"#).unwrap();
        assert_eq!(s.language, "English");
        assert_eq!(s.engine, if crate::apple::available() { Engine::Apple } else { Engine::Ai });
        assert_eq!(s.model(), "gemini-3.8-flash");
        assert_eq!(s.text_shortcut, shortcut("T"));
        assert_eq!(s.voice_tidy, VoiceTidy::Off);
        assert_eq!(s.voice_fixed(), None); // 기본은 입력 소스를 따른다
        let fixed = |v: &str| Settings { voice_language: v.into(), ..Default::default() }.voice_fixed();
        assert_eq!((fixed("Korean"), fixed("English"), fixed("Input")), (Some("ko-KR"), Some("en-US"), None));
        assert!(s.voice_sound);
        assert!(!s.voice_english);
        assert_eq!(serde_json::from_str::<VoiceTidy>("\"words\"").unwrap(), VoiceTidy::Off);
    }
}
