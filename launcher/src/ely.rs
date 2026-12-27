//! Ely.by as the name and skin a player shows. It is not a licence: the launcher's owner gate
//! (a Microsoft account that owns Minecraft: Java Edition) runs first and unchanged, and only
//! then does the game take the Ely.by identity. Sign-in is the browser flow with S256 PKCE.
use crate::account::{SecretStore, store};
use base64::Engine;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::io::{BufRead, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::{Duration, Instant};
use url::Url;

const KEY: &str = "ely-identity";
const SCOPE: &str = "account_info offline_access minecraft_server_session";
const REDIRECT: &str = "http://127.0.0.1:38467/oauth/ely";

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Identity {
    /// The profile UUID without dashes.
    pub uuid: String,
    pub name: String,
    pub(crate) access_token: String,
    refresh_token: String,
    expires_at: u64,
}

impl std::fmt::Debug for Identity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Identity({}, <hidden>)", self.name)
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn client_id() -> Result<String, String> {
    std::env::var("HORIZON_ELY_CLIENT_ID")
        .ok()
        .or_else(|| option_env!("HORIZON_ELY_CLIENT_ID").map(str::to_owned))
        .filter(|id| !id.trim().is_empty())
        .ok_or_else(|| "This build has no Ely.by application ID (HORIZON_ELY_CLIENT_ID).".into())
}

/// Provider bodies and URLs stay out of errors: either can echo a token.
fn answer(result: Result<ureq::Response, ureq::Error>) -> Result<Value, String> {
    match result {
        Ok(response) => response
            .into_json()
            .map_err(|_| "Ely.by sent an unreadable answer.".into()),
        Err(ureq::Error::Status(status, _)) => Err(format!("Ely.by refused the request ({status}).")),
        Err(ureq::Error::Transport(_)) => Err("Could not reach Ely.by.".into()),
    }
}

fn identity(tokens: &Value, old_refresh: Option<&str>) -> Result<Identity, String> {
    let bad = || "Ely.by sent an unreadable answer.".to_string();
    let access = tokens["access_token"].as_str().ok_or_else(bad)?;
    let refresh = tokens["refresh_token"]
        .as_str()
        .or(old_refresh)
        .ok_or_else(bad)?;
    let info = answer(
        ureq::get("https://account.ely.by/api/account/v1/info")
            .timeout(Duration::from_secs(20))
            .set("Authorization", &format!("Bearer {access}"))
            .call(),
    )?;
    let uuid = info["uuid"].as_str().ok_or_else(bad)?.replace('-', "").to_lowercase();
    let name = info["username"].as_str().ok_or_else(bad)?.to_owned();
    if uuid.len() != 32
        || !uuid.bytes().all(|b| b.is_ascii_hexdigit())
        || name.is_empty()
        || name.len() > 16
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Err(bad());
    }
    Ok(Identity {
        uuid,
        name,
        access_token: access.to_owned(),
        refresh_token: refresh.to_owned(),
        expires_at: now() + tokens["expires_in"].as_u64().unwrap_or(3600),
    })
}

fn token(fields: &[(&str, &str)]) -> Result<Value, String> {
    answer(
        ureq::post("https://account.ely.by/api/oauth2/v1/token")
            .timeout(Duration::from_secs(20))
            .send_form(fields),
    )
}

fn save(secrets: &dyn SecretStore, identity: &Identity) -> Result<(), String> {
    let text = serde_json::to_string(identity).map_err(|e| e.to_string())?;
    secrets.set(KEY, &text).map_err(|e| e.to_string())
}

pub fn saved() -> Result<Option<Identity>, String> {
    Ok(store()
        .get(KEY)?
        .and_then(|text| serde_json::from_str(&text).ok()))
}

pub fn sign_out() -> Result<(), String> {
    store().delete(KEY).map_err(|e| e.to_string())
}

/// The identity with a token good for a session, renewed when due.
pub fn current() -> Result<Option<Identity>, String> {
    let Some(old) = saved()? else {
        return Ok(None);
    };
    if old.expires_at > now() + 600 {
        return Ok(Some(old));
    }
    let id = client_id()?;
    let tokens = token(&[
        ("grant_type", "refresh_token"),
        ("refresh_token", &old.refresh_token),
        ("client_id", &id),
    ])?;
    let renewed = identity(&tokens, Some(&old.refresh_token))?;
    if renewed.uuid != old.uuid {
        return Err("Ely.by answered for another profile. Sign in again.".into());
    }
    save(store(), &renewed)?;
    Ok(Some(renewed))
}

fn random() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes))
}

fn challenge(verifier: &str) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Signs in through the browser; `show` gets the address to open.
pub fn sign_in(show: impl FnOnce(&str)) -> Result<Identity, String> {
    let id = client_id()?;
    let redirect = parse_redirect(REDIRECT)?;
    let listener = TcpListener::bind(("127.0.0.1", redirect.port().unwrap_or(38467)))
        .map_err(|_| "Could not start Ely.by browser sign-in.".to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let (state, verifier) = (random()?, random()?);
    let mut url = Url::parse("https://account.ely.by/oauth2/v1").expect("constant URL");
    url.query_pairs_mut()
        .append_pair("client_id", &id)
        .append_pair("redirect_uri", redirect.as_str())
        .append_pair("response_type", "code")
        .append_pair("code_challenge", &challenge(&verifier))
        .append_pair("code_challenge_method", "S256")
        .append_pair("scope", SCOPE)
        .append_pair("state", &state)
        .append_pair("prompt", "select_account");
    show(url.as_str());
    let (code, mut browser) = wait_code(&listener, &redirect, &state)?;
    let result = token(&[
        ("grant_type", "authorization_code"),
        ("code", &code),
        ("code_verifier", &verifier),
        ("redirect_uri", redirect.as_str()),
        ("client_id", &id),
    ])
    .and_then(|tokens| identity(&tokens, None))
    .and_then(|identity| save(store(), &identity).map(|()| identity));
    match &result {
        Ok(_) => reply(&mut browser, 200, "Signed in. Return to Elyhorizon."),
        Err(_) => reply(&mut browser, 502, "Sign-in failed. Return to Elyhorizon."),
    }
    result
}

fn wait_code(
    listener: &TcpListener,
    redirect: &Url,
    expected: &str,
) -> Result<(String, TcpStream), String> {
    let deadline = Instant::now() + Duration::from_secs(300);
    while Instant::now() < deadline {
        match listener.accept() {
            Ok((mut stream, _)) => match callback(&mut stream, redirect, expected) {
                Callback::Code(code) => return Ok((code, stream)),
                Callback::Denied => {
                    reply(&mut stream, 200, "Sign-in declined.");
                    return Err("Ely.by sign-in was declined in the browser.".into());
                }
                Callback::Ignore => reply(&mut stream, 400, "Invalid callback."),
            },
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(50))
            }
            Err(e) => return Err(e.to_string()),
        }
    }
    Err("Ely.by browser sign-in timed out.".into())
}

fn parse_redirect(value: &str) -> Result<Url, String> {
    let invalid = || {
        "Bad Ely.by redirect address.".to_owned()
    };
    let url = Url::parse(value).map_err(|_| invalid())?;
    if url.scheme() != "http"
        || url.host_str() != Some("127.0.0.1")
        || url.port().is_none_or(|port| port == 0)
        || url.path() == "/"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid());
    }
    Ok(url)
}



enum Callback {
    Code(String),
    Denied,
    Ignore,
}

fn callback_headers(stream: &mut TcpStream) -> Option<Vec<u8>> {
    stream.set_nonblocking(true).ok()?;
    let deadline = Instant::now() + Duration::from_secs(1);
    let mut headers = Vec::new();
    let result = loop {
        if Instant::now() >= deadline || headers.len() >= 8192 {
            break None;
        }
        let mut bytes = [0u8; 1024];
        match stream.read(&mut bytes) {
            Ok(0) => break None,
            Ok(n) => {
                headers.extend_from_slice(&bytes[..n]);
                if headers.len() > 8192 {
                    break None;
                }
                if headers.windows(4).any(|s| s == b"\r\n\r\n") {
                    break Some(headers);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(5))
            }
            Err(_) => break None,
        }
    };
    let _ = stream.set_nonblocking(false);
    result
}

fn callback(stream: &mut TcpStream, redirect: &Url, state: &str) -> Callback {
    // A per-read socket timeout alone permits a local slowloris to extend the
    // five-minute flow deadline indefinitely. Bound the entire HTTP header read.
    let Some(headers) = callback_headers(stream) else {
        return Callback::Ignore;
    };
    let mut reader = std::io::BufReader::new(headers.as_slice());
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return Callback::Ignore;
    }
    let mut parts = line.split_whitespace();
    if parts.next() != Some("GET") {
        return Callback::Ignore;
    }
    let Some(target) = parts
        .next()
        .filter(|s| s.starts_with('/') && !s.starts_with("//"))
    else {
        return Callback::Ignore;
    };
    let target = target.to_owned();
    if !matches!(parts.next(), Some("HTTP/1.1" | "HTTP/1.0")) || parts.next().is_some() {
        return Callback::Ignore;
    }
    let mut hosts = Vec::new();
    loop {
        let mut header = String::new();
        if reader
            .read_line(&mut header)
            .ok()
            .filter(|n| *n > 0)
            .is_none()
        {
            return Callback::Ignore;
        }
        if header == "\r\n" {
            break;
        }
        let Some((name, value)) = header.split_once(':') else {
            return Callback::Ignore;
        };
        if name.eq_ignore_ascii_case("host") {
            hosts.push(value.trim().to_owned());
        }
    }
    if hosts != [format!("127.0.0.1:{}", redirect.port().unwrap_or(80))] {
        return Callback::Ignore;
    }
    let Ok(url) = redirect.join(&target) else {
        return Callback::Ignore;
    };
    if url.origin() != redirect.origin() || url.path() != redirect.path() {
        return Callback::Ignore;
    }
    let pairs: Vec<_> = url.query_pairs().collect();
    let only = |name: &str| {
        let mut values = pairs
            .iter()
            .filter(|(key, _)| key == name)
            .map(|(_, value)| value.as_ref());
        let first = values.next()?;
        if values.next().is_some() {
            None
        } else {
            Some(first)
        }
    };
    if ["state", "iss", "code", "error"]
        .iter()
        .any(|name| pairs.iter().filter(|(key, _)| key == name).count() > 1)
        || (only("code").is_some() && only("error").is_some())
        || url.fragment().is_some()
    {
        return Callback::Ignore;
    }
    if only("state") != Some(state) || only("iss") != Some("https://account.ely.by") {
        return Callback::Ignore;
    }
    if only("error").is_some() {
        return Callback::Denied;
    }
    match only("code").filter(|s| !s.is_empty() && s.len() <= 4096) {
        Some(code) => Callback::Code(code.to_owned()),
        None => Callback::Ignore,
    }
}

fn reply(stream: &mut TcpStream, status: u16, message: &str) {
    let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));
    let body = message;
    let _ = write!(stream, "HTTP/1.1 {status} Response\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'\r\nConnection: close\r\n\r\n{body}", body.len());
}

#[cfg(test)]
mod tests {
    #[test]
    fn pkce_challenge_matches_the_rfc_example() {
        assert_eq!(
            super::challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }
}
