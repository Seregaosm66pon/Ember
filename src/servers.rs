use super::*;

impl Ember {
    pub fn servers(&mut self, ui: &mut Ui, r: Rect) {
        let a = self.account.as_ref().unwrap();
        let mut sub = child(ui, r.shrink(24.), "servers-main");
        let mut next = None;
        ScrollArea::vertical().show(&mut sub, |ui| {
            let width = ui.available_width() - 12.;
            let (head, _) = ui.allocate_exact_size(vec2(width, 110.), Sense::hover());
            fill(ui, rect(head.left(), head.bottom(), width, 1.), 0., LINE);
            let p = head.min;
            avatar(
                ui,
                rect(p.x + 18., p.y + 21., 68., 68.),
                &a.user.username,
                self.pictures.get("me"),
                0,
            );
            label(
                ui,
                p.x + 106.,
                p.y + 39.,
                a.user.global_name.as_ref().unwrap_or(&a.user.username),
                22.,
                FG,
                true,
            );
            label(
                ui,
                p.x + 106.,
                p.y + 72.,
                &format!("@{}   •   Servers  {}", a.user.username, a.guilds.len()),
                15.,
                DIM,
                false,
            );
            ui.add_space(12.);
            let mut found = false;
            let needle = self.search.to_lowercase();
            for (i, g) in a
                .guilds
                .iter()
                .enumerate()
                .filter(|(_, g)| needle.is_empty() || g.name.to_lowercase().contains(&needle))
            {
                found = true;
                let (row, res) = ui.allocate_exact_size(vec2(width, 66.), Sense::click());
                if !ui.is_rect_visible(row) {
                    continue;
                }
                let p = row.min;
                if res.hovered() {
                    fill(ui, row, 6., CARD);
                }
                avatar(
                    ui,
                    rect(p.x + 12., p.y + 12., 42., 42.),
                    &g.name,
                    self.pictures.get(&g.id),
                    i,
                );
                label(ui, p.x + 70., p.y + 32., &short(&g.name, 38), 16., FG, true);
                glyph(ui, pos2(row.right() - 26., p.y + 33.), "\u{e76c}", 15., DIM);
                if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    next = Some(Page::Server(i));
                }
            }
            if !found {
                ui.label("No servers found.");
            }
        });
        if let Some(page) = next {
            self.switch(page);
        }
    }

    pub fn server_info(&mut self, ui: &mut Ui, r: Rect, i: usize) {
        let a = self.account.as_ref().unwrap();
        let g = &a.guilds[i];
        let x = r.left() + 28.;
        let y = r.top() + 26.;
        let w = (r.width() - 56.).min(720.);
        avatar(
            ui,
            rect(x, y, 60., 60.),
            &g.name,
            self.pictures.get(&g.id),
            i,
        );
        ui.painter()
            .with_clip_rect(rect(x + 76., y, w - 76., 34.))
            .text(
                pos2(x + 76., y + 15.),
                Align2::LEFT_CENTER,
                &g.name,
                font(22., true),
                FG,
            );
        let mut info = if g.owner { "Owner" } else { "Member" }.to_owned();
        if let (Some(m), Some(p)) = (g.approximate_member_count, g.approximate_presence_count) {
            info.push_str(&format!("    •    {m} members    •    {p} online"));
        }
        label(ui, x + 76., y + 46., &info, 14., DIM, false);
        if hit(ui, rect(x, y, 60., 60.), "server-id")
            .on_hover_text(format!("Copy server ID  {}", g.id))
            .clicked()
        {
            ui.ctx().copy_text(g.id.clone());
        }
        fill(ui, rect(x, y + 82., w, 1.), 0., LINE);
        label(ui, x, y + 113., "Chat in Discord", 19., FG, true);
        label(
            ui,
            x,
            y + 141.,
            "Read and reply with the account signed in to Discord.",
            15.,
            DIM,
            false,
        );
        let field = input(
            ui,
            rect(x, y + 166., w, 42.),
            "channel-link",
            &mut self.channel_link,
            "Channel link, message link or channel ID (optional)",
            false,
        );
        if field.changed() {
            self.error.clear();
            self.channel_name.clear();
        }
        let target = Destination::parse(&self.channel_link, Some(&g.id));
        let mut launch = None;
        if button(ui, rect(x, y + 220., 180., 40.), "Open in browser", true).clicked()
            || (ui.is_enabled() && field.lost_focus() && ui.input(|k| k.key_pressed(Key::Enter)))
        {
            launch = Some((target.clone(), Client::Browser));
        }
        if button(
            ui,
            rect(x + 191., y + 220., 180., 40.),
            "Open desktop app",
            false,
        )
        .clicked()
        {
            launch = Some((target.clone(), Client::Desktop));
        }
        let mut top = y + 291.;
        let mut save = false;
        if let Ok(ref dest) = target
            && let Some(id) = dest.channel()
        {
            let existing = self
                .data
                .shortcuts
                .iter()
                .find(|s| s.guild == g.id && s.user == a.user.id && s.channel == id);
            if field.changed()
                && let Some(item) = existing
            {
                self.channel_name.clone_from(&item.name);
            }
            let name = input(
                ui,
                rect(x, top - 15., w - 157., 36.),
                "shortcut-name",
                &mut self.channel_name,
                "Channel name for this shortcut",
                false,
            );
            save = button(
                ui,
                rect(x + w - 146., top - 15., 146., 36.),
                if existing.is_some() {
                    "Update shortcut"
                } else {
                    "Save shortcut"
                },
                false,
            )
            .clicked()
                || (ui.is_enabled()
                    && name.lost_focus()
                    && ui.input(|k| k.key_pressed(Key::Enter)));
            top += 54.;
        }
        let footer = r.bottom() - 54.;
        label(ui, x, top, "Saved channels", 16., FG, true);
        ui.painter().text(
            pos2(x + w, top),
            Align2::RIGHT_CENTER,
            "Ctrl+K",
            font(13., false),
            MUTED,
        );
        let mut remove = None;
        let mut list = child(
            ui,
            rect(x, top + 20., w, (footer - top - 28.).max(25.)),
            "shortcuts",
        );
        ScrollArea::vertical().id_salt(i).show(&mut list, |ui| {
            ui.spacing_mut().item_spacing.y = 2.;
            let mut found = false;
            for (index, item) in self
                .data
                .shortcuts
                .iter()
                .enumerate()
                .filter(|(_, s)| s.guild == g.id && s.user == a.user.id)
            {
                found = true;
                let (row, _) = ui.allocate_exact_size(vec2(w - 12., 37.), Sense::hover());
                if !ui.is_rect_visible(row) {
                    continue;
                }
                let open = hit(
                    ui,
                    rect(x, row.top(), row.width() - 88., 37.),
                    ("jump", index),
                )
                .on_hover_text("Open in browser");
                if open.hovered() {
                    fill(ui, row, 5., CARD);
                }
                label(ui, x + 7., row.center().y, "#", 20., MUTED, false);
                ui.painter()
                    .with_clip_rect(
                        rect(x + 31., row.top(), row.width() - 120., 37.).intersect(ui.clip_rect()),
                    )
                    .text(
                        pos2(x + 31., row.center().y),
                        Align2::LEFT_CENTER,
                        &item.name,
                        font(15., true),
                        FG,
                    );
                let app = rect(row.right() - 78., row.top(), 36., 36.);
                let forget = rect(row.right() - 36., row.top(), 36., 36.);
                let desktop = hit(ui, app, ("desktop", index)).on_hover_text("Open desktop app");
                let delete =
                    hit(ui, forget, ("remove", index)).on_hover_text("Remove local shortcut");
                glyph(
                    ui,
                    app.center(),
                    "\u{e7f4}",
                    15.,
                    if desktop.hovered() { FG } else { DIM },
                );
                glyph(
                    ui,
                    forget.center(),
                    "\u{e711}",
                    13.,
                    if delete.hovered() { RED } else { MUTED },
                );
                if open.clicked() || desktop.clicked() {
                    launch = Some((
                        Destination::parse(&item.channel, Some(&g.id)),
                        if desktop.clicked() {
                            Client::Desktop
                        } else {
                            Client::Browser
                        },
                    ));
                }
                if delete.clicked() {
                    remove = Some(index);
                }
            }
            if !found {
                ui.label(
                    RichText::new("Paste a channel link above to save a shortcut on this PC.")
                        .color(MUTED),
                );
            }
        });
        fill(ui, rect(x, footer, w, 1.), 0., LINE);
        let linked = self.hooks.contains_key(&i);
        let tools = hit(ui, rect(x, footer + 6., 184., 40.), "webhook-tools");
        let color = if tools.hovered() { FG } else { MUTED };
        glyph(ui, pos2(x + 8., footer + 26.), "\u{e71b}", 14., color);
        label(
            ui,
            x + 28.,
            footer + 25.,
            if linked {
                "View webhook posts"
            } else {
                "Connect webhook"
            },
            14.,
            color,
            false,
        );
        if save
            && let Ok(dest) = target
            && let Some(id) = dest.channel()
        {
            self.data
                .save_shortcut(&a.user.id, &g.id, id, &self.channel_name);
            self.channel_name.clear();
            self.channel_link.clear();
            self.save_data();
        } else if let Some(idx) = remove {
            self.data.shortcuts.remove(idx);
            self.save_data();
        } else if let Some((dest, client)) = launch {
            self.open_chat(dest, client);
        } else if tools.clicked() && self.task.is_none() {
            if linked {
                self.switch(Page::Webhook(i));
            } else {
                self.confirm = Some(i);
            }
        }
    }
}
