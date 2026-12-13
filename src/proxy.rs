//! Use the current connection's manual Windows proxy. Only remote HTTPS
//! requests go through this path; the OAuth callback stays on loopback.
use windows_sys::Win32::{
    Foundation::GlobalFree,
    Networking::WinHttp::{
        WINHTTP_CURRENT_USER_IE_PROXY_CONFIG, WinHttpGetIEProxyConfigForCurrentUser,
    },
};

fn settings() -> Option<(String, String)> {
    let mut config = WINHTTP_CURRENT_USER_IE_PROXY_CONFIG::default();
    // SAFETY: config is writable. On success WinHTTP returns owned, nullable,
    // NUL-terminated UTF-16 strings. Copy before releasing each allocation.
    unsafe {
        if WinHttpGetIEProxyConfigForCurrentUser(&mut config) == 0 {
            return None;
        }
        let take = |ptr: *mut u16| {
            if ptr.is_null() {
                return String::new();
            }
            let mut n = 0;
            while *ptr.add(n) != 0 {
                n += 1;
            }
            let value = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, n));
            GlobalFree(ptr.cast());
            value
        };
        if !config.lpszAutoConfigUrl.is_null() {
            GlobalFree(config.lpszAutoConfigUrl.cast());
        }
        Some((take(config.lpszProxy), take(config.lpszProxyBypass)))
    }
}

fn endpoint<'a>(servers: &'a str, exceptions: &str, host: &str) -> Option<&'a str> {
    for item in exceptions.split([';', ' ']) {
        let item = item.trim().to_ascii_lowercase();
        let name = item.strip_suffix(":443").unwrap_or(&item);
        if name == "*" || name == host || name.strip_prefix('*').is_some_and(|s| host.ends_with(s))
        {
            return None;
        }
    }
    let mut fallback = None;
    for entry in servers.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        match entry.split_once('=') {
            Some((proto, url)) if proto.trim().eq_ignore_ascii_case("https") => {
                return Some(url.trim());
            }
            Some(_) => (),
            None if fallback.is_none() => fallback = Some(entry),
            None => (),
        }
    }
    fallback
}

pub fn for_host(host: &str) -> Result<Option<ureq::Proxy>, String> {
    let Some((servers, exceptions)) = settings() else {
        return Ok(None);
    };
    let Some(server) = endpoint(&servers, &exceptions, host) else {
        return Ok(None);
    };
    let address = server
        .strip_prefix("http://")
        .unwrap_or(server)
        .trim_end_matches('/');
    let invalid = "Could not read the Windows HTTP proxy address.";
    if address.is_empty()
        || address.contains(['/', '@'])
        || address.chars().any(char::is_whitespace)
    {
        return Err(invalid.into());
    }
    if let Some((name, port)) = address.split_once(':')
        && (name.is_empty() || !matches!(port.parse::<u16>(), Ok(1..)))
    {
        return Err(invalid.into());
    }
    ureq::Proxy::new(address)
        .map(Some)
        .map_err(|_| invalid.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_proxy_formats() {
        assert_eq!(
            endpoint("127.0.0.1:8080", "<local>", "discord.com"),
            Some("127.0.0.1:8080")
        );
        assert_eq!(
            endpoint("http=a:80;https=b:81", "", "discord.com"),
            Some("b:81")
        );
        assert_eq!(endpoint("http=a:80", "", "discord.com"), None);
        assert_eq!(endpoint("", "", "discord.com"), None);
        assert_eq!(
            endpoint("a:80", "<local>;DISCORD.COM:443", "discord.com"),
            None
        );
        assert_eq!(
            endpoint("a:80", "*.discordapp.com", "cdn.discordapp.com"),
            None
        );
    }
}
