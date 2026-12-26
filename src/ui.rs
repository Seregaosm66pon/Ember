use eframe::egui::*;

pub const FG: Color32 = rgb(246, 245, 242);
pub const DIM: Color32 = rgb(179, 179, 183);
pub const MUTED: Color32 = rgb(145, 145, 151);
pub const ACCENT: Color32 = rgb(255, 98, 57);
pub const HIGHLIGHT: Color32 = rgb(255, 132, 95);
pub const BG: Color32 = rgb(27, 27, 30);
pub const SIDE: Color32 = rgb(21, 21, 23);
pub const DEEP: Color32 = rgb(16, 16, 18);
pub const CARD: Color32 = rgb(36, 36, 39);
pub const LINE: Color32 = rgb(54, 54, 59);
pub const GREEN: Color32 = rgb(96, 210, 161);
pub const RED: Color32 = rgb(255, 154, 158);
pub const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn setup(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let dir = std::path::PathBuf::from(std::env::var_os("WINDIR").unwrap_or("C:\\Windows".into()))
        .join("Fonts");
    for (name, file) in [
        ("regular", "segoeui.ttf"),
        ("bold", "seguisb.ttf"),
        ("heading", "segoeuib.ttf"),
        ("display", "seguibl.ttf"),
        ("icons", "segmdl2.ttf"),
    ] {
        let mut list = fonts.families[&FontFamily::Proportional].clone();
        if let Ok(bytes) = std::fs::read(dir.join(file)) {
            fonts
                .font_data
                .insert(name.into(), FontData::from_owned(bytes));
            list.insert(0, name.into());
        }
        let family = if name == "regular" {
            FontFamily::Proportional
        } else {
            FontFamily::Name(name.into())
        };
        fonts.families.insert(family, list);
    }
    ctx.set_fonts(fonts);
    let mut style = (*ctx.style()).clone();
    style.visuals = Visuals::dark();
    style.visuals.override_text_color = Some(FG);
    style.visuals.selection.bg_fill = rgb(157, 65, 41);
    style.visuals.window_fill = BG;
    style.visuals.window_rounding = 7.0.into();
    style.spacing.window_margin = Margin::same(18.);
    style.spacing.item_spacing = vec2(8., 8.);
    style
        .text_styles
        .insert(TextStyle::Body, FontId::proportional(15.));
    ctx.set_style(style);
}
pub fn font(size: f32, bold: bool) -> FontId {
    if bold {
        FontId::new(size, FontFamily::Name("bold".into()))
    } else {
        FontId::proportional(size)
    }
}
pub fn label(ui: &Ui, x: f32, y: f32, s: &str, size: f32, c: Color32, bold: bool) {
    ui.painter()
        .text(pos2(x, y), Align2::LEFT_CENTER, s, font(size, bold), c);
}
pub fn centered(ui: &Ui, p: Pos2, s: &str, size: f32, c: Color32, bold: bool) {
    ui.painter()
        .text(p, Align2::CENTER_CENTER, s, font(size, bold), c);
}
pub fn glyph(ui: &Ui, p: Pos2, s: &str, size: f32, c: Color32) {
    ui.painter().text(
        p,
        Align2::CENTER_CENTER,
        s,
        FontId::new(size, FontFamily::Name("icons".into())),
        c,
    );
}
pub fn fill(ui: &Ui, r: Rect, rad: f32, c: Color32) {
    ui.painter().rect_filled(r, rad, c);
}
pub fn hit(ui: &Ui, r: Rect, id: impl std::hash::Hash) -> Response {
    ui.interact(r, ui.id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand)
}
pub fn button(ui: &Ui, r: Rect, text: &str, primary: bool) -> Response {
    let res = hit(ui, r, (text, r.top() as i32));
    let bg = match (primary, res.hovered() || res.has_focus()) {
        (true, true) => rgb(255, 122, 80),
        (true, false) => ACCENT,
        (false, true) => rgb(67, 67, 70),
        (false, false) => LINE,
    };
    fill(ui, r, 6., bg);
    centered(
        ui,
        r.center(),
        text,
        15.,
        if primary { DEEP } else { FG },
        true,
    );
    res
}
pub fn link(ui: &Ui, r: Rect, text: &str) -> bool {
    let res = hit(ui, r, text);
    centered(
        ui,
        r.center(),
        text,
        14.,
        if res.hovered() { FG } else { HIGHLIGHT },
        true,
    );
    res.clicked()
}
pub fn input(
    ui: &mut Ui,
    r: Rect,
    id: &str,
    text: &mut String,
    hint: &str,
    secret: bool,
) -> Response {
    fill(ui, r, 6., CARD);
    let res = ui.put(
        r.shrink2(vec2(12., 2.)),
        TextEdit::singleline(text)
            .id_salt(id)
            .font(FontId::proportional(15.))
            .password(secret)
            .hint_text(RichText::new(hint).color(MUTED))
            .frame(false)
            .vertical_align(Align::Center)
            .char_limit(match (id, secret) {
                (_, true) => 16_384,
                ("shortcut-name", _) => 40,
                _ => 2048,
            })
            .desired_width(r.width() - 24.),
    );
    if secret && let Some(mut state) = TextEdit::load_state(ui.ctx(), res.id) {
        state.clear_undoer();
        state.store(ui.ctx(), res.id);
    }
    ui.painter().rect_stroke(
        r,
        6.,
        Stroke::new(
            1_f32,
            if res.has_focus() {
                ACCENT
            } else {
                rgb(68, 68, 72)
            },
        ),
    );
    res
}
pub fn picture(ui: &Ui, r: Rect, texture: &TextureHandle, rad: impl Into<Rounding>) {
    Image::new(texture)
        .fit_to_exact_size(r.size())
        .rounding(rad)
        .paint_at(ui, r);
}
pub fn short(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n - 1).collect::<String>())
    } else {
        s.to_owned()
    }
}
pub fn avatar(ui: &Ui, r: Rect, name: &str, img: Option<(&TextureHandle, Rect)>, i: usize) {
    let rad = r.width() * 0.36;
    if let Some((t, uv)) = img {
        Image::new(t)
            .uv(uv)
            .fit_to_exact_size(r.size())
            .rounding(rad)
            .paint_at(ui, r);
    } else {
        fill(
            ui,
            r,
            rad,
            [
                ACCENT,
                rgb(44, 134, 144),
                rgb(194, 99, 87),
                rgb(73, 110, 197),
            ][i % 4],
        );
        centered(
            ui,
            r.center(),
            &name.chars().take(1).collect::<String>().to_uppercase(),
            r.width() * 0.46,
            FG,
            true,
        );
    }
}
pub fn child(ui: &mut Ui, r: Rect, id: &str) -> Ui {
    let mut sub = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(r)
            .layout(Layout::top_down(Align::Min)),
    );
    sub.set_clip_rect(r.intersect(ui.clip_rect()));
    sub
}
pub fn wrap(ui: &Ui, r: Rect, s: &str, size: f32, c: Color32) {
    let galley = ui
        .painter()
        .layout(s.to_string(), font(size, false), c, r.width());
    ui.painter()
        .with_clip_rect(r.intersect(ui.clip_rect()))
        .galley(r.min, galley, c);
}
