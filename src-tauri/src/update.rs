//! 새 버전 알림. GitHub 릴리스의 버전만 확인하고, 받는 것과 설치는 사용자가 한다.
use std::time::Duration;

const LATEST: &str = "https://api.github.com/repos/hl5nga/snapi/releases/latest";
pub const PAGE: &str = "https://github.com/hl5nga/snapi/releases/latest";
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

/// 지금보다 새로운 버전이 있으면 그 번호. 보내는 것은 앱 이름뿐이다.
pub async fn check() -> Result<Option<String>, String> {
    let response = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .user_agent("snapi")
        .build()
        .and_then(|client| client.get(LATEST).build().map(|request| (client, request)))
        .map_err(|e| e.to_string())?;
    let response = response.0.execute(response.1).await.map_err(|e| e.to_string())?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(None); // 아직 공개한 릴리스가 없다
    }
    let body: serde_json::Value = response.error_for_status().map_err(|e| e.to_string())?.json().await.map_err(|e| e.to_string())?;
    Ok(newer(body["tag_name"].as_str().unwrap_or(""), CURRENT))
}

/// `v1.2.3` 이 더 새 버전이면 `1.2.3`
fn newer(tag: &str, current: &str) -> Option<String> {
    let parse = |v: &str| -> Option<[u32; 3]> {
        let parts: Vec<_> = v.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
        parts.try_into().ok()
    };
    let version = tag.strip_prefix('v').unwrap_or(tag);
    (parse(version)? > parse(current)?).then(|| version.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_higher_version_is_reported() {
        assert_eq!(newer("v0.10.0", "0.9.9").as_deref(), Some("0.10.0"));
        for tag in ["v0.9.9", "0.9.8", "", "v1.0", "v1.0.0-beta", "<b>9.9.9"] {
            assert_eq!(newer(tag, "0.9.9"), None, "{tag}");
        }
        assert!(newer("999.0.0", CURRENT).is_some());
    }
}
