#![windows_subsystem = "windows"]
mod discord;
mod proxy;
mod store;
#[cfg(test)]
mod tests;
mod ui;
mod views;

use discord::{Account, Cancel, Hook};
use eframe::egui::*;
use std::{
    collections::HashMap,
    sync::{Arc, atomic::Ordering, mpsc},
};
use store::{Data, Note};
use ui::*;

const MARK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/mark.rgba"));

fn main() -> eframe::Result<()> {
    let size = [1130., 735.];
    #[cfg(feature = "preview")]
    let size = if std::env::var("EMBER_PREVIEW").is_ok_and(|v| v.contains("small")) {
        [860., 610.]
    } else {
        size
    };
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title(concat!("Ember ", env!("CARGO_PKG_VERSION")))
            .with_inner_size(size)
            .with_min_inner_size([860., 610.])
            .with_icon(IconData {
                rgba: MARK.to_vec(),
                width: 64,
                height: 64,
            }),
        centered: true,
        ..Default::default()
    };
    eframe::run_native(
        "Ember",
        options,
        Box::new(|cc| Ok(Box::new(Ember::new(&cc.egui_ctx)))),
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Page {
    Home,
    Local(usize),
    Server(usize),
}
enum Reply {
    SignedIn(Account),
    Linked(Hook),
    Sent(usize, String),
}
struct Task {
    rx: mpsc::Receiver<Result<Reply, String>>,
    cancel: Cancel,
    label: &'static str,
    cancellable: bool,
}
struct Ember {
    data: Data,
    read_only: bool,
    account: Option<Account>,
    hooks: HashMap<usize, Arc<Hook>>,
    posted: HashMap<usize, Vec<Note>>,
    pictures: HashMap<String, TextureHandle>,
    logo: TextureHandle,
    poster: TextureHandle,
    page: Page,
    token_mode: bool,
    token: String,
    task: Option<Task>,
    error: String,
    drafts: HashMap<Page, String>,
    search: String,
    pinned: bool,
    adding: Option<String>,
    quick: Option<String>,
    selection: usize,
    collapsed: bool,
    help: bool,
    confirm: Option<usize>,
    copied: bool,
    icons: Option<mpsc::Receiver<(String, Vec<u8>)>>,
    stop_icons: Cancel,
    #[cfg(feature = "preview")]
    preview: Option<String>,
}
fn texture(ctx: &Context, key: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let image = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    Some(ctx.load_texture(
        key,
        ColorImage::from_rgba_unmultiplied(size, &image),
        TextureOptions::LINEAR,
    ))
}
impl Ember {
    fn new(ctx: &Context) -> Self {
        setup(ctx);
        #[cfg(feature = "preview")]
        let preview = std::env::var("EMBER_PREVIEW").ok();
        let data = if cfg!(test) {
            Ok(Data::default())
        } else {
            Data::load()
        };
        #[cfg(feature = "preview")]
        let data = if preview.is_some() {
            Ok(Data::default())
        } else {
            data
        };
        Self {
            read_only: data.is_err(),
            data: data.unwrap_or_default(),
            account: None,
            hooks: HashMap::new(),
            posted: HashMap::new(),
            pictures: HashMap::new(),
            logo: ctx.load_texture(
                "logo",
                ColorImage::from_rgba_premultiplied([64, 64], MARK),
                TextureOptions::LINEAR,
            ),
            poster: texture(
                ctx,
                "flight",
                include_bytes!(concat!(env!("OUT_DIR"), "/flight.png")),
            )
            .unwrap(),
            page: Page::Home,
            token_mode: false,
            token: String::new(),
            task: None,
            error: String::new(),
            drafts: HashMap::new(),
            search: String::new(),
            pinned: false,
            adding: None,
            quick: None,
            selection: 0,
            collapsed: false,
            help: false,
            confirm: None,
            copied: false,
            icons: None,
            stop_icons: Cancel::default(),
            #[cfg(feature = "preview")]
            preview,
        }
    }
    fn save_data(&mut self) {
        if cfg!(test) {
            return;
        }
        if self.read_only || self.data.save().is_err() {
            self.error =
                "Could not save workspace.json. Check the file and its permissions.".into();
        }
    }
    fn switch(&mut self, page: Page) {
        self.page = page;
        self.search.clear();
        self.pinned = false;
        self.error.clear();
        self.token.clear();
    }
    fn start(
        &mut self,
        ctx: &Context,
        label: &'static str,
        cancellable: bool,
        f: impl FnOnce(Cancel) -> Result<Reply, String> + Send + 'static,
    ) {
        if self.task.is_some() {
            return;
        }
        self.error.clear();
        let (tx, rx) = mpsc::channel();
        let cancel = Cancel::default();
        self.task = Some(Task {
            rx,
            cancel: cancel.clone(),
            label,
            cancellable,
        });
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(f(cancel));
            ctx.request_repaint();
        });
    }
    fn login(&mut self, ctx: &Context) {
        if self.token_mode {
            let token = std::mem::take(&mut self.token);
            self.start(
                ctx,
                "Loading your profile and servers…",
                true,
                move |_| discord::login(token).map(Reply::SignedIn),
            );
        } else {
            let id = self.data.client_id.trim().to_string();
            self.start(ctx, "Confirm sign-in in your browser…", true, move |c| {
                discord::sign_in(&id, c).map(Reply::SignedIn)
            });
        }
    }
    fn logged_in(&mut self, ctx: &Context, account: Account) {
        if let Some(pic) = account
            .avatar
            .as_deref()
            .and_then(|b| texture(ctx, "avatar", b))
        {
            self.pictures.insert("me".into(), pic);
        }
        let items: Vec<_> = account
            .guilds
            .iter()
            .filter_map(|g| Some((g.id.clone(), g.icon.clone()?)))
            .collect();
        let (tx, rx) = mpsc::channel();
        self.icons = Some(rx);
        self.stop_icons = Cancel::default();
        let stop = self.stop_icons.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            for (id, hash) in items {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                if let Some(bytes) = discord::picture("icons", &id, &hash) {
                    if tx.send((id, bytes)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            }
        });
        self.data.client_id = account.client_id.clone();
        self.save_data();
        self.account = Some(account);
        self.page = Page::Home;
    }
    fn logout(&mut self) {
        self.stop_icons.store(true, Ordering::Relaxed);
        self.icons = None;
        self.account = None;
        self.pictures.clear();
        self.hooks.clear();
        self.posted.clear();
        self.drafts.retain(|p, _| matches!(p, Page::Local(_)));
        self.switch(Page::Home);
    }
    fn poll(&mut self, ctx: &Context) {
        if let Some(rx) = &self.icons {
            while let Ok((id, bytes)) = rx.try_recv() {
                if let Some(t) = texture(ctx, &id, &bytes) {
                    self.pictures.insert(id, t);
                }
            }
        }
        let Some(task) = &self.task else {
            return;
        };
        let result = match task.rx.try_recv() {
            Ok(r) => r,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => Err("Operation interrupted.".into()),
        };
        self.task = None;
        match result {
            Err(e) => self.error = e,
            Ok(Reply::SignedIn(a)) => self.logged_in(ctx, a),
            Ok(Reply::Linked(hook)) => {
                if let Some(i) = self
                    .account
                    .as_ref()
                    .and_then(|a| a.guilds.iter().position(|g| g.id == hook.guild_id))
                {
                    self.hooks.insert(i, Arc::new(hook));
                    self.switch(Page::Server(i));
                }
            }
            Ok(Reply::Sent(i, text)) => {
                let page = Page::Server(i);
                if self.drafts.get(&page) == Some(&text) {
                    self.drafts.remove(&page);
                }
                self.posted.entry(i).or_default().push(Note::new(text));
            }
        }
    }
}

impl eframe::App for Ember {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        #[cfg(feature = "preview")]
        if let Some(path) = self.preview.clone() {
            if path.contains("local") {
                self.page = Page::Local(0);
            }
            if path.contains("quick") {
                self.page = Page::Local(0);
                self.open_switcher();
            }
            self.help = path.contains("help");
            self.token_mode = path.contains("token");
            if ctx.cumulative_pass_nr() > 4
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
                    path,
                    &bytes,
                    img.width() as u32,
                    img.height() as u32,
                    image::ColorType::Rgba8,
                )
                .unwrap();
                ctx.send_viewport_cmd(ViewportCommand::Close);
            } else {
                ctx.send_viewport_cmd(ViewportCommand::Screenshot);
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }
        self.draw(ctx);
    }
}

impl Ember {
    fn draw(&mut self, ctx: &Context) {
        let signin = self.page == Page::Home && self.account.is_none();
        if !signin
            && !self.help
            && self.adding.is_none()
            && self.confirm.is_none()
            && ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::K))
        {
            self.open_switcher();
        }
        CentralPanel::default()
            .frame(Frame::none().fill(BG))
            .show(ctx, |ui| {
                let r = ui.max_rect();
                if self.help
                    || self.adding.is_some()
                    || self.quick.is_some()
                    || self.confirm.is_some()
                {
                    ui.disable();
                }
                if signin {
                    self.signin_screen(ui, r);
                    return;
                }
                let x = if self.account.is_some() { 296. } else { 234. };
                self.sidebar(ui, x, r.height());
                if self.page == Page::Home && self.account.is_none() {
                    ctx.request_repaint();
                    return;
                }
                let mut content = rect(x, 0., r.width() - x, r.height());
                if !self.error.is_empty() || self.task.is_some() || self.read_only {
                    content.max.y -= 54.;
                    let bar = rect(x, content.bottom(), content.width(), 54.);
                    fill(ui, bar, 0., SIDE);
                    if let Some(task) = &self.task {
                        ui.put(
                            rect(x + 16., bar.top() + 16., 22., 22.),
                            Spinner::new().color(HIGHLIGHT),
                        );
                        label(ui, x + 51., bar.center().y, task.label, 15., FG, false);
                        if task.cancellable
                            && button(
                                ui,
                                rect(bar.right() - 108., bar.top() + 10., 94., 34.),
                                "Cancel",
                                false,
                            )
                            .clicked()
                        {
                            task.cancel.store(true, Ordering::Relaxed);
                            self.task = None;
                        }
                    } else {
                        let error = if self.error.is_empty() {
                            "Could not read workspace.json. Saving is disabled."
                        } else {
                            &self.error
                        };
                        wrap(
                            ui,
                            bar.shrink2(vec2(16., 6.)).shrink2(vec2(24., 0.)),
                            error,
                            14.,
                            RED,
                        );
                        if hit(ui, rect(x, bar.top(), 38., 54.), "dismiss").clicked() {
                            self.error.clear();
                        }
                        glyph(ui, pos2(x + 20., bar.center().y), "\u{e711}", 12., RED);
                    }
                }
                self.header(ui, content);
                content.min.y += 52.;
                match self.page {
                    Page::Home => self.servers(ui, content),
                    Page::Server(i) if !self.hooks.contains_key(&i) => {
                        self.server_info(ui, content, i)
                    }
                    _ => self.chat(ui, content),
                }
            });
        if self.help || self.adding.is_some() || self.quick.is_some() || self.confirm.is_some() {
            ctx.layer_painter(LayerId::background()).rect_filled(
                ctx.screen_rect(),
                0.,
                Color32::from_black_alpha(142),
            );
        }
        self.dialogs(ctx);
    }
}
