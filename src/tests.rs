use super::*;
struct Screen {
    app: Ember,
    ctx: Context,
}
impl Screen {
    fn key(&mut self, key: Key, modifiers: Modifiers) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
    }
    fn new() -> Self {
        let ctx = Context::default();
        let mut screen = Self {
            app: Ember::new(&ctx),
            ctx,
        };
        screen.frame(vec![]);
        screen.frame(vec![]);
        screen
    }
    fn frame(&mut self, events: Vec<Event>) {
        let modifiers = events
            .iter()
            .find_map(|e| match e {
                Event::Key { modifiers, .. } => Some(*modifiers),
                _ => None,
            })
            .unwrap_or_default();
        let _ = self.ctx.run(
            RawInput {
                screen_rect: Some(rect(0., 0., 1130., 735.)),
                modifiers,
                events,
                ..Default::default()
            },
            |ctx| self.app.draw(ctx),
        );
    }
    fn click(&mut self, x: f32, y: f32) {
        let pos = pos2(x, y);
        for pressed in [true, false] {
            self.frame(vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]);
        }
        self.frame(vec![]);
    }
}
#[test]
fn keyboard_navigation_and_search() {
    let mut screen = Screen::new();
    screen.click(805., 676.);
    screen.key(Key::K, Modifiers::CTRL);
    assert!(screen.app.quick.is_some());
    screen.key(Key::ArrowDown, Modifiers::NONE);
    screen.key(Key::Enter, Modifiers::NONE);
    assert!(screen.app.quick.is_none());
    assert!(screen.app.page == Page::Local(1));
    screen.key(Key::F, Modifiers::CTRL);
    screen.frame(vec![Event::Text("example".into())]);
    assert_eq!(screen.app.search, "example");
    screen.key(Key::K, Modifiers::CTRL);
    screen.frame(vec![Event::Text("link".into())]);
    screen.key(Key::Enter, Modifiers::NONE);
    assert!(screen.app.page == Page::Local(2));
    screen.click(102., 706.);
    assert!(screen.app.page == Page::Home);
}
#[test]
fn login_tabs_clear_secrets_and_local_enter_saves() {
    let mut screen = Screen::new();
    screen.click(820., 465.);
    assert!(screen.app.token_mode);
    screen.click(705., 350.);
    let placeholder = format!("example.{}.test", "x".repeat(2200));
    screen.frame(vec![Event::Paste(placeholder.clone())]);
    assert_eq!(screen.app.token, placeholder);
    screen.click(805., 676.);
    assert!(screen.app.token.is_empty());
    assert!(screen.app.page == Page::Local(0));
    screen.click(422., 672.);
    screen.frame(vec![Event::Text("Typing test".into())]);
    screen.frame(vec![Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]);
    assert_eq!(screen.app.data.channels[0].notes[0].body, "Typing test");
    assert!(screen.app.drafts[&Page::Local(0)].is_empty());
}
const GUILD: &str = "200000000000000001";
const CHANNEL: &str = "300000000000000001";

fn server_screen() -> Screen {
    let mut screen = Screen::new();
    let a = Account {
        user: discord::User {
            id: "100000000000000001".into(),
            username: "user".into(),
            global_name: None,
            avatar: None,
        },
        guilds: vec![discord::Guild {
            id: GUILD.into(),
            name: "Example".into(),
            icon: None,
            approximate_member_count: Some(50),
            approximate_presence_count: Some(10),
            owner: false,
        }],
        avatar: None,
        client_id: "123456789012345678".into(),
    };
    screen.app.logged_in(&screen.ctx, a);
    screen.frame(vec![]);
    screen.click(31., 92.);
    assert!(screen.app.page == Page::Server(0));
    screen
}

#[test]
fn offline_account_navigation() {
    let mut screen = server_screen();
    assert!(screen.app.poster.is_none());
    screen.click(264., 701.);
    assert!(screen.app.account.is_none());
    assert!(screen.app.page == Page::Home);
    assert!(screen.app.poster.is_some());
}

#[test]
fn open_without_signing_in_or_contacting_discord() {
    let mut screen = Screen::new();
    screen.click(818., 642.);
    assert_eq!(
        screen.app.opened.as_deref(),
        Some("https://discord.com/channels/@me")
    );
    let link = format!("https://discord.com/channels/{GUILD}/{CHANNEL}");
    for (modifiers, expected) in [
        (Modifiers::NONE, link.clone()),
        (
            Modifiers::SHIFT,
            format!("discord://-/channels/{GUILD}/{CHANNEL}"),
        ),
    ] {
        screen.key(Key::K, Modifiers::CTRL);
        screen.frame(vec![Event::Paste(link.clone())]);
        screen.key(Key::Enter, modifiers);
        assert_eq!(screen.app.opened, Some(expected));
        assert!(screen.app.quick.is_none());
        assert!(screen.app.task.is_none());
        assert!(screen.app.error.is_empty());
    }
}

#[test]
fn normal_chat_never_uses_an_existing_hook() {
    let mut screen = server_screen();
    let hook = serde_json::from_value(serde_json::json!({
        "id": "400000000000000001", "guild_id": GUILD, "channel_id": CHANNEL,
        "token": "test-only"
    }))
    .unwrap();
    screen.app.hooks.insert(0, Arc::new(hook));
    screen.click(31., 92.);
    assert!(screen.app.page == Page::Server(0));
    screen.click(422., 319.);
    assert_eq!(
        screen.app.opened,
        Some(format!("https://discord.com/channels/{GUILD}"))
    );
    screen.click(433., 265.);
    screen.frame(vec![Event::Paste(CHANNEL.into())]);
    screen.key(Key::Enter, Modifiers::NONE);
    assert_eq!(
        screen.app.opened,
        Some(format!("https://discord.com/channels/{GUILD}/{CHANNEL}"))
    );
    screen.click(602., 319.);
    assert_eq!(
        screen.app.opened,
        Some(format!("discord://-/channels/{GUILD}/{CHANNEL}"))
    );
    assert!(screen.app.task.is_none());
    assert!(screen.app.posted.is_empty());
    assert!(screen.app.confirm.is_none());
    screen.click(421., 707.);
    assert!(screen.app.page == Page::Webhook(0));
    screen.click(1045., 71.);
    assert!(screen.app.page == Page::Server(0));
}

#[test]
fn shortcuts_are_explicit_and_account_specific() {
    let mut screen = server_screen();
    let link = format!("https://discord.com/channels/{GUILD}/{CHANNEL}");
    screen.click(438., 265.);
    screen.frame(vec![Event::Paste(format!(
        "{link}/500000000000000001?discard=1"
    ))]);
    assert!(screen.app.data.shortcuts.is_empty());
    screen.click(453., 372.);
    screen.frame(vec![Event::Text("artwork".into())]);
    screen.click(958., 372.);
    assert_eq!(screen.app.data.shortcuts.len(), 1);
    let item = &screen.app.data.shortcuts[0];
    assert_eq!(item.name, "artwork");
    assert_eq!(item.channel, CHANNEL);
    assert!(screen.app.opened.is_none());
    screen.key(Key::K, Modifiers::CTRL);
    screen.frame(vec![Event::Text("artwork".into())]);
    screen.key(Key::Enter, Modifiers::NONE);
    assert_eq!(screen.app.opened.take(), Some(link));
    screen.app.account.as_mut().unwrap().user.id = "900000000000000001".into();
    screen.key(Key::K, Modifiers::CTRL);
    screen.frame(vec![Event::Text("artwork".into())]);
    screen.key(Key::Enter, Modifiers::NONE);
    assert!(screen.app.opened.is_none());
}

#[test]
fn oversize_network_png_is_rejected_before_upload() {
    let poster = include_bytes!(concat!(env!("OUT_DIR"), "/flight.png"));
    assert!(pictures::decode_png(poster, 64).is_none());
    assert!(pictures::decode_png(&[0; 32], 64).is_none());
}

#[test]
fn history_navigation_and_search_reset_to_latest() {
    let mut screen = Screen::new();
    screen.app.data.channels[0].notes = (0..100).map(|n| Note::new(format!("Entry {n}"))).collect();
    screen.click(805., 676.);
    screen.click(296., 75.);
    assert_eq!(screen.app.history.range(), 36..68);
    screen.click(1064., 75.);
    assert_eq!(screen.app.history.range(), 68..100);
    screen.click(296., 75.);
    screen.key(Key::F, Modifiers::CTRL);
    screen.frame(vec![Event::Text("Entry 0".into())]);
    assert_eq!(screen.app.history.page, 0);
    assert!(screen.app.history.indices().eq([0]));
}
