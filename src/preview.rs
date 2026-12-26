//! Isolated UI fixtures for screenshots and the Windows memory regression test.
//! Only compiled with the preview feature.
use super::*;
use std::time::Duration;

pub fn window_size(default: [f32; 2]) -> [f32; 2] {
    match std::env::var("EMBER_PREVIEW") {
        Ok(v) if v.contains("small") => [860., 610.],
        Ok(v) if v.contains("1080p") => [1920., 1080.],
        _ => default,
    }
}

fn fixture() -> Account {
    Account {
        user: discord::User {
            id: "100000000000000001".into(),
            username: "alex".into(),
            global_name: Some("Alex".into()),
            avatar: None,
        },
        guilds: (0..200)
            .map(|i| discord::Guild {
                id: (200_000_000_000_000_000_u64 + i).to_string(),
                name: if i == 0 {
                    "Indie Game Club".into()
                } else {
                    format!("Community {i:03}")
                },
                icon: None,
                approximate_member_count: Some(1345),
                approximate_presence_count: Some(142),
                owner: false,
            })
            .collect(),
        avatar: None,
        client_id: "300000000000000001".into(),
    }
}

impl Ember {
    fn demo_account(&mut self, ctx: &Context, stress: bool) {
        let mut a = fixture();
        if !stress {
            let names = [
                "Indie Game Club",
                "Photo Walks",
                "Rust Workshop",
                "Night Owls",
                "Studio",
            ];
            a.guilds.truncate(names.len());
            for (g, name) in a.guilds.iter_mut().zip(names) {
                g.name = name.into();
            }
        }
        for (i, title) in ["general", "game-jam", "playtesting"].iter().enumerate() {
            self.data.save_shortcut(
                &a.user.id,
                &a.guilds[0].id,
                &(400_000_000_000_000_000_u64 + i as u64).to_string(),
                title,
            );
        }
        self.logged_in(ctx, a);
        if stress {
            for g in &self.account.as_ref().unwrap().guilds {
                let image = ColorImage::from_rgba_premultiplied([64, 64], MARK);
                self.pictures.insert(ctx, g.id.clone(), image);
            }
        }
    }

    fn demo_notes(&mut self, count: usize, long: bool) {
        self.data.channels[0].notes = (0..count)
            .map(|n| {
                let mut body = format!(
                    "Project log {n} · {} {}",
                    if n % 17 == 0 { "match" } else { "entry" },
                    "A long note with some text and a line break.\n".repeat(10)
                );
                if long {
                    let remaining = 2_000 - body.chars().count();
                    body.extend(std::iter::repeat_n('x', remaining));
                }
                Note {
                    body,
                    time: "15.03.2026  10:30".into(),
                    pinned: n % 73 == 0,
                }
            })
            .collect();
    }

    fn exercise(&mut self, ctx: &Context, mode: &str) {
        let frame = self.preview_frame;
        if frame.is_multiple_of(10) {
            let cycle = frame / 80 + 1;
            let cycles = std::env::var("EMBER_MEMORY_CYCLES")
                .ok()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(1)
                .clamp(1, 20);
            if cycle > cycles {
                ctx.send_viewport_cmd(ViewportCommand::Close);
                return;
            }
            let step = match (frame / 10) % 8 {
                0 => "Sign-in",
                1 => {
                    self.demo_account(ctx, true);
                    "Servers"
                }
                2 => {
                    self.switch(Page::Server(0));
                    "Channel"
                }
                3 => {
                    if self.data.channels[0].notes.is_empty() {
                        self.demo_notes(10_000, mode.contains("-long"));
                    }
                    self.switch(Page::Local(0));
                    "Notes"
                }
                4 => {
                    self.search = "match".into();
                    "Search"
                }
                5 => {
                    self.search.clear();
                    self.pinned = true;
                    "Pinned"
                }
                6 => {
                    self.open_switcher();
                    "Switcher"
                }
                _ => {
                    self.quick = None;
                    self.logout();
                    "Sign-out"
                }
            };
            let size = ctx.screen_rect().size() * ctx.pixels_per_point();
            ctx.send_viewport_cmd(ViewportCommand::Title(format!(
                "Ember test - {cycle} {step} ({:.0}x{:.0})",
                size.x, size.y
            )));
        }
        ctx.request_repaint_after(Duration::from_millis(32));
    }

    pub fn preview(&mut self, ctx: &Context, mode: &str) {
        if mode.starts_with("memory-") {
            self.exercise(ctx, mode);
        } else {
            if self.preview_frame == 0 {
                if mode.contains("local") || mode.contains("quick") {
                    self.switch(Page::Local(0));
                }
                if mode.contains("quick") {
                    self.open_switcher();
                }
                if mode.contains("server") {
                    self.demo_account(ctx, mode.contains("icons"));
                    self.switch(Page::Server(0));
                    if mode.contains("filled") {
                        self.channel_link =
                            "https://discord.com/channels/200000000000000000/400000000000000005"
                                .into();
                        self.channel_name = "artwork".into();
                    }
                }
                if mode.contains("notes") {
                    self.demo_notes(203, false);
                    self.switch(Page::Local(0));
                }
                self.help = mode.contains("help");
                self.token_mode = mode.contains("token");
            }
            if self.preview_frame > 4
                && let Some(img) = ctx.input(|i| {
                    i.events.iter().find_map(|e| {
                        if let Event::Screenshot { image, .. } = e {
                            Some(image.clone())
                        } else {
                            None
                        }
                    })
                })
            {
                let bytes: Vec<_> = img.pixels.iter().flat_map(|p| p.to_array()).collect();
                image::save_buffer(
                    mode,
                    &bytes,
                    img.width() as u32,
                    img.height() as u32,
                    image::ColorType::Rgba8,
                )
                .unwrap();
                ctx.send_viewport_cmd(ViewportCommand::Close);
            } else {
                if self.preview_frame >= 4 {
                    ctx.send_viewport_cmd(ViewportCommand::Screenshot);
                }
                ctx.request_repaint_after(Duration::from_millis(45));
            }
        }
        self.preview_frame += 1;
    }
}
