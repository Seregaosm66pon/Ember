use super::*;
const PORTAL: &str = "https://discord.com/developers/applications";

#[derive(Clone)]
enum Jump {
    Page(Page),
    Chat(Destination),
}

impl Ember {
    pub fn sidebar(&mut self, ui: &mut Ui, w: f32, h: f32) {
        let signed = self.account.is_some();
        let rail = if signed { 62. } else { 0. };
        let mut next = None;
        if let Some(a) = &self.account {
            fill(ui, rect(0., 0., rail, h), 0., DEEP);
            let home = rect(11., 11., 40., 40.);
            if hit(ui, home, "servers")
                .on_hover_text("My servers")
                .clicked()
            {
                next = Some(Page::Home);
            }
            picture(ui, home, &self.logo, 10.);
            if self.page == Page::Home {
                fill(ui, rect(-3., 17., 6., 28.), 3., FG);
            }
            fill(ui, rect(15., 61., 32., 1.), 0., LINE);
            let mut list = child(ui, rect(0., 72., rail, h - 80.), "rail");
            ScrollArea::vertical().show(&mut list, |ui| {
                for (i, g) in a.guilds.iter().enumerate() {
                    let (r, _) = ui.allocate_exact_size(vec2(rail, 40.), Sense::hover());
                    if !ui.is_rect_visible(r) {
                        continue;
                    }
                    let res = hit(ui, r, i).on_hover_text(&g.name);
                    if res.clicked() {
                        next = Some(Page::Server(i));
                    }
                    if self.page == Page::Server(i)
                        || self.page == Page::Webhook(i)
                        || res.hovered()
                    {
                        fill(ui, rect(-3., r.top() + 7., 6., 26.), 3., FG);
                    }
                    avatar(
                        ui,
                        r.shrink2(vec2(11., 0.)),
                        &g.name,
                        self.pictures.get(&g.id),
                        i,
                    );
                }
            });
        }
        let x = rail + 10.;
        let width = w - x - 10.;
        fill(ui, rect(rail, 0., w - rail, h), 0., SIDE);
        fill(ui, rect(w - 1., 0., 1., h), 0., DEEP);
        fill(ui, rect(rail, 51., w - rail, 1.), 0., LINE);
        let head = rect(x, 6., width, 40.);
        if signed {
            glyph(ui, pos2(x + 18., 26.), "\u{e902}", 16., DIM);
            label(ui, x + 39., 25., "My servers", 16., FG, true);
            if hit(ui, head, "home").clicked() {
                next = Some(Page::Home);
            }
        } else {
            picture(ui, rect(x + 6., 13., 26., 26.), &self.logo, 6.);
            ui.painter().text(
                pos2(x + 42., 25.),
                Align2::LEFT_CENTER,
                "Ember",
                FontId::new(19., FontFamily::Name("heading".into())),
                FG,
            );
        }
        let open = rect(x, 65., width, 33.);
        let res = hit(ui, open, "switcher");
        fill(ui, open, 5., if res.hovered() { LINE } else { CARD });
        glyph(ui, pos2(x + 17., 81.), "\u{e721}", 13., DIM);
        label(ui, x + 32., 81., "Jump to…", 14., DIM, false);
        label(ui, open.right() - 49., 81., "Ctrl+K", 12., MUTED, false);
        if res.clicked() {
            self.open_switcher();
        }
        let add = rect(w - 40., 111., 30., 30.);
        let add_res = hit(ui, add, "add").on_hover_text("Create local channel");
        if add_res.hovered() {
            fill(ui, add, 4., CARD);
        }
        glyph(ui, add.center(), "\u{e710}", 13., DIM);
        if add_res.clicked() {
            self.adding = Some(String::new());
        }
        let collapse = rect(x, 111., width - 32., 30.);
        let res = hit(ui, collapse, "collapse");
        glyph(
            ui,
            pos2(x + 10., 126.),
            if self.collapsed {
                "\u{e76c}"
            } else {
                "\u{e70d}"
            },
            10.,
            DIM,
        );
        label(
            ui,
            x + 24.,
            125.,
            "Local channels",
            13.,
            if res.hovered() { FG } else { DIM },
            true,
        );
        if res.clicked() {
            self.collapsed = !self.collapsed;
        }
        let mut list = child(ui, rect(x, 145., width, h - 213.), "channels");
        ScrollArea::vertical().show(&mut list, |ui| {
            ui.spacing_mut().item_spacing.y = 2.;
            for (i, c) in self.data.channels.iter().enumerate() {
                let on = self.page == Page::Local(i);
                if self.collapsed && !on {
                    continue;
                }
                let (r, _) = ui.allocate_exact_size(vec2(width, 34.), Sense::hover());
                if !ui.is_rect_visible(r) {
                    continue;
                }
                let res = hit(ui, r, i).on_hover_text(&c.name);
                if on || res.hovered() {
                    fill(ui, r, 5., if on { rgb(52, 52, 55) } else { CARD });
                }
                let color = if on { FG } else { DIM };
                label(
                    ui,
                    x + 11.,
                    r.center().y - 1.,
                    "#",
                    20.,
                    if on { HIGHLIGHT } else { MUTED },
                    false,
                );
                let name = rect(x + 34., r.top(), r.width() - 76., 34.);
                ui.painter()
                    .with_clip_rect(name.intersect(ui.clip_rect()))
                    .text(
                        name.left_center(),
                        Align2::LEFT_CENTER,
                        &c.name,
                        font(15., on),
                        color,
                    );
                if self
                    .drafts
                    .get(&Page::Local(i))
                    .is_some_and(|s| !s.is_empty())
                {
                    glyph(
                        ui,
                        r.right_center() - vec2(17., 0.),
                        "\u{e70f}",
                        13.,
                        HIGHLIGHT,
                    );
                } else if !c.notes.is_empty() {
                    ui.painter().text(
                        r.right_center() - vec2(13., 0.),
                        Align2::RIGHT_CENTER,
                        c.notes.len().to_string(),
                        font(12., false),
                        MUTED,
                    );
                }
                if res.clicked() {
                    next = Some(Page::Local(i));
                }
            }
        });
        if let Some(page) = next {
            self.switch(page);
        }
        let card = rect(rail, h - 61., w - rail, 61.);
        fill(ui, card, 0., DEEP);
        let p = rect(x + 5., h - 47., 34., 34.);
        if let Some(a) = &self.account {
            avatar(ui, p, &a.user.username, self.pictures.get("me"), 3);
            label(
                ui,
                x + 49.,
                h - 40.,
                &short(&a.user.username, 14),
                14.,
                FG,
                true,
            );
            label(ui, x + 49., h - 21., "Connected", 12., DIM, false);
            let logout = rect(w - 47., h - 49., 36., 36.);
            glyph(ui, logout.center(), "\u{e8ac}", 16., DIM);
            if hit(ui, logout, "logout")
                .on_hover_text("Sign out")
                .clicked()
                && self.task.is_none()
            {
                self.logout();
            }
        } else {
            let login = hit(ui, card, "signin");
            ui.painter().circle_filled(p.center(), 17., LINE);
            glyph(ui, p.center(), "\u{e77b}", 16., DIM);
            label(ui, x + 49., h - 40., "Guest", 14., FG, true);
            label(
                ui,
                x + 49.,
                h - 21.,
                "Sign in with Discord",
                13.,
                if login.hovered() { FG } else { HIGHLIGHT },
                false,
            );
            glyph(ui, pos2(w - 26., h - 30.), "\u{e76c}", 12., DIM);
            if login.clicked() {
                self.switch(Page::Home);
            }
        }
    }

    pub fn header(&mut self, ui: &mut Ui, r: Rect) {
        let x = r.left();
        let y = 26.;
        let (icon, title) = match self.page {
            Page::Home => ("\u{e902}", "My servers"),
            Page::Local(i) => ("", self.data.channels[i].name.as_str()),
            Page::Server(i) | Page::Webhook(i) => (
                "\u{e902}",
                self.account.as_ref().unwrap().guilds[i].name.as_str(),
            ),
        };
        if icon.is_empty() {
            label(ui, x + 18., y - 1., "#", 22., MUTED, false);
        } else {
            glyph(ui, pos2(x + 25., y), icon, 17., DIM);
        }
        let title_rect = rect(x + 43., 0., r.width() - 333., 50.);
        ui.painter().with_clip_rect(title_rect).text(
            title_rect.left_center(),
            Align2::LEFT_CENTER,
            title,
            font(16., true),
            FG,
        );
        fill(ui, rect(x, 51., r.width(), 1.), 0., LINE);
        if !matches!(self.page, Page::Server(_) | Page::Webhook(_)) {
            let search = rect(r.right() - 226., 11., 177., 30.);
            let field = input(ui, search, "filter", &mut self.search, "Search", false);
            if !self.help
                && self.quick.is_none()
                && ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::F))
            {
                field.request_focus();
            }
            if self.search.is_empty() && !field.has_focus() {
                glyph(ui, pos2(search.right() - 16., 26.), "\u{e721}", 13., MUTED);
            }
            if matches!(self.page, Page::Local(_)) {
                let pin = rect(search.left() - 44., 8., 34., 36.);
                let res = hit(ui, pin, "pin").on_hover_text("Pinned notes");
                if res.hovered() || self.pinned {
                    fill(ui, pin, 4., LINE);
                }
                glyph(
                    ui,
                    pin.center(),
                    "\u{e718}",
                    17.,
                    if self.pinned { HIGHLIGHT } else { DIM },
                );
                if res.clicked() {
                    self.pinned = !self.pinned;
                }
            }
        }
        let help = rect(r.right() - 43., 8., 35., 36.);
        let res = hit(ui, help, "help").on_hover_text("Help");
        let c = if res.hovered() { FG } else { DIM };
        ui.painter()
            .circle_stroke(help.center(), 9., Stroke::new(1.5_f32, c));
        centered(ui, help.center() - vec2(0., 1.), "?", 14., c, true);
        if res.clicked() {
            self.help = true;
        }
    }
    pub fn signin_screen(&mut self, ui: &mut Ui, r: Rect) {
        let poster_w = (r.width() * 0.45)
            .min(r.width() - 476.)
            .min(r.height() * 0.85)
            .round();
        let poster = rect(0., 0., poster_w, r.height());
        let target = poster_w / r.height();
        let scale = target * 760. / 510.;
        let crop = vec2(1_f32.min(scale), 1_f32.min(1. / scale));
        let uv = Rect::from_center_size(pos2(0.5, 0.5), crop);
        let texture = self.poster.get_or_insert_with(|| {
            let image = pictures::decode_png(
                include_bytes!(concat!(env!("OUT_DIR"), "/flight.png")),
                1024,
            )
            .expect("valid embedded artwork");
            ui.ctx()
                .load_texture("flight", image, TextureOptions::LINEAR)
        });
        ui.painter().image(texture.id(), poster, uv, Color32::WHITE);
        let ink = rgb(24, 24, 26);
        let wordmark = rect(25., 22., 119., 43.);
        let tx = FontId::new(30., FontFamily::Name("display".into()));
        ui.painter().text(
            wordmark.left_center(),
            Align2::LEFT_CENTER,
            "Ember",
            tx,
            ink,
        );
        let col = r.width() - poster_w;
        let w = (col - 96.).min(390.);
        let x = (poster_w + (col - w) * 0.5).round();
        let y = (r.center().y - 184.).round();
        ui.painter().text(
            pos2(x - 1., y),
            Align2::LEFT_TOP,
            "Sign in with Discord",
            FontId::new(32., FontFamily::Name("heading".into())),
            FG,
        );
        label(
            ui,
            x,
            y + 62.,
            "Connect your account to see your servers.",
            15.,
            DIM,
            false,
        );
        let field = rect(x, y + 143., w, 45.);
        let token = self.token_mode;
        label(
            ui,
            x,
            y + 121.,
            if token {
                "OAuth2 token"
            } else {
                "Application ID"
            },
            14.,
            FG,
            true,
        );
        if link(
            ui,
            rect(x + w - 110., y + 107., 114., 28.),
            if token {
                "Which token?"
            } else {
                "Find your ID"
            },
        ) {
            self.help = true;
        }
        let response = if token {
            input(
                ui,
                field,
                "token",
                &mut self.token,
                "Access token with identify and guilds scopes",
                true,
            )
        } else {
            input(
                ui,
                field,
                "client",
                &mut self.data.client_id,
                "Application ID from the Developer Portal",
                false,
            )
        };
        if !token && response.changed() {
            self.data.client_id.retain(|c| c.is_ascii_digit());
            self.data.client_id.truncate(20);
        }
        if response.changed() {
            self.error.clear();
        }
        let enter =
            ui.is_enabled() && response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let pending = self.task.is_some();
        let title = if pending {
            "Cancel sign-in"
        } else if token {
            "Sign in with token"
        } else {
            "Continue in browser"
        };
        let primary = rect(x, y + 205., w, 45.);
        let pressed = button(ui, primary, title, !pending).clicked();
        if pending {
            if pressed && let Some(task) = self.task.take() {
                task.cancel.store(true, Ordering::Relaxed);
            }
        } else {
            glyph(
                ui,
                pos2(primary.right() - 24., primary.center().y),
                "\u{e72a}",
                16.,
                DEEP,
            );
            if pressed || enter {
                if !token && !discord::valid_id(self.data.client_id.trim()) {
                    self.error =
                        "Enter the numeric Application ID from the Discord Developer Portal."
                            .into();
                    response.request_focus();
                } else if token && self.token.trim().is_empty() {
                    self.error = "Enter your OAuth2 access token.".into();
                    response.request_focus();
                } else {
                    self.login(ui.ctx());
                }
            }
        }
        let alternate = rect(x, y + 265., w, 34.);
        if let Some(task) = &self.task {
            ui.put(
                rect(x + 1., alternate.top() + 8., 17., 17.),
                Spinner::new().color(ACCENT),
            );
            label(
                ui,
                x + 28.,
                alternate.center().y,
                task.label,
                14.,
                DIM,
                false,
            );
        } else {
            let res = hit(ui, alternate, "alternate");
            let col = if res.hovered() || res.has_focus() {
                FG
            } else {
                DIM
            };
            let text = if token {
                "Sign in with browser"
            } else {
                "Use an OAuth2 token"
            };
            centered(ui, alternate.center() + vec2(11., 0.), text, 14., col, true);
            glyph(
                ui,
                alternate.center() - vec2(if token { 75. } else { 86. }, 0.),
                if token { "\u{e774}" } else { "\u{e8d7}" },
                15.,
                col,
            );
            if res.clicked() {
                self.token_mode = !token;
                self.token.clear();
                self.error.clear();
            }
        }
        if !self.error.is_empty() {
            wrap(ui, rect(x, y + 309., w, 63.), &self.error, 14., RED);
        } else if token {
            centered(
                ui,
                pos2(x + w * 0.5, y + 322.),
                "Ember does not save your token to disk.",
                13.,
                MUTED,
                false,
            );
        }
        let bottom = rect(x, r.bottom() - 65., w, 43.);
        let chat = bottom.translate(vec2(0., -44.));
        fill(ui, rect(x, chat.top() - 4., w, 1.), 0., LINE);
        let open = hit(ui, chat, "open-discord")
            .on_hover_text("Use Discord in your browser. Ctrl+K opens channel links.");
        let color = if open.hovered() || open.has_focus() {
            FG
        } else {
            DIM
        };
        glyph(
            ui,
            pos2(x + 10., chat.center().y + 3.),
            "\u{e8bd}",
            16.,
            color,
        );
        label(
            ui,
            x + 32.,
            chat.center().y + 2.,
            "Open Discord",
            15.,
            color,
            true,
        );
        ui.painter().text(
            pos2(chat.right() - 24., chat.center().y + 2.),
            Align2::RIGHT_CENTER,
            "In browser",
            font(13., false),
            MUTED,
        );
        glyph(
            ui,
            pos2(chat.right() - 7., chat.center().y + 3.),
            "\u{e8a7}",
            12.,
            color,
        );
        if open.clicked() {
            self.open_chat(Ok(Destination::inbox()), Client::Browser);
        }
        let local = hit(ui, bottom, "offline");
        let text = if local.hovered() || local.has_focus() {
            FG
        } else {
            DIM
        };
        glyph(
            ui,
            pos2(x + 10., bottom.center().y + 4.),
            "\u{e7f8}",
            17.,
            text,
        );
        label(
            ui,
            x + 32.,
            bottom.center().y + 3.,
            "Local channels",
            15.,
            text,
            true,
        );
        ui.painter().text(
            pos2(bottom.right() - 24., bottom.center().y + 3.),
            Align2::RIGHT_CENTER,
            "Use offline",
            font(13., false),
            MUTED,
        );
        glyph(
            ui,
            pos2(bottom.right() - 7., bottom.center().y + 4.),
            "\u{e76c}",
            12.,
            text,
        );
        if local.clicked() && !self.data.channels.is_empty() {
            self.switch(Page::Local(0));
        }
    }

    pub fn chat(&mut self, ui: &mut Ui, r: Rect) {
        let page = self.page;
        let local = matches!(page, Page::Local(_));
        let x = r.left() + 22.;
        let w = r.width() - 44.;
        let y = r.top();
        let name = match page {
            Page::Local(i) => format!("#{}", short(&self.data.channels[i].name, 24)),
            _ => "Posts".into(),
        };
        let notes = match page {
            Page::Local(i) => &mut self.data.channels[i].notes,
            Page::Webhook(i) => {
                let info = format!("Webhook   •   Channel {}", self.hooks[&i].channel_id);
                label(ui, x, y + 18., &info, 14., DIM, false);
                if link(ui, rect(x + w - 120., y + 3., 120., 30.), "Back to server") {
                    self.switch(Page::Server(i));
                    return;
                }
                self.posted.entry(i).or_default()
            }
            _ => return,
        };
        self.history.refresh(notes, &self.search, self.pinned);
        let mut offset = if local { 15. } else { 39. };
        if self.history.last_page() > 0 {
            let top = y + offset - 6.;
            let older = rect(x, top, 82., 28.);
            let newer = rect(x + w - 164., top, 82., 28.);
            let latest = rect(x + w - 82., top, 82., 28.);
            if self.history.page < self.history.last_page() && link(ui, older, "‹ Older") {
                self.history.page += 1;
            }
            if self.history.page > 0 {
                if link(ui, newer, "Newer ›") {
                    self.history.page -= 1;
                }
                if link(ui, latest, "Latest") {
                    self.history.page = 0;
                }
            }
            let range = self.history.range();
            centered(
                ui,
                pos2(x + w * 0.5 - 24., top + 14.),
                &format!(
                    "{}–{} of {}",
                    range.start + 1,
                    range.end,
                    self.history.count()
                ),
                13.,
                DIM,
                false,
            );
            offset += 34.;
        }
        let messages = rect(x, y + offset, w, r.height() - offset - 95.);
        let mut sub = child(ui, messages, "messages");
        let mut remove = None;
        let mut changed = false;
        ScrollArea::vertical()
            .stick_to_bottom(true)
            .id_salt((page, self.history.page))
            .show(&mut sub, |ui| {
                for j in self.history.indices() {
                    let n = &mut notes[j];
                    let width = ui.available_width() - 12.;
                    let (row, _) = ui.allocate_exact_size(vec2(width, 28.), Sense::hover());
                    label(
                        ui,
                        row.left(),
                        row.center().y,
                        if local { "You" } else { "Webhook" },
                        15.,
                        HIGHLIGHT,
                        true,
                    );
                    label(
                        ui,
                        row.left() + 76.,
                        row.center().y,
                        &n.time,
                        13.,
                        MUTED,
                        false,
                    );
                    if local {
                        for (k, icon) in ["\u{e718}", "\u{e74d}"].iter().enumerate() {
                            let action =
                                rect(row.right() - 68. + 34. * k as f32, row.top(), 30., 28.);
                            let res = hit(ui, action, (j, k)).on_hover_text(if k == 0 {
                                "Pin or unpin note"
                            } else {
                                "Delete note"
                            });
                            glyph(
                                ui,
                                action.center(),
                                icon,
                                15.,
                                if k == 0 && n.pinned {
                                    HIGHLIGHT
                                } else if res.hovered() {
                                    FG
                                } else {
                                    MUTED
                                },
                            );
                            if res.clicked() {
                                if k == 0 {
                                    n.pinned = !n.pinned;
                                    changed = true;
                                } else {
                                    remove = Some(j);
                                }
                            }
                        }
                    }
                    ui.add(
                        Label::new(RichText::new(&n.body).size(16.))
                            .wrap()
                            .selectable(true),
                    );
                    ui.add_space(9.);
                }
                if self.history.count() == 0 {
                    let p = messages.left_bottom();
                    let filtered = !self.search.is_empty() || self.pinned;
                    let title = if filtered { "No matches" } else { &name };
                    let (desc, icon) = if filtered {
                        ("Check your search and pinned notes filter.", "\u{e721}")
                    } else if local {
                        ("Notes stay on this computer.", "\u{e72e}")
                    } else {
                        (
                            "Messages will appear in Discord under the webhook's name.",
                            "\u{e774}",
                        )
                    };
                    ui.painter().text(
                        p - vec2(0., 60.),
                        Align2::LEFT_CENTER,
                        title,
                        FontId::new(27., FontFamily::Name("heading".into())),
                        FG,
                    );
                    glyph(ui, p + vec2(8., -24.), icon, 14., MUTED);
                    label(ui, p.x + 25., p.y - 25., desc, 15., DIM, false);
                }
            });
        if let Some(j) = remove {
            notes.remove(j);
            changed = true;
        }
        let draft = self.drafts.entry(page).or_default();
        let field = rect(x, r.bottom() - 82., w, 56.);
        fill(ui, field, 8., rgb(44, 44, 48));
        let mut editor = child(ui, rect(x + 14., field.top() + 8., w - 76., 40.), "editor");
        let edit = ScrollArea::vertical()
            .id_salt(("composer", page))
            .show(&mut editor, |ui| {
                ui.add_sized(
                    vec2(w - 88., 40.),
                    TextEdit::multiline(draft)
                        .id_salt(("draft", page))
                        .font(FontId::proportional(16.))
                        .frame(false)
                        .char_limit(2000)
                        .hint_text(
                            RichText::new(if local {
                                format!("Add a note to {name}")
                            } else {
                                "Post as webhook".to_owned()
                            })
                            .color(MUTED),
                        )
                        .desired_rows(1)
                        .desired_width(w - 88.)
                        .vertical_align(Align::Center)
                        .return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter)),
                )
            })
            .inner;
        let send = rect(field.right() - 48., field.top() + 8., 40., 40.);
        let enabled = !draft.trim().is_empty() && (local || self.task.is_none());
        if enabled {
            fill(ui, send, 6., ACCENT);
        }
        glyph(
            ui,
            send.center(),
            "\u{e724}",
            18.,
            if enabled { DEEP } else { MUTED },
        );
        let click = hit(ui, send, "send")
            .on_hover_text(if local { "Save" } else { "Post to Discord" })
            .clicked();
        let enter =
            edit.has_focus() && ui.input(|i| i.key_pressed(Key::Enter) && i.modifiers.is_none());
        if ui.is_enabled() && enabled && (enter || click) {
            edit.request_focus();
            match page {
                Page::Local(_) => {
                    notes.push(Note::new(std::mem::take(draft)));
                    self.pinned = false;
                    self.search.clear();
                    self.history.page = 0;
                    changed = true;
                }
                Page::Webhook(i) => {
                    let hook = self.hooks[&i].clone();
                    let text = draft.clone();
                    self.start(ui.ctx(), "Posting to Discord…", false, move |_| {
                        discord::publish(&hook, &text)?;
                        Ok(Reply::Sent(i, text))
                    });
                }
                _ => {}
            }
        }
        if changed {
            self.history.invalidate();
            self.save_data();
        }
    }

    pub(super) fn open_switcher(&mut self) {
        self.quick = Some(String::new());
        self.selection = 0;
    }
    fn switcher(&mut self, ctx: &Context) {
        let Some(query) = self.quick.as_mut() else {
            return;
        };
        let mut next = None;
        Window::new("Jump to")
            .id(Id::new("quick"))
            .title_bar(false)
            .anchor(Align2::CENTER_CENTER, vec2(0., -50.))
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.set_width(440.);
                let (field, _) = ui.allocate_exact_size(vec2(440., 40.), Sense::hover());
                let response = input(
                    ui,
                    field,
                    "find",
                    query,
                    "Search or paste a Discord channel link",
                    false,
                );
                if response.changed() {
                    self.selection = 0;
                }
                response.request_focus();
                let needle = query.trim().trim_start_matches('#').to_lowercase();
                let server = match self.page {
                    Page::Server(i) | Page::Webhook(i) if discord::valid_id(&needle) => {
                        self.account.as_ref().map(|a| a.guilds[i].id.as_str())
                    }
                    _ => None,
                };
                let mut rows = Vec::new();
                if let Ok(target) = Destination::parse(query, server) {
                    let name = match target.channel() {
                        Some(id) => format!("Channel {id}"),
                        None => "Open Discord".into(),
                    };
                    rows.push((Jump::Chat(target), name));
                } else {
                    if let Some(a) = &self.account {
                        for item in self.data.shortcuts.iter().filter(|s| s.user == a.user.id) {
                            let Some(guild) = a.guilds.iter().find(|g| g.id == item.guild) else {
                                continue;
                            };
                            let name = format!("{} · {}", item.name, guild.name);
                            if (needle.is_empty() || name.to_lowercase().contains(&needle))
                                && discord::valid_id(&item.channel)
                                && let Ok(dest) = Destination::parse(&item.channel, Some(&guild.id))
                            {
                                rows.push((Jump::Chat(dest), name));
                            }
                        }
                    }
                    rows.extend(
                        self.data
                            .channels
                            .iter()
                            .enumerate()
                            .filter(|(_, c)| {
                                needle.is_empty() || c.name.to_lowercase().contains(&needle)
                            })
                            .map(|(i, c)| (Jump::Page(Page::Local(i)), c.name.clone())),
                    );
                    if let Some(a) = &self.account {
                        rows.extend(
                            a.guilds
                                .iter()
                                .enumerate()
                                .filter(|(_, g)| {
                                    needle.is_empty() || g.name.to_lowercase().contains(&needle)
                                })
                                .map(|(i, g)| (Jump::Page(Page::Server(i)), g.name.clone())),
                        );
                    }
                }
                if rows.is_empty() {
                    ui.label("No results");
                } else {
                    let key = |key| ctx.input(|i| i.key_pressed(key));
                    if key(Key::ArrowDown) {
                        self.selection = (self.selection + 1) % rows.len();
                    }
                    if key(Key::ArrowUp) {
                        self.selection = (self.selection + rows.len() - 1) % rows.len();
                    }
                    self.selection = self.selection.min(rows.len() - 1);
                    let desktop = ctx.input(|i| i.modifiers.shift);
                    if key(Key::Enter) {
                        next = Some((rows[self.selection].0.clone(), desktop));
                    }
                    if rows.iter().any(|(jump, _)| matches!(jump, Jump::Chat(_))) {
                        ui.label(
                            RichText::new(
                                "Enter opens your browser  ·  Shift+Enter opens the desktop app",
                            )
                            .size(13.)
                            .color(DIM),
                        );
                    }
                    ScrollArea::vertical().max_height(264.).show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 2.;
                        for (i, (page, name)) in rows.iter().enumerate() {
                            let (row, res) =
                                ui.allocate_exact_size(vec2(429., 36.), Sense::click());
                            let selected = self.selection == i;
                            if selected
                                && (key(Key::ArrowUp) || key(Key::ArrowDown) || response.changed())
                            {
                                res.scroll_to_me(None);
                            }
                            if !ui.is_rect_visible(row) {
                                continue;
                            }
                            if selected || res.hovered() {
                                fill(ui, row, 5., if selected { LINE } else { CARD });
                            }
                            let (symbol, kind) = match page {
                                Jump::Page(Page::Local(_)) => ("#", "Local"),
                                Jump::Chat(_) => ("#", "Discord"),
                                _ => ("@", "Server"),
                            };
                            label(
                                ui,
                                row.left() + 12.,
                                row.center().y,
                                symbol,
                                16.,
                                if selected { HIGHLIGHT } else { DIM },
                                true,
                            );
                            label(
                                ui,
                                row.left() + 39.,
                                row.center().y,
                                &short(name, 30),
                                15.,
                                FG,
                                false,
                            );
                            label(
                                ui,
                                row.right() - 78.,
                                row.center().y,
                                kind,
                                12.,
                                MUTED,
                                false,
                            );
                            if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                                next = Some((page.clone(), desktop));
                            }
                        }
                    });
                }
            });
        if let Some((jump, desktop)) = next {
            self.quick = None;
            match jump {
                Jump::Page(page) => self.switch(page),
                Jump::Chat(dest) => self.open_chat(
                    Ok(dest),
                    if desktop {
                        Client::Desktop
                    } else {
                        Client::Browser
                    },
                ),
            }
        }
    }
    pub fn dialogs(&mut self, ctx: &Context) {
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            self.help = false;
            self.adding = None;
            self.confirm = None;
            self.quick = None;
        }
        self.switcher(ctx);
        let dialog = |title| {
            Window::new(title)
                .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                .resizable(false)
                .title_bar(false)
                .default_width(430.)
        };
        if self.help {
            let home = self.page == Page::Home && self.account.is_none();
            let title = if !home {
                "Keyboard shortcuts"
            } else if self.token_mode {
                "OAuth2 access token"
            } else {
                "Find your Application ID"
            };
            dialog("help").show(ctx,|ui|{
                ui.set_width(440.);
                let (head,_)=ui.allocate_exact_size(vec2(440.,38.),Sense::hover());
                label(ui,head.left(),head.center().y,title,21.,FG,true);
                let close=rect(head.right()-32.,head.top()+3.,32.,32.);
                let res=hit(ui,close,"close");
                glyph(ui,close.center(),"\u{e711}",14.,if res.hovered(){FG}else{DIM});
                if res.clicked(){self.help=false;}
                ui.add_space(4.);
                if !home {
                    for (key,action) in [("Ctrl + K","Jump to a channel or server"),("Ctrl + F","Search notes or servers"),("Shift + Enter","Insert a line break"),("Esc","Close dialog")]{
                        let (row,_)=ui.allocate_exact_size(vec2(440.,29.),Sense::hover());
                        label(ui,row.left(),row.center().y,action,15.,FG,false);
                        ui.painter().text(row.right_center(),Align2::RIGHT_CENTER,key,font(14.,true),HIGHLIGHT);
                    }
                    ui.separator();
                    ui.label(RichText::new("Paste a Discord channel link into Jump to. Enter opens your browser and Shift+Enter opens the desktop app. Local notes stay on this PC.").color(DIM));
                }else if self.token_mode{
                    ui.label("Use an OAuth2 access token with the identify and guilds scopes.");
                    ui.label(RichText::new("Keep your token private. Passwords, client secrets, session tokens, and bot tokens are unsupported.").color(DIM));
                }else{
                    ui.label("Open or create an app in the Discord Developer Portal. Copy the Application ID from General Information.");
                    ui.add_space(6.);
                    ui.label("Under OAuth2 → Redirects, add this callback URL and save your changes.");
                    let (row,_)=ui.allocate_exact_size(vec2(440.,40.),Sense::hover());
                    let res=hit(ui,row,"copy");
                    fill(ui,row,5.,if res.hovered(){LINE}else{DEEP});
                    if res.clicked(){ctx.copy_text(discord::REDIRECT.into());self.copied=true;}
                    label(ui,row.left()+12.,row.center().y,discord::REDIRECT,14.,FG,false);
                    glyph(ui,row.right_center()-vec2(23.,0.),if self.copied{"\u{e73e}"}else{"\u{e8c8}"},16.,if self.copied{GREEN}else{DIM});
                    res.on_hover_text("Copy URL");
                    ui.add_space(4.);
                    ui.label(RichText::new("Return to Ember, paste the ID, and approve access on discord.com. Ember never asks for your password.").color(DIM));
                    ui.add_space(10.);
                    let (btn,_)=ui.allocate_exact_size(vec2(440.,40.),Sense::hover());
                    if button(ui,btn,"Open Developer Portal",true).clicked(){
                        let _=webbrowser::open(PORTAL);
                    }
                }
            });
        }
        if let Some(name) = &mut self.adding {
            let mut close = false;
            let mut create = false;
            dialog("New local channel").show(ctx, |ui| {
                ui.set_width(400.);
                ui.label(RichText::new("New local channel").font(font(20., true)));
                ui.add_space(6.);
                let (r, _) = ui.allocate_exact_size(vec2(400., 40.), Sense::hover());
                let field = input(ui, r, "new-channel", name, "Channel name", false);
                if field.changed() {
                    self.error.clear();
                }
                field.request_focus();
                if !self.error.is_empty() {
                    ui.label(RichText::new(&self.error).color(RED));
                }
                ui.add_space(6.);
                let (row, _) = ui.allocate_exact_size(vec2(400., 38.), Sense::hover());
                close =
                    button(ui, rect(row.left(), row.top(), 194., 38.), "Cancel", false).clicked();
                create = button(
                    ui,
                    rect(row.left() + 206., row.top(), 194., 38.),
                    "Create",
                    true,
                )
                .clicked()
                    || ui.input(|i| i.key_pressed(Key::Enter));
            });
            if create {
                if let Some(i) = self.data.add_channel(name) {
                    self.switch(Page::Local(i));
                    self.save_data();
                    close = true;
                } else {
                    self.error = "Enter a unique channel name of up to 32 characters.".into();
                }
            }
            if close {
                self.adding = None;
            }
        }
        if let Some(i) = self.confirm {
            dialog("Connect a Discord channel").show(ctx,|ui|{
                ui.set_width(430.);
                ui.label(RichText::new("Connect a Discord channel").font(font(20.,true)));
                if let Some(server)=self.account.as_ref().and_then(|a|a.guilds.get(i)){
                    ui.label(RichText::new(&server.name).color(HIGHLIGHT));
                }
                ui.label("Select this same server and a channel in Discord within five minutes. If the server is missing, cancel and check your permissions. You can remove the webhook later in the server's Integrations settings.");
                ui.label("Ember keeps the webhook URL in memory until you sign out. Press Enter or click Send to publish a message.");
                ui.add_space(8.);
                let (row,_)=ui.allocate_exact_size(vec2(430.,40.),Sense::hover());
                    if button(ui,rect(row.left()+180.,row.top(),250.,40.),"Choose channel in Discord",true).clicked(){
                        let a=self.account.as_ref().unwrap();
                        let (id,uid,gid)=(a.client_id.clone(),a.user.id.clone(),a.guilds[i].id.clone());
                        self.confirm=None;
                        self.start(ctx,"Approve the webhook in Discord…",true,move|c|discord::connect(&id,&uid,&gid,c).map(Reply::Linked));
                    }
                    if button(ui,rect(row.left(),row.top(),168.,40.),"Cancel",false).clicked(){self.confirm=None;}
            });
        }
    }
}
