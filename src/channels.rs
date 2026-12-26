//! Personal chat stays in the user's official Discord session. Only pass
//! reconstructed Discord paths to Windows, never a pasted URL or credentials.
use crate::discord::valid_id;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    guild: String,
    channel: Option<String>,
    message: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Client {
    Browser,
    Desktop,
}

const BAD_LINK: &str = "Paste a Discord channel or message link, or enter a channel ID.";

impl Destination {
    pub fn inbox() -> Self {
        Self {
            guild: "@me".into(),
            channel: None,
            message: None,
        }
    }

    pub fn parse(raw: &str, server: Option<&str>) -> Result<Self, &'static str> {
        let raw = raw.trim();
        let (guild, channel, message) = if let Some(guild) = server
            && (raw.is_empty() || valid_id(raw))
        {
            (guild, (!raw.is_empty()).then_some(raw), None)
        } else {
            let path = raw.split(['?', '#']).next().ok_or(BAD_LINK)?;
            let path = [
                "https://discord.com/channels/",
                "https://canary.discord.com/channels/",
                "https://ptb.discord.com/channels/",
            ]
            .iter()
            .find_map(|prefix| path.strip_prefix(prefix))
            .ok_or(BAD_LINK)?;
            let mut ids = path.trim_end_matches('/').split('/');
            let parts = (ids.next().ok_or(BAD_LINK)?, ids.next(), ids.next());
            if ids.next().is_some() {
                return Err(BAD_LINK);
            }
            parts
        };
        if !(valid_id(guild) || guild == "@me" && server.is_none())
            || channel.is_some_and(|s| !valid_id(s))
            || message.is_some_and(|s| !valid_id(s))
        {
            return Err(BAD_LINK);
        }
        if server.is_some_and(|id| id != guild) {
            return Err("This link belongs to another server. Open it with Ctrl+K.");
        }
        Ok(Self {
            guild: guild.into(),
            channel: channel.map(String::from),
            message: message.map(String::from),
        })
    }

    pub fn channel(&self) -> Option<&str> {
        self.channel.as_deref()
    }

    pub fn url(&self, client: Client) -> String {
        let host = match client {
            Client::Desktop => "discord://-",
            Client::Browser => "https://discord.com",
        };
        let mut url = format!("{host}/channels/{}", self.guild);
        for id in [&self.channel, &self.message].into_iter().flatten() {
            url.push('/');
            url.push_str(id);
        }
        url
    }

    #[cfg(not(test))]
    pub fn open(&self, client: Client) -> Result<(), &'static str> {
        let url = self.url(client);
        match client {
            Client::Browser => webbrowser::open(&url)
                .map_err(|_| "Could not open your browser. Try the Discord desktop app."),
            Client::Desktop => open_desktop(&url),
        }
    }
}

#[cfg(not(test))]
fn open_desktop(url: &str) -> Result<(), &'static str> {
    use windows_sys::Win32::UI::{
        Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW},
        WindowsAndMessaging::SW_SHOWNORMAL,
    };
    let wide: Vec<u16> = url.encode_utf16().chain([0]).collect();
    let mut launch = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI | SEE_MASK_NOASYNC,
        lpFile: wide.as_ptr(),
        nShow: SW_SHOWNORMAL,
        ..Default::default()
    };
    // SAFETY: the UTF-16 buffer is NUL terminated and remains live through
    // the synchronous call. Windows resolves the registered discord: handler.
    if unsafe { ShellExecuteExW(&mut launch) } == 0 {
        return Err("Could not open the Discord app. Choose Open in browser instead.");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const G: &str = "100000000000000001";
    const C: &str = "200000000000000002";
    const M: &str = "300000000000000003";

    #[test]
    fn canonical_destinations_only() {
        let link = format!("https://ptb.discord.com/channels/{G}/{C}/{M}?ref=test#anchor");
        let target = Destination::parse(&link, Some(G)).unwrap();
        assert_eq!(target.channel(), Some(C));
        assert_eq!(
            target.url(Client::Browser),
            format!("https://discord.com/channels/{G}/{C}/{M}")
        );
        assert_eq!(
            target.url(Client::Desktop),
            format!("discord://-/channels/{G}/{C}/{M}")
        );
        assert_eq!(Destination::parse(C, Some(G)).unwrap().channel(), Some(C));
        assert_eq!(Destination::parse("", Some(G)).unwrap().channel(), None);
        assert!(Destination::parse(&link, Some(M)).is_err());
        assert!(Destination::parse(&link, None).is_ok());
        assert!(Destination::parse(&format!("https://discord.com/channels/@me/{C}"), None).is_ok());
    }

    #[test]
    fn reject_untrusted_routes_and_invalid_saved_ids() {
        for bad in [
            format!("https://discord.com.example.com/channels/{G}/{C}"),
            format!("https://discord.com@other.test/channels/{G}/{C}"),
            format!("http://discord.com/channels/{G}/{C}"),
            format!("https://discord.com/channels/{G}/{C}/{M}/x"),
            format!("https://discord.com/channels/{G}/../{C}"),
            format!("https://discord.com/channels/{G}/{C}%2F{M}"),
            format!("https://discord.com/channels/{G}//{M}"),
            format!("{C} & test"),
            "18446744073709551616".into(),
            "discord://-/channels/@me".into(),
        ] {
            assert!(Destination::parse(&bad, Some(G)).is_err(), "{bad}");
        }
        assert!(Destination::parse(C, Some("bad")).is_err());
        assert!(Destination::parse(C, None).is_err());
    }
}
