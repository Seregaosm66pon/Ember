#![windows_subsystem = "windows"]
mod channels;
mod discord;
mod history;
mod memory;
mod pictures;
#[cfg(feature = "preview")]
mod preview;
mod proxy;
mod servers;
mod store;
#[cfg(test)]
mod tests;
mod ui;
mod views;

use channels::{Client, Destination};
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
    // Keep the UI usable even on systems whose policy prevents a quota change.
    #[cfg(feature = "preview")]
    if let Ok(mode) = std::env::var("EMBER_PREVIEW")
        && mode.starts_with("memory-")
    {
        if !mode.ends_with("-uncapped") {
            assert!(
                memory::apply() && memory::enforced(),
                "Could not verify the Windows RAM limit"
            );
        }
    } else {
        memory::apply();
    }
    #[cfg(not(feature = "preview"))]
    memory::apply();
    let size = [1130., 735.];
    #[cfg(feature = "preview")]
    let size = preview::window_size(size);
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_active(!cfg!(feature = "preview"))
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
    Webhook(usize),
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
    pictures: pictures::Pictures,
    logo: TextureHandle,
    poster: Option<TextureHandle>,
    page: Page,
    token_mode: bool,
    token: String,
    task: Option<Task>,
    error: String,
    drafts: HashMap<Page, String>,
    search: String,
    pinned: bool,
    history: history::History,
    channel_link: String,
    channel_name: String,
    #[cfg(test)]
    opened: Option<String>,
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
    #[cfg(feature = "preview")]
    preview_frame: usize,
}
impl Ember {
    fn new(ctx: &Context) -> Self {
        setup(ctx);
        #[cfg(feature = "preview")]
        let preview = std::env::var("EMBER_PREVIEW").ok();
        let isolated = cfg!(test);
        #[cfg(feature = "preview")]
        let isolated = isolated || preview.is_some();
        let data = if isolated {
            Ok(Data::default())
        } else {
            Data::load()
        };
        #[cfg(feature = "preview")]
        let data = data.map(|mut data| {
            if preview.is_some() {
                data.client_id.clear();
            }
            data
        });
        Self {
            read_only: data.is_err(),
            data: data.unwrap_or_default(),
            account: None,
            hooks: HashMap::new(),
            posted: HashMap::new(),
            pictures: pictures::Pictures::default(),
            logo: ctx.load_texture(
                "logo",
                ColorImage::from_rgba_premultiplied([64, 64], MARK),
                TextureOptions::LINEAR,
            ),
            poster: None,
            page: Page::Home,
            token_mode: false,
            token: String::new(),
            task: None,
            error: String::new(),
            drafts: HashMap::new(),
            search: String::new(),
            pinned: false,
            history: history::History::default(),
            channel_link: String::new(),
            channel_name: String::new(),
            #[cfg(test)]
            opened: None,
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
            #[cfg(feature = "preview")]
            preview_frame: 0,
        }
    }
    fn save_data(&mut self) {
        #[cfg(feature = "preview")]
        if self.preview.is_some() {
            return;
        }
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
        self.history = history::History::default();
        self.channel_link.clear();
        self.channel_name.clear();
        self.error.clear();
        self.token.clear();
    }
    fn open_chat(&mut self, target: Result<Destination, &'static str>, client: Client) {
        self.error.clear();
        match target {
            Ok(target) => {
                #[cfg(test)]
                {
                    self.opened = Some(target.url(client));
                }
                #[cfg(not(test))]
                if let Err(message) = target.open(client) {
                    self.error = message.into();
                }
            }
            Err(message) => self.error = message.into(),
        }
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
    fn logged_in(&mut self, ctx: &Context, mut account: Account) {
        if let Some(pic) = account.avatar.take() {
            self.pictures.load(ctx, "me".into(), &pic);
        }
        let items: Vec<_> = account
            .guilds
            .iter_mut()
            .filter_map(|g| Some((g.id.clone(), g.icon.take()?)))
            .collect();
        let (tx, rx) = mpsc::sync_channel(4);
        self.icons = Some(rx);
        self.stop_icons = Cancel::default();
        let stop = self.stop_icons.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            if items.is_empty() {
                return;
            }
            let Some(cdn) = discord::cdn() else {
                return;
            };
            for (id, hash) in items {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
                if let Some(bytes) = discord::picture(&cdn, "icons", &id, &hash) {
                    if tx.send((id, bytes)).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            }
        });
        self.data.client_id = account.client_id.clone();
        self.account = Some(account);
        self.switch(Page::Home);
        self.save_data();
    }
    fn logout(&mut self) {
        self.stop_icons.store(true, Ordering::Relaxed);
        self.icons = None;
        self.account = None;
        self.pictures = pictures::Pictures::default();
        self.hooks.clear();
        self.posted.clear();
        self.drafts.retain(|p, _| matches!(p, Page::Local(_)));
        self.switch(Page::Home);
    }
    fn poll(&mut self, ctx: &Context) {
        if let Some(rx) = &self.icons {
            while let Ok((id, bytes)) = rx.try_recv() {
                self.pictures.load(ctx, id, &bytes);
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
                    self.switch(Page::Webhook(i));
                }
            }
            Ok(Reply::Sent(i, text)) => {
                let page = Page::Webhook(i);
                if self.drafts.get(&page) == Some(&text) {
                    self.drafts.remove(&page);
                }
                self.posted.entry(i).or_default().push(Note::new(text));
                if self.page == page {
                    self.history.page = 0;
                }
            }
        }
    }
}

impl eframe::App for Ember {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        #[cfg(feature = "preview")]
        if let Some(mode) = self.preview.clone() {
            self.preview(ctx, &mode);
        }
        self.draw(ctx);
    }
}

impl Ember {
    fn draw(&mut self, ctx: &Context) {
        let signin = self.page == Page::Home && self.account.is_none();
        if !self.help
            && self.adding.is_none()
            && self.quick.is_none()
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
                self.poster = None;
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
                    Page::Server(i) => self.server_info(ui, content, i),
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
