use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use url::Url;

const ADDRESS: &str = "127.0.0.1:53682";
pub const REDIRECT: &str = "http://127.0.0.1:53682/callback";
const API: &str = "https://discord.com/api/v10";
type Result<T> = std::result::Result<T, String>;
pub type Cancel = Arc<AtomicBool>;

#[derive(Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub global_name: Option<String>,
    pub avatar: Option<String>,
}
#[derive(Deserialize)]
pub struct Guild {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub approximate_member_count: Option<usize>,
    pub approximate_presence_count: Option<usize>,
    #[serde(default)]
    pub owner: bool,
}
pub struct Account {
    pub user: User,
    pub guilds: Vec<Guild>,
    pub avatar: Option<Vec<u8>>,
    pub client_id: String,
}
#[derive(Deserialize)]
pub struct Hook {
    pub guild_id: String,
    pub channel_id: String,
    id: String,
    token: String,
}
#[derive(Deserialize)]
struct Grant {
    access_token: String,
    token_type: String,
    scope: Option<String>,
    webhook: Option<Hook>,
}
impl Grant {
    // Discord issued this value in response to our PKCE exchange. Treat it
    // as opaque; neither punctuation nor length identifies the token type.
    fn bearer(&self) -> Result<&str> {
        if !self.token_type.eq_ignore_ascii_case("Bearer") || !header_safe(&self.access_token) {
            return Err("Discord returned an invalid bearer token. Try signing in again.".into());
        }
        Ok(&self.access_token)
    }
}

fn header_safe(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_graphic())
}
#[derive(Deserialize)]
struct Authorization {
    scopes: Vec<String>,
    application: Application,
}
#[derive(Deserialize)]
struct Application {
    id: String,
}

pub fn valid_id(s: &str) -> bool {
    (16..=20).contains(&s.len())
        && s.bytes().all(|c| c.is_ascii_digit())
        && s.parse::<u64>().is_ok()
}
fn agent_for(host: &str) -> Result<ureq::Agent> {
    let mut builder = ureq::AgentBuilder::new()
        .https_only(true)
        .redirects(0)
        .timeout(Duration::from_secs(18))
        .user_agent(concat!(
            "Ember/",
            env!("CARGO_PKG_VERSION"),
            " (Windows; Rust)"
        ));
    if let Some(proxy) = crate::proxy::for_host(host)? {
        builder = builder.proxy(proxy);
    }
    Ok(builder.build())
}
fn agent() -> Result<ureq::Agent> {
    agent_for("discord.com")
}
fn http_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(401, _) => {
            "Discord rejected the token. Check its expiration date and sign in again.".into()
        }
        ureq::Error::Status(403, _) => "You do not have permission to do that.".into(),
        ureq::Error::Status(429, _) => "Too many requests. Try again in a minute.".into(),
        ureq::Error::Status(code, _) => {
            format!("Discord returned HTTP {code}. Check your app settings.")
        }
        ureq::Error::Transport(err) => match err.kind() {
            ureq::ErrorKind::Dns => "Could not resolve the address of Discord or the proxy.",
            ureq::ErrorKind::ProxyUnauthorized => "The Windows proxy requires authentication.",
            ureq::ErrorKind::InvalidProxyUrl | ureq::ErrorKind::ProxyConnect => {
                "The Windows proxy could not connect to Discord."
            }
            ureq::ErrorKind::ConnectionFailed => {
                "Ember could not connect. Check your network and Windows proxy settings."
            }
            _ => "The request to Discord was interrupted. Try again.",
        }
        .into(),
    }
}
fn decode<T: serde::de::DeserializeOwned>(resp: ureq::Response) -> Result<T> {
    serde_json::from_reader(resp.into_reader().take(4_000_000))
        .map_err(|_| "Could not read the response from Discord.".into())
}
fn get<T: serde::de::DeserializeOwned>(a: &ureq::Agent, path: &str, token: &str) -> Result<T> {
    decode(
        a.get(&format!("{API}/{path}"))
            .set("Authorization", &format!("Bearer {token}"))
            .call()
            .map_err(http_error)?,
    )
}
pub fn cdn() -> Option<ureq::Agent> {
    agent_for("cdn.discordapp.com").ok()
}
pub fn picture(agent: &ureq::Agent, kind: &str, id: &str, hash: &str) -> Option<Vec<u8>> {
    if !valid_id(id) || !hash.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return None;
    }
    let mut buf = Vec::new();
    agent
        .get(&format!(
            "https://cdn.discordapp.com/{kind}/{id}/{hash}.png?size=64"
        ))
        .timeout(Duration::from_secs(4))
        .call()
        .ok()?
        .into_reader()
        .take(150_000)
        .read_to_end(&mut buf)
        .ok()?;
    Some(buf)
}

fn manual_bearer(input: &str) -> Result<&str> {
    let input = input.trim();
    let token = match input.split_once(' ') {
        Some((scheme, value)) if scheme.eq_ignore_ascii_case("Bearer") => {
            value.trim_start_matches(' ')
        }
        _ => input,
    };
    let body = token.trim_end_matches('=');
    if body.is_empty()
        || !body
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-._~+/".contains(&b))
    {
        return Err("Paste only your OAuth2 access token or sign in with your browser.".into());
    }
    Ok(token)
}

fn check_scopes<'a>(scopes: impl IntoIterator<Item = &'a str>) -> Result<()> {
    let mut identify = false;
    let mut guilds = false;
    for scope in scopes {
        identify |= scope == "identify";
        guilds |= scope == "guilds";
    }
    if identify && guilds {
        Ok(())
    } else {
        Err(
            "Sign-in requires the identify and guilds scopes. Try signing in with your browser."
                .into(),
        )
    }
}

pub fn login(input: String) -> Result<Account> {
    let token = manual_bearer(&input)?;
    let a = agent()?;
    // A manually supplied value has no trusted grant metadata. Only Discord
    // can confirm it is an OAuth bearer with the requested scopes.
    let info: Authorization = get(&a, "oauth2/@me", token)
        .map_err(|e| format!("Could not verify the OAuth2 token. {e}"))?;
    check_scopes(info.scopes.iter().map(String::as_str))?;
    load_account(&a, token, info.application.id)
}

fn load_account(a: &ureq::Agent, token: &str, client_id: String) -> Result<Account> {
    let user: User =
        get(a, "users/@me", token).map_err(|e| format!("Could not load your profile. {e}"))?;
    let mut guilds: Vec<Guild> = get(a, "users/@me/guilds?with_counts=true&limit=200", token)
        .map_err(|e| format!("Could not load your servers. {e}"))?;
    guilds.sort_by_cached_key(|g| g.name.to_lowercase());
    let avatar = user
        .avatar
        .as_ref()
        .and_then(|hash| picture(&cdn()?, "avatars", &user.id, hash));
    Ok(Account {
        user,
        guilds,
        avatar,
        client_id,
    })
}

fn challenge(verifier: &str) -> String {
    B64.encode(Sha256::digest(verifier.as_bytes()))
}
fn authorize_url(id: &str, state: &str, verifier: &str, server: Option<&str>) -> Url {
    let mut url = Url::parse("https://discord.com/oauth2/authorize").unwrap();
    url.query_pairs_mut().extend_pairs([
        ("client_id", id),
        ("redirect_uri", REDIRECT),
        ("response_type", "code"),
        ("state", state),
        (
            "scope",
            if server.is_some() {
                "identify webhook.incoming"
            } else {
                "identify guilds"
            },
        ),
        ("code_challenge", &challenge(verifier)),
        ("code_challenge_method", "S256"),
        ("prompt", "consent"),
    ]);
    if let Some(g) = server {
        // Discord may leave the server blank. Keep the picker available and
        // verify the returned webhook's guild in connect() before using it.
        url.query_pairs_mut().append_pair("guild_id", g);
    }
    url
}
fn callback(target: &str, state: &str) -> Option<Result<String>> {
    let query = target.strip_prefix("/callback?")?;
    let pairs = url::form_urlencoded::parse(query.as_bytes()).collect::<Vec<_>>();
    let field = |key: &str| {
        let mut found = pairs.iter().filter(|(k, _)| k == key);
        let value = found.next()?.1.as_ref();
        found.next().is_none().then_some(value)
    };
    if field("state") != Some(state)
        || pairs
            .iter()
            .any(|(k, v)| k == "iss" && v != "https://discord.com")
    {
        return None;
    }
    if field("error").is_some() {
        return Some(Err("Authorization canceled in Discord.".into()));
    }
    Some(Ok(field("code").filter(|c| !c.is_empty())?.to_owned()))
}
fn receive(mut socket: TcpStream, state: &str) -> Option<Result<String>> {
    socket.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
    socket
        .set_write_timeout(Some(Duration::from_secs(2)))
        .ok()?;
    let mut reader = BufReader::new((&socket).take(8192));
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let target = line
        .strip_prefix("GET ")?
        .split_whitespace()
        .next()?
        .to_owned();
    let mut host = false;
    loop {
        line.clear();
        if reader.read_line(&mut line).ok()? == 0 {
            return None;
        }
        if line == "\r\n" {
            break;
        }
        if line
            .trim()
            .eq_ignore_ascii_case(&format!("Host: {ADDRESS}"))
        {
            host = true;
        }
    }
    let result = if host { callback(&target, state) } else { None };
    let (status, body) = if result.is_some() {
        (
            "200 OK",
            "Response received. Return to Ember to check the result.",
        )
    } else {
        ("400 Bad Request", "Invalid request.")
    };
    let _ = write!(
        socket,
        "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Type: text/plain; charset=utf-8\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'none'\r\n\r\n{body}"
    );
    result
}
fn browser_wait(webhook: bool) -> (Duration, &'static str) {
    if webhook {
        (
            Duration::from_secs(300),
            "Webhook setup timed out. You are still signed in. Check server permissions and reconnect.",
        )
    } else {
        (Duration::from_secs(180), "Sign-in timed out. Try again.")
    }
}
fn grant(id: &str, server: Option<&str>, cancel: Cancel) -> Result<Grant> {
    if !valid_id(id) {
        return Err("Enter the numeric Application ID from the Developer Portal.".into());
    }
    let listener = TcpListener::bind(ADDRESS)
        .map_err(|_| "Port 53682 is in use. Close other sign-in windows and try again.")?;
    listener
        .set_nonblocking(true)
        .map_err(|_| "Could not start the local callback listener.")?;
    let state = B64.encode(rand::random::<[u8; 32]>());
    let verifier = B64.encode(rand::random::<[u8; 32]>());
    webbrowser::open(authorize_url(id, &state, &verifier, server).as_str())
        .map_err(|_| "Could not open your default browser.")?;
    let (timeout, timeout_message) = browser_wait(server.is_some());
    let start = Instant::now();
    let code = loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Authorization canceled.".into());
        }
        if start.elapsed() >= timeout {
            return Err(timeout_message.into());
        }
        match listener.accept() {
            Ok((socket, _)) => {
                if let Some(result) = receive(socket, &state) {
                    break result?;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(80))
            }
            Err(_) => return Err("Could not receive the browser response.".into()),
        }
    };
    drop(listener);
    decode(
        agent()?
            .post("https://discord.com/api/oauth2/token")
            .send_form(&[
                ("grant_type", "authorization_code"),
                ("client_id", id),
                ("code", &code),
                ("redirect_uri", REDIRECT),
                ("code_verifier", &verifier),
            ])
            .map_err(http_error)?,
    )
}
fn browser_bearer(auth: &Grant) -> Result<&str> {
    let token = auth.bearer()?;
    // If scope is omitted, OAuth 2.0 defines it as identical to the request.
    if let Some(scope) = auth.scope.as_deref() {
        check_scopes(scope.split_ascii_whitespace())?;
    }
    Ok(token)
}
pub fn sign_in(id: &str, cancel: Cancel) -> Result<Account> {
    let auth = grant(id, None, cancel)?;
    let token = browser_bearer(&auth)?;
    load_account(&agent()?, token, id.to_owned())
}
pub fn connect(id: &str, user: &str, server: &str, cancel: Cancel) -> Result<Hook> {
    let auth = grant(id, Some(server), cancel)?;
    let profile: User = get(&agent()?, "users/@me", auth.bearer()?)?;
    let hook = auth.webhook.ok_or("Discord did not return a webhook.")?;
    if profile.id != user
        || hook.guild_id != server
        || !valid_id(&hook.id)
        || !valid_id(&hook.channel_id)
    {
        return Err(
            "The account or server does not match. Review the webhook in Discord settings.".into(),
        );
    }
    Ok(hook)
}
pub fn publish(hook: &Hook, text: &str) -> Result<()> {
    let mut url = Url::parse(&format!("{API}/webhooks/{}", hook.id)).unwrap();
    url.path_segments_mut().unwrap().push(&hook.token);
    url.set_query(Some("wait=true"));
    let resp = agent()?
        .post(url.as_str())
        .send_json(serde_json::json!({
            "content":text, "allowed_mentions":{"parse":[]}
        }))
        .map_err(http_error)?;
    if resp.status() != 200 {
        return Err("Discord did not confirm delivery.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires network access to Discord"]
    fn live_discord_api() {
        let res = agent()
            .unwrap()
            .get(&format!("{API}/gateway"))
            .call()
            .map_err(http_error)
            .unwrap();
        assert_eq!(res.status(), 200);
        let gateway: serde_json::Value = decode(res).unwrap();
        assert!(
            gateway["url"]
                .as_str()
                .is_some_and(|s| s.starts_with("wss://"))
        );
    }
    #[test]
    fn pkce_rfc7636() {
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }
    #[test]
    fn state_and_issuer() {
        for target in [
            "/callback?code=x",
            "/callback?state=x&code=1",
            "/other?state=y&code=1",
            "/callback?state=y&state=z&code=1",
            "/callback?state=y&code=1&iss=https://fake.test",
        ] {
            assert!(callback(target, "y").is_none());
        }
        assert_eq!(
            callback(
                "/callback?state=y&code=123&iss=https%3A%2F%2Fdiscord.com",
                "y"
            )
            .unwrap()
            .unwrap(),
            "123"
        );
        assert!(
            callback("/callback?error=access_denied&state=y", "y")
                .unwrap()
                .is_err()
        );
    }
    #[test]
    fn separate_permissions() {
        for (guild, scope) in [
            (None, "identify guilds"),
            (Some("123"), "identify webhook.incoming"),
        ] {
            let url = authorize_url("123", "abc", "xyz", guild);
            assert_eq!(url.domain(), Some("discord.com"));
            assert!(url.query_pairs().any(|(k, v)| k == "scope" && v == scope));
            assert!(!url.query_pairs().any(|(k, _)| k == "disable_guild_select"));
            assert_eq!(
                url.query_pairs()
                    .find(|(k, _)| k == "guild_id")
                    .map(|(_, v)| v.into_owned())
                    .as_deref(),
                guild
            );
            assert!(!url.as_str().contains("xyz"));
        }
    }
    #[test]
    fn webhook_timeout_is_separate_from_login() {
        let (login, _) = browser_wait(false);
        let (webhook, message) = browser_wait(true);
        assert!(webhook > login);
        assert!(message.contains("still signed in"));
    }
    #[test]
    fn loopback_returns_code_only_to_the_app() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let mut browser = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (socket, _) = listener.accept().unwrap();
        write!(
            browser,
            "GET /callback?code=example-code&state=s123 HTTP/1.1\r\nHost: {ADDRESS}\r\n\r\n"
        )
        .unwrap();
        assert_eq!(receive(socket, "s123").unwrap().unwrap(), "example-code");
        let mut reply = String::new();
        browser.read_to_string(&mut reply).unwrap();
        assert!(reply.starts_with("HTTP/1.1 200"));
        assert!(!reply.contains("example-code"));
    }
    #[test]
    fn browser_accepts_opaque_discord_grant() {
        let value = format!("oauth2.{}.test", "x".repeat(2200));
        let grant: Grant = serde_json::from_value(serde_json::json!({
            "token_type":"Bearer","access_token":value,"scope":"guilds identify",
            "expires_in":604800
        }))
        .unwrap();
        assert_eq!(browser_bearer(&grant).unwrap(), value);
        assert_eq!(manual_bearer(&format!("Bearer {value}")).unwrap(), value);
    }
    #[test]
    fn check_grant_without_disclosing_token() {
        let mut grant: Grant =
            serde_json::from_str(r#"{"token_type":"bearer","access_token":"test.value"}"#).unwrap();
        assert_eq!(browser_bearer(&grant).unwrap(), "test.value");
        grant.scope = Some("identify guilds.join".into());
        assert!(browser_bearer(&grant).is_err());
        grant.scope = None;
        grant.token_type = "Bot".into();
        assert!(browser_bearer(&grant).is_err());
        grant.token_type = "Bearer".into();
        for bad in [
            "",
            "a b",
            "a\r\nX-Injected: secret",
            "a\tsecret",
            "a\0secret",
        ] {
            grant.access_token = bad.into();
            assert!(!browser_bearer(&grant).unwrap_err().contains("secret"));
            assert!(manual_bearer(bad).is_err());
        }
        assert!(manual_bearer("Bot test.value").is_err());
    }
}
