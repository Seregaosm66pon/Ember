use serde::{Deserialize, Serialize};
use std::{
    fs::File,
    io::{BufReader, BufWriter, Write},
    path::PathBuf,
};

#[derive(Default, Serialize, Deserialize)]
pub struct Channel {
    pub name: String,
    pub notes: Vec<Note>,
}
#[derive(Serialize, Deserialize)]
pub struct Note {
    pub body: String,
    pub time: String,
    pub pinned: bool,
}
impl Note {
    pub fn new(body: String) -> Self {
        Self {
            body,
            time: chrono::Local::now().format("%d.%m.%Y  %H:%M").to_string(),
            pinned: false,
        }
    }
}
#[derive(Serialize, Deserialize)]
pub struct Shortcut {
    pub user: String,
    pub guild: String,
    pub channel: String,
    pub name: String,
}

#[derive(Serialize, Deserialize)]
pub struct Data {
    pub client_id: String,
    pub channels: Vec<Channel>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shortcuts: Vec<Shortcut>,
}
impl Default for Data {
    fn default() -> Self {
        Self {
            client_id: std::env::var("DISCORD_CLIENT_ID").unwrap_or_default(),
            shortcuts: Vec::new(),
            channels: ["general", "ideas", "links"]
                .iter()
                .map(|name| Channel {
                    name: name.to_string(),
                    ..Default::default()
                })
                .collect(),
        }
    }
}
fn file() -> std::io::Result<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(std::io::ErrorKind::NotFound)?)
        .join("Ember");
    std::fs::create_dir_all(&dir)?;
    Ok(dir.join("workspace.json"))
}
impl Data {
    pub fn save_shortcut(&mut self, user: &str, guild: &str, channel: &str, name: &str) {
        let name = name.trim().trim_start_matches('#').trim();
        let name = if name.is_empty() { channel } else { name };
        let name = name.chars().take(40).collect::<String>();
        if let Some(item) = self
            .shortcuts
            .iter_mut()
            .find(|s| s.user == user && s.guild == guild && s.channel == channel)
        {
            item.name = name;
        } else {
            self.shortcuts.push(Shortcut {
                user: user.into(),
                guild: guild.into(),
                channel: channel.into(),
                name,
            });
        }
    }

    pub fn load() -> std::io::Result<Self> {
        match File::open(file()?) {
            Ok(input) => Ok(serde_json::from_reader(BufReader::new(input))?),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e),
        }
    }
    pub fn save(&self) -> std::io::Result<()> {
        let path = file()?;
        let tmp = path.with_extension("tmp");
        {
            let mut writer = BufWriter::new(File::create(&tmp)?);
            serde_json::to_writer(&mut writer, self)?;
            writer.flush()?;
        }
        std::fs::rename(tmp, path)
    }
    pub fn add_channel(&mut self, raw: &str) -> Option<usize> {
        let name = raw
            .trim()
            .trim_start_matches('#')
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("-")
            .to_lowercase();
        if name.is_empty()
            || name.chars().count() > 32
            || self.channels.iter().any(|c| c.name == name)
        {
            return None;
        }
        self.channels.push(Channel {
            name,
            ..Default::default()
        });
        Some(self.channels.len() - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn channels_and_history() {
        let mut data = Data::default();
        assert_eq!(data.add_channel(" #General "), None);
        assert_eq!(data.add_channel("### "), None);
        let i = data.add_channel("New channel").unwrap();
        data.channels[i]
            .notes
            .push(Note::new("One two three".into()));
        let copy: Data = serde_json::from_slice(&serde_json::to_vec(&data).unwrap()).unwrap();
        assert_eq!(copy.channels[i].name, "new-channel");
        assert_eq!(copy.channels[i].notes[0].body, "One two three");
    }

    #[test]
    fn upgrades_legacy_workspaces_and_updates_shortcuts_in_place() {
        let legacy = br#"{"client_id":"","channels":[{"name":"links","notes":[]}]}"#;
        let mut data: Data = serde_json::from_slice(legacy).unwrap();
        assert!(data.shortcuts.is_empty());
        data.save_shortcut("user-a", "guild", "channel", "one");
        data.save_shortcut("user-a", "guild", "channel", "  #renamed ");
        data.save_shortcut("user-b", "guild", "channel", "two");
        let copy: Data =
            serde_json::from_reader(serde_json::to_vec(&data).unwrap().as_slice()).unwrap();
        assert_eq!(copy.channels[0].name, "links");
        assert_eq!(copy.shortcuts.len(), 2);
        assert_eq!(copy.shortcuts[0].name, "renamed");
        assert_eq!(copy.shortcuts[1].name, "two");
    }
}
