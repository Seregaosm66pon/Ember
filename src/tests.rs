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
        let _ = self.ctx.run(
            RawInput {
                screen_rect: Some(rect(0., 0., 1130., 735.)),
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
#[test]
fn offline_account_navigation() {
    let mut screen = Screen::new();
    let a = Account {
        user: discord::User {
            id: "123".into(),
            username: "user".into(),
            global_name: None,
            avatar: None,
        },
        guilds: vec![discord::Guild {
            id: "456".into(),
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
    screen.click(264., 701.);
    assert!(screen.app.account.is_none());
    assert!(screen.app.page == Page::Home);
}
