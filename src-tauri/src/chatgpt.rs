//! "Continue with ChatGPT": 사용자의 ChatGPT 요금제 한도로 번역한다.
//! OpenAI 가 오픈소스·로컬 앱에 제공하는 OAuth(PKCE, 루프백) 방식이다.
//! https://developers.openai.com/siwc/token-sharing-open-source
//! 토큰은 키체인에만 두고 화면(webview)과 로그로 내보내지 않는다.

use crate::{i18n::tr, settings::keychain};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const AUTHORIZE: &str = "https://auth.openai.com/api/accounts/authorize";
const TOKEN: &str = "https://auth.openai.com/api/accounts/oauth/token";
const DISCOVERY: &str = "https://auth.openai.com/.well-known/openid-configuration";
const RESOURCE: &str = "https://api.openai.com/v1";
const FIRST_CLIENT: &str = "dynamic_agent_client"; // 첫 등록에만 쓴다
const PLAN_SCOPE: &str = "chatgpt.tokens.use.direct";
const SCOPES: &str = "openid profile email offline_access resource.invoke chatgpt.tokens.use.direct";
const CALLBACK: &str = "/auth/callback";

#[derive(Serialize, Deserialize, Default)]
struct Session {
    host_id: String,   // 이 Mac 을 나타내는 임의 값
    client_id: String, // 처음 로그인할 때 발급된다
    access_token: String,
    refresh_token: String,
    expires_at: u64,
}

fn load() -> Session {
    serde_json::from_str(&keychain::read_session()).unwrap_or_default()
}

fn store(session: &Session) -> Result<(), String> {
    keychain::save_session(&serde_json::to_string(session).map_err(|e| e.to_string())?)
}

pub fn signed_in() -> bool {
    !load().refresh_token.is_empty()
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn random<const N: usize>() -> Result<[u8; N], String> {
    let mut bytes = [0u8; N];
    getrandom::getrandom(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes)
}

fn token() -> Result<String, String> {
    Ok(URL_SAFE_NO_PAD.encode(random::<32>()?))
}

fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

fn uuid() -> Result<String, String> {
    let mut b = random::<16>()?;
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    let hex: String = b.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("{}-{}-{}-{}-{}", &hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..]))
}

fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())
}

fn failed(detail: &str) -> String {
    let label = tr("ChatGPT 로그인에 실패했습니다.", "ChatGPT sign-in failed.", "Đăng nhập ChatGPT thất bại.");
    format!("{label} {detail}")
}

async fn request_token(form: &[(&str, &str)]) -> Result<Value, (String, String)> {
    let send = async {
        let response = client()?.post(TOKEN).form(form).send().await.map_err(|e| e.to_string())?;
        let ok = response.status().is_success();
        let body: Value = response.json().await.unwrap_or(Value::Null);
        Ok::<_, String>((ok, body))
    };
    match send.await {
        Ok((true, body)) => Ok(body),
        Ok((false, body)) => {
            let code = body["error"].as_str().or_else(|| body["error"]["code"].as_str()).unwrap_or("");
            Err((code.to_string(), failed(code)))
        }
        Err(e) => Err((String::new(), failed(&e))),
    }
}

fn keep(session: &mut Session, body: &Value) -> Result<(), String> {
    let field = |name: &str| body[name].as_str().filter(|v| !v.is_empty()).map(str::to_string);
    session.access_token = field("access_token").ok_or_else(|| failed("access_token"))?;
    session.refresh_token = field("refresh_token").ok_or_else(|| failed("refresh_token"))?;
    session.expires_at = now() + body["expires_in"].as_u64().unwrap_or(3600);
    store(session)
}

/// 브라우저가 돌려보낸 요청 한 건을 읽고 안내 화면을 보여준다. 콜백이 아니면 None.
fn read_callback(mut stream: TcpStream, state: &str) -> Option<Result<(String, Option<String>), String>> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut buffer = [0u8; 8192];
    let length = stream.read(&mut buffer).ok()?;
    let request = String::from_utf8_lossy(&buffer[..length]);
    let result = parse_callback(request.split_whitespace().nth(1)?, state);
    let message = match &result {
        Some(Ok(_)) => tr("로그인했습니다. 이 창을 닫고 Snapi 로 돌아가세요.", "Signed in. Close this window and return to Snapi.", "Đã đăng nhập. Hãy đóng cửa sổ này và quay lại Snapi."),
        _ => tr("로그인하지 못했습니다.", "Sign-in did not complete.", "Đăng nhập chưa hoàn tất."),
    };
    let page = format!("<!doctype html><meta charset=\"utf-8\"><title>Snapi</title><p style=\"font:16px sans-serif\">{message}</p>");
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}",
        page.len()
    );
    result
}

/// state 가 다른 요청은 우리가 시작한 로그인이 아니므로 무시한다.
fn parse_callback(target: &str, state: &str) -> Option<Result<(String, Option<String>), String>> {
    let url = reqwest::Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
    if url.path() != CALLBACK {
        return None;
    }
    let value = |name: &str| url.query_pairs().find(|(k, _)| k == name).map(|(_, v)| v.into_owned());
    if value("state").as_deref() != Some(state) {
        return None;
    }
    if let Some(error) = value("error") {
        return Some(Err(failed(&error)));
    }
    Some(value("code").map(|code| (code, value("client_id"))).ok_or_else(|| failed("code")))
}

fn wait_for_callback(listener: TcpListener, state: String) -> Result<(String, Option<String>), String> {
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let deadline = Instant::now() + Duration::from_secs(300);
    while Instant::now() < deadline {
        if let Ok((stream, _)) = listener.accept() {
            if let Some(result) = read_callback(stream, &state) {
                return result;
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(failed(tr("시간이 초과되었습니다.", "Timed out.", "Hết thời gian chờ.")))
}

/// 브라우저로 로그인하고 토큰을 키체인에 저장한다.
pub async fn sign_in() -> Result<(), String> {
    let mut session = load();
    if session.host_id.is_empty() {
        session.host_id = format!("urn:uuid:{}", uuid()?);
    }
    let listener = TcpListener::bind("127.0.0.1:1455")
        .or_else(|_| TcpListener::bind("127.0.0.1:0"))
        .map_err(|e| failed(&e.to_string()))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let redirect = format!("http://127.0.0.1:{port}{CALLBACK}");
    let (state, nonce, verifier) = (token()?, token()?, token()?);
    let code_challenge = challenge(&verifier);
    let first = session.client_id.is_empty();
    let client_id = if first { FIRST_CLIENT } else { &session.client_id };

    let mut query = vec![
        ("client_id", client_id),
        ("redirect_uri", &redirect),
        ("response_type", "code"),
        ("scope", SCOPES),
        ("resource", RESOURCE),
        ("state", &state),
        ("nonce", &nonce),
        ("code_challenge", &code_challenge),
        ("code_challenge_method", "S256"),
        ("ext_agent_host_id", &session.host_id),
    ];
    if first {
        query.push(("agent_name_hint", "Snapi"));
    }
    let url = reqwest::Url::parse_with_params(AUTHORIZE, &query).map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    std::process::Command::new("/usr/bin/open")
        .arg(url.as_str())
        .status()
        .map_err(|e| failed(&e.to_string()))?;
    #[cfg(not(target_os = "macos"))]
    let _ = url;

    let expected = state.clone();
    let (code, issued) = tauri::async_runtime::spawn_blocking(move || wait_for_callback(listener, expected))
        .await
        .map_err(|e| e.to_string())??;
    if let Some(issued) = issued {
        session.client_id = issued;
    }
    if session.client_id.is_empty() {
        return Err(failed("client_id"));
    }
    let body = request_token(&[
        ("grant_type", "authorization_code"),
        ("client_id", &session.client_id),
        ("code", &code),
        ("code_verifier", &verifier),
        ("redirect_uri", &redirect),
        ("resource", RESOURCE),
    ])
    .await
    .map_err(|(_, message)| message)?;
    if !body["scope"].as_str().unwrap_or("").split(' ').any(|s| s == PLAN_SCOPE) {
        return Err(failed(tr(
            "요금제 사용을 허용받지 못했습니다.",
            "Plan usage was not granted.",
            "Chưa được cấp quyền dùng gói.",
        )));
    }
    keep(&mut session, &body)
}

/// 쓸 수 있는 access token. 만료가 가까우면 갱신한다.
pub async fn access_token() -> Result<String, String> {
    // refresh token 은 한 번만 쓸 수 있어 갱신은 하나씩 한다.
    static LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _guard = LOCK.lock().await;
    let mut session = load();
    let again = || tr("ChatGPT에 다시 로그인하세요.", "Sign in with ChatGPT again.", "Hãy đăng nhập lại ChatGPT.").to_string();
    if session.refresh_token.is_empty() {
        return Err(again());
    }
    if session.expires_at > now() + 60 {
        return Ok(session.access_token);
    }
    let result = request_token(&[
        ("grant_type", "refresh_token"),
        ("client_id", &session.client_id),
        ("refresh_token", &session.refresh_token),
        ("resource", RESOURCE),
    ])
    .await;
    match result {
        Ok(body) => {
            keep(&mut session, &body)?;
            Ok(session.access_token)
        }
        Err((code, _)) if code == "invalid_grant" || code.starts_with("refresh_token") => {
            forget(session);
            Err(again())
        }
        Err((_, message)) => Err(message),
    }
}

/// 토큰만 지운다. 발급받은 client_id 는 다시 로그인할 때 쓴다.
fn forget(session: Session) {
    let _ = store(&Session {
        host_id: session.host_id,
        client_id: session.client_id,
        ..Default::default()
    });
}

pub async fn sign_out() {
    let session = load();
    // 서버에서도 해지해 본다. 실패해도 이 Mac 의 토큰은 지운다.
    let revoke = async {
        let (token, client_id) = (session.refresh_token.clone(), session.client_id.clone());
        let http = client().ok()?;
        let discovery: Value = http.get(DISCOVERY).send().await.ok()?.json().await.ok()?;
        let endpoint = discovery["revocation_endpoint"].as_str()?;
        http.post(endpoint)
            .form(&[
                ("token", token.as_str()),
                ("token_type_hint", "refresh_token"),
                ("client_id", client_id.as_str()),
            ])
            .send()
            .await
            .ok()
    };
    if !session.refresh_token.is_empty() {
        revoke.await;
    } else {
        drop(revoke);
    }
    forget(session);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_matches_rfc_example() {
        // openssl 로 따로 계산한 값
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1r_wW1gFWFOEjXk"),
            "Ky8332pnMcxOtU8BbGwGcPXBrakkfCNuM6OSn-iKuBY"
        );
    }

    #[test]
    fn callback_is_accepted_only_with_our_state() {
        assert!(parse_callback("/auth/callback?code=c&state=other", "s").is_none());
        assert!(parse_callback("/favicon.ico", "s").is_none());
        assert_eq!(
            parse_callback("/auth/callback?code=c&state=s&client_id=oaiapp_1", "s"),
            Some(Ok(("c".into(), Some("oaiapp_1".into()))))
        );
        assert!(parse_callback("/auth/callback?error=access_denied&state=s", "s").unwrap().is_err());
    }

    #[test]
    fn uuid_has_version_4_shape() {
        let id = uuid().unwrap();
        assert_eq!(id.len(), 36);
        assert_eq!(&id[14..15], "4");
    }
}
