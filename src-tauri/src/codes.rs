//! 화면에서 읽은 QR·바코드를 보여줄 모양으로 만든다.
//! 코드의 내용은 믿을 수 없는 자료다. 링크는 http/https 만 열고, Wi-Fi 비밀번호는 화면에 보내지 않는다.

use crate::i18n::tr;

#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Code {
    pub symbology: String,
    pub value: String,
}

/// 결과 창에 보내는 모양
#[derive(serde::Serialize)]
pub struct View {
    pub kind: &'static str,
    /// 웹 주소라면 열기 전에 크게 보여줄 도메인
    pub domain: Option<String>,
    pub text: String,
    /// 따로 복사할 비밀번호가 있다
    pub secret: bool,
}

impl Code {
    fn kind(&self) -> &'static str {
        match self.symbology.trim_start_matches("VNBarcodeSymbology") {
            "QR" => "QR",
            "EAN13" => "EAN-13",
            "UPCA" => "UPC-A",
            "EAN8" => "EAN-8",
            "Code128" => "Code 128",
            s if s.starts_with("Code39") => "Code 39",
            "DataMatrix" => "Data Matrix",
            "PDF417" => "PDF417",
            _ => "Barcode",
        }
    }

    /// 열어도 되는 웹 주소
    pub fn url(&self) -> Option<reqwest::Url> {
        reqwest::Url::parse(self.value.trim())
            .ok()
            .filter(|u| matches!(u.scheme(), "http" | "https") && u.host_str().is_some())
    }

    pub fn password(&self) -> Option<String> {
        wifi(&self.value)?.into_iter().find(|(k, v)| k == "P" && !v.is_empty()).map(|(_, v)| v)
    }

    /// 복사할 글. Wi-Fi 는 이름만 (비밀번호는 따로).
    pub fn copy_text(&self) -> String {
        match wifi(&self.value) {
            Some(fields) => fields.into_iter().find(|(k, _)| k == "S").map(|(_, v)| v).unwrap_or_default(),
            None => self.value.clone(),
        }
    }

    /// 화면에 보여줄 글
    pub fn display(&self) -> String {
        if let Some(fields) = wifi(&self.value) {
            let get = |key: &str| fields.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()).unwrap_or("");
            let mut lines = vec![format!("Wi-Fi: {}", get("S"))];
            if !get("T").is_empty() {
                lines.push(format!("{}: {}", tr("보안", "Security", "Bảo mật"), get("T")));
            }
            if !get("P").is_empty() {
                lines.push(format!("{}: ••••••••", tr("비밀번호", "Password", "Mật khẩu")));
            }
            return lines.join("\n");
        }
        contact(&self.value).unwrap_or_else(|| self.value.clone())
    }

    pub fn view(&self) -> View {
        View {
            kind: self.kind(),
            domain: self.url().and_then(|u| u.host_str().map(str::to_string)),
            text: self.display(),
            secret: self.password().is_some(),
        }
    }
}

/// `WIFI:T:WPA;S:name;P:pass;;` 를 항목으로 나눈다. `\` 는 다음 글자를 그대로 쓴다.
fn wifi(value: &str) -> Option<Vec<(String, String)>> {
    let body = value.get(..5).filter(|p| p.eq_ignore_ascii_case("WIFI:")).map(|_| &value[5..])?;
    let mut fields = Vec::new();
    let mut part = String::new();
    let mut chars = body.chars();
    let mut push = |part: &mut String| {
        if let Some((key, value)) = part.split_once(':') {
            fields.push((key.to_ascii_uppercase(), value.to_string()));
        }
        part.clear();
    };
    while let Some(c) = chars.next() {
        match c {
            '\\' => part.extend(chars.next()),
            ';' => push(&mut part),
            c => part.push(c),
        }
    }
    push(&mut part);
    Some(fields)
}

/// vCard 는 사람이 읽을 항목만 고른다.
fn contact(value: &str) -> Option<String> {
    if !value.trim_start().to_ascii_uppercase().starts_with("BEGIN:VCARD") {
        return None;
    }
    let lines: Vec<String> = value
        .lines()
        .filter_map(|line| {
            let (key, content) = line.split_once(':')?;
            let label = match key.split(';').next()?.trim().to_ascii_uppercase().as_str() {
                "FN" => tr("이름", "Name", "Tên"),
                "TEL" => tr("전화", "Phone", "Điện thoại"),
                "EMAIL" => tr("이메일", "Email", "Email"),
                "ORG" => tr("회사", "Company", "Công ty"),
                "URL" => "URL",
                _ => return None,
            };
            Some(format!("{label}: {}", content.trim().trim_end_matches(';')))
        })
        .collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(value: &str) -> Code {
        Code { symbology: "VNBarcodeSymbologyQR".into(), value: value.into() }
    }

    #[test]
    fn only_web_addresses_can_be_opened() {
        assert_eq!(code("https://example.com/a?b=1").view().domain.as_deref(), Some("example.com"));
        for value in ["file:///etc/passwd", "javascript:alert(1)", "tel:123", "-a Calculator", "8801234567893"] {
            assert!(code(value).url().is_none(), "{value}");
        }
    }

    #[test]
    fn wifi_password_is_masked() {
        let wifi = code(r"WIFI:T:WPA;S:Cafe\;1;P:p\:ss;;");
        assert_eq!(wifi.password().as_deref(), Some("p:ss"));
        assert_eq!(wifi.copy_text(), "Cafe;1");
        assert!(wifi.display().contains("Cafe;1") && !wifi.display().contains("p:ss"));
        assert!(wifi.view().secret);
    }

    #[test]
    fn contact_card_shows_fields() {
        let card = code("BEGIN:VCARD\nVERSION:3.0\nFN:Kim\nTEL;TYPE=CELL:010\nEND:VCARD");
        let text = card.display();
        assert!(text.contains("Kim") && text.contains("010") && !text.contains("VERSION"));
    }
}
