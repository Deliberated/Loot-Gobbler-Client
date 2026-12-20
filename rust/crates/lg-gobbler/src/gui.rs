//! The window: the views of `lg-ui` over the app's records, fed by the capture while the sniffer runs (Java: the
//! "Start sniffer" button; `sniffer=T` in the settings starts it with the app, as the app was left).

use crate::{Feeder, feeder, now_ms};
use std::path::PathBuf;

/// The window as it was left (Java `WindowMemory`: `windowBounds` "x,y,w,h", `windowMaximized`), else 1799 x 1062.
pub fn viewport(props: &lg_app::properties::Properties) -> egui::ViewportBuilder {
    // its own title bar, as the Java app's (FlatLaf's): no frame of the system's
    let mut v = egui::ViewportBuilder::default()
        .with_title("Loot Gobbler")
        .with_app_id("lootgobbler")
        .with_decorations(false)
        .with_min_inner_size([640.0, 420.0]);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../../../assets/icon/lootgobbler-32.png")) {
        v = v.with_icon(std::sync::Arc::new(icon));
    }
    let bounds: Option<Vec<f32>> = props.get("windowBounds").and_then(|b| b.split(',').map(|x| x.trim().parse::<f32>().ok()).collect());
    match bounds.as_deref() {
        Some([x, y, w, h]) if *w >= 200.0 && *h >= 150.0 => v = v.with_position([*x, *y]).with_inner_size([*w, *h]),
        _ => v = v.with_inner_size([1799.0, 1062.0]),
    }
    v.with_maximized(props.get("windowMaximized") == Some("true"))
}

/// A job for the game's web API and its answers.
type WebAnswer = (lg_app::web::Job, Vec<Option<String>>);

pub struct Gui {
    app: lg_app::App,
    /// Another account's records the window shows (the account bar's pick); `app` keeps the one played, fed by the
    /// sniffer. None: the window shows `app`.
    viewed: Option<lg_app::App>,
    /// The game's web API asked off this thread: the answers coming back (job, answers).
    web_answers: (std::sync::mpsc::Sender<WebAnswer>, std::sync::mpsc::Receiver<WebAnswer>),
    own: PathBuf,
    window: lg_ui::window::Window,
    feeder: Feeder,
    capture: Option<lg_capture::live::Capture>,
    /// The window's place and size as last seen, and when it last changed (saved once it rests 600 ms).
    bounds: Option<(String, bool)>,
    bounds_changed: Option<std::time::Instant>,
    /// What the item sounds were last seen at (amulet saves, the matrix firing, the time).
    seen_saves: usize,
    /// Whose records the counts above were seen in (another account's are loaded on switching to it).
    seen_player: Option<String>,
    seen_matrix: i64,
    seen_at: i64,
    /// The dungeon visit last looked at for a dupe (its start).
    seen_visit: Option<i64>,
    overlays: lg_ui::overlay_windows::OverlayWindows,
    /// A file or folder picker open on its thread: the setting it is for, and where its answer comes.
    choosing: Option<(String, std::sync::mpsc::Receiver<Option<PathBuf>>)>,
    frames: u64,
    /// The Loot Gobbler server's calls.
    net: crate::net::Net,
    /// The latest saved run as last seen (a new one may clear a quest map stage).
    seen_run: Option<i64>,
    /// The missions' fetch whose battle pass pictures were looked for (-1: none yet).
    art_for: i64,
    /// The guild your profile on the server last said (None: not uploaded yet this run); another one: the guild's
    /// views asked again.
    guild_synced: Option<String>,
    /// The update checks (none with --offline), and when the restart into a new version began.
    updater: Option<lg_net::updater::Updater>,
    restarting: Option<std::time::Instant>,
    /// Release notes loading on their thread, for the release notes window.
    notes: Option<std::sync::mpsc::Receiver<Result<Vec<lg_ui::welcome::Note>, String>>>,
    /// The app started again to take over the Java app's records: this one closes without writing anything.
    handing_over: bool,
    /// Linux: the password prompt giving the capture right is open; its answer comes here.
    granting: Option<std::sync::mpsc::Receiver<Result<(), String>>>,
    /// Start the app again once this one has saved and closed.
    restart_on_exit: bool,
    /// The capture setup offered also installs libpcap.
    setup_pcap: bool,
}

impl Gui {
    pub fn new(app: lg_app::App, own: PathBuf, assets: PathBuf, updates: bool, java_offer: Option<PathBuf>) -> Gui {
        let props = lg_app::properties::Properties::load(&own);
        let start = props.get("sniffer") == Some("T");
        let mut g = Gui {
            app,
            viewed: None,
            web_answers: std::sync::mpsc::channel(),
            own,
            window: lg_ui::window::Window::new(&assets, props),
            feeder: feeder(),
            capture: None,
            bounds: None,
            bounds_changed: None,
            seen_saves: 0,
            seen_player: None,
            seen_matrix: 0,
            seen_at: now_ms(),
            seen_visit: None,
            overlays: Default::default(),
            choosing: None,
            frames: 0,
            net: Default::default(),
            seen_run: None,
            art_for: -1,
            guild_synced: None,
            updater: updates.then(|| lg_net::updater::Updater::new(env!("CARGO_PKG_VERSION"))),
            restarting: None,
            notes: None,
            handing_over: false,
            granting: None,
            restart_on_exit: false,
            setup_pcap: false,
        };
        // the first start's greeting offers the Java app's records, ticked when its folder holds some
        g.window.java_offer =
            java_offer.map(|p| lg_ui::welcome::JavaOffer { take: lg_app::files::holds_data(&p), path: p.display().to_string() });
        g.seen_run = g.app.dps_history.runs.first().map(|r| r.start);
        // Java `GobblerServer.reconnect` on start: the saved server and session
        // (keeping the guild's drop log and caravan read from disk: only what is new is fetched)
        let kept = std::mem::take(&mut g.app.server.guild);
        g.app.server = lg_app::server::Connection::new(&g.window.props, &format!("Loot Gobbler {}", env!("CARGO_PKG_VERSION")));
        g.app.server.guild = kept;
        g.app.server.reconnect();
        g.seen_saves = g.app.amulet_saves.count();
        g.seen_player = g.app.players.active.clone();
        g.seen_matrix = g.app.cooldowns.matrix_fired;
        // a dungeon you were in already when the app started: not entered now
        g.seen_visit = g.app.dungeon_visits.current.as_ref().map(|v| v.start);
        // Java: the startup sound once the window is up
        let sounds = crate::sound::Sounds(&g.window.props);
        sounds.startup(sounds.saved_startup());
        if start {
            g.start();
        }
        g
    }

    fn start(&mut self) {
        match lg_capture::live::start("tcp port 2050") {
            Ok(c) => {
                let names: Vec<String> = c.opened.iter().map(|i| i.name.clone()).collect();
                lg_app::applog::line("sniffer", &format!("capturing on {}", names.join(", ")));
                self.feeder = feeder(); // a new capture starts its streams afresh
                self.capture = Some(c);
            }
            Err(e) => {
                lg_app::applog::err(&format!("{e}"));
                let linux = cfg!(target_os = "linux");
                let line = match e {
                    lg_capture::live::Error::Permission(_) if linux => {
                        self.offer_setup(false);
                        "The sniffer is not allowed to capture yet.".to_string()
                    }
                    lg_capture::live::Error::NoLibrary(_) if linux => {
                        self.offer_setup(true);
                        "The sniffer needs libpcap, which is not installed.".to_string()
                    }
                    e => format!("The sniffer could not start: {e}"),
                };
                let time = self.app.zone.local_date_time(now_ms());
                self.app.chat.system(&line, time.get(11..).unwrap_or(""));
            }
        }
    }

    fn exe() -> PathBuf {
        std::env::current_exe().unwrap_or_else(|_| PathBuf::from("./LootGobbler"))
    }

    /// Linux, capturing not possible yet (Java `LinuxCaptureGUI`): one click asks for the password, installs what is
    /// missing (libpcap, setcap) and gives this program the right; where the app cannot do that, the commands for a
    /// terminal.
    fn offer_setup(&mut self, pcap_missing: bool) {
        if self.granting.is_some() {
            return;
        }
        let plan = crate::capture_setup::Plan::now(pcap_missing);
        let missing = plan.missing();
        let why = if pcap_missing {
            "Loot Gobbler needs libpcap to read the game's network traffic, and the permission to do so."
        } else {
            "Loot Gobbler is not allowed to read network packets yet."
        };
        let ask = if plan.by_itself() {
            let install = if missing.is_empty() {
                String::new()
            } else {
                format!(
                    " It installs {} first ({} packages), then gives the permission.",
                    missing.join(" and "),
                    plan.packages.map_or("", |p| p.name)
                )
            };
            self.setup_pcap = pcap_missing;
            lg_ui::window::Ask::Confirm {
                title: "Allow packet capture".into(),
                text: format!(
                    "{why}\n\nLinux only lets programs do that with a one-time permission. Click GRANT PERMISSION and enter your password.{install} Loot Gobbler then starts again and the sniffer runs.\n\nAfter an update it asks once more. The installed package (rpm) does this by itself."
                ),
                yes: "Grant permission".into(),
                no: "Not now".into(),
                then: Box::new(lg_ui::window::Ask::GrantCapture),
            }
        } else {
            lg_ui::window::Ask::Confirm {
                title: "Allow packet capture".into(),
                text: format!(
                    "{why}\n\nSet it up once in a terminal (the permission again after every update), then start Loot Gobbler again:\n\n{}",
                    plan.manual(&Self::exe())
                ),
                yes: "OK".into(),
                no: String::new(),
                then: Box::new(lg_ui::window::Ask::Nothing),
            }
        };
        self.window.ask(ask);
    }

    /// The password prompt on its own thread (the window goes on drawing); its answer is taken in `granted`.
    fn grant_capture(&mut self) {
        let plan = crate::capture_setup::Plan::now(self.setup_pcap);
        let exe = Self::exe();
        let (tx, rx) = std::sync::mpsc::channel();
        self.granting = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(plan.run(&exe));
        });
    }

    /// The password prompt's answer: granted, the app starts again (with the sniffer on); else how to do it by hand.
    fn granted(&mut self) {
        let Some(rx) = &self.granting else { return };
        let Ok(result) = rx.try_recv() else { return };
        self.granting = None;
        match result {
            Ok(()) => {
                lg_app::applog::line("sniffer", "capture right granted, starting again");
                self.set("sniffer", "T");
                self.window.ask(lg_ui::window::Ask::Confirm {
                    title: "Allow packet capture".into(),
                    text: "Permission granted. Loot Gobbler starts again now.".into(),
                    yes: "OK".into(),
                    no: String::new(),
                    then: Box::new(lg_ui::window::Ask::Restart),
                });
            }
            Err(why) => {
                lg_app::applog::err(&format!("capture right not granted: {why}"));
                let plan = crate::capture_setup::Plan::now(self.setup_pcap);
                let text = format!(
                    "{why}\n\nYou can also set it up in a terminal, then start Loot Gobbler again:\n\n{}",
                    plan.manual(&Self::exe())
                );
                self.message("Packet capture not allowed", &text);
            }
        }
    }

    /// Social > Discord and the Share this bag overlay: a webhook checked, the test loot or your bag posted to every
    /// webhook, each off this thread (what happens is told in `discord_state`).
    fn discord(&mut self, ctx: &egui::Context, d: lg_ui::window::DiscordAsk) {
        use lg_ui::discord_state::{self as ds, Check, Post};
        use lg_ui::window::DiscordAsk;
        let now = now_ms();
        // your own webhooks and the guild's (set by your server's admins)
        let hooks: Vec<String> = lg_app::discord::all_hooks(&self.window.props, &self.app.server.guild_settings.discord_webhooks)
            .into_iter()
            .map(|h| h.url)
            .filter(|u| lg_app::discord::is_webhook_url(u))
            .collect();
        let (card, bag, test) = match d {
            DiscordAsk::Check(url) => {
                ds::set_check(&url, Check::Checking);
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let c = match lg_net::discord::fetch_name(&url) {
                        Ok(name) => Check::Connected(name),
                        Err(e) => Check::Failed(e),
                    };
                    ds::set_check(&url, c);
                    ctx.request_repaint();
                });
                return;
            }
            DiscordAsk::Test => {
                // by turns a bag of four, a single orange one, a single shiny one, a red one and a cyan one, as yours from where you were
                static TURN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
                let n = TURN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let who = self.app.characters.player_name.clone().unwrap_or_default();
                // your last played character's look (its skin, else its class, and its dyes)
                let look = self
                    .app
                    .characters
                    .last_played_char()
                    .map_or((0, 0, 0), |c| (if c.skin > 0 { c.skin } else { c.class_type }, c.tex1, c.tex2));
                let v = &self.app.dungeon_visits;
                let place = v.current.as_ref().or(v.visits.last()).map_or(String::new(), |v| v.dungeon.clone());
                (lg_ui::loot_card::test(self.app.world.data(), now as u64, n, &who, look, &place), 0, true)
            }
            DiscordAsk::Share => {
                // the dungeon's loot so far, else a bag from outside it
                let data = self.app.world.data();
                let (card, key) = match self.app.share_offer(now, ds::sent) {
                    Some(lg_app::discord::ShareOffer::Bag(b)) => (lg_ui::loot_card::of_bag(data, b), b.at),
                    Some(lg_app::discord::ShareOffer::Dungeon(d)) => (lg_ui::loot_card::of_dungeon(data, d), d.key()),
                    None => return,
                };
                if matches!(ds::share(), Post::Sending(k) if k == key) {
                    return;
                }
                (card, key, false)
            }
            DiscordAsk::ShareVisit(start) => {
                let v = &self.app.dungeon_visits;
                let current = v.current.as_ref().is_some_and(|c| c.start == start);
                let Some(visit) = v.current.iter().chain(v.visits.iter()).find(|x| x.start == start) else { return };
                let Some(card) = lg_ui::loot_card::of_visit(&self.app, visit, current) else { return };
                if matches!(ds::share(), Post::Sending(k) if k == start) {
                    return;
                }
                (card, start, false)
            }
        };
        let set = move |p: Post| if test { ds::set_test(p) } else { ds::set_share(p) };
        if hooks.is_empty() {
            set(Post::Failed { bag, at: now, why: "No webhook saved yet (Social > Discord)".into() });
            return;
        }
        let png = lg_ui::loot_card::png(&mut self.window.icons, self.app.world.data(), &self.window.palette, &card);
        let content = if test { String::new() } else { format!("**{}**", card.subtitle) };
        set(Post::Sending(bag));
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let failed = hooks.iter().filter_map(|u| lg_net::discord::post_image(u, &png, "loot.png", &content).err()).next();
            let at = now_ms();
            // what went wrong is logged without the webhook's URL (it holds its secret)
            lg_app::applog::line(
                "discord",
                &failed.as_ref().map_or_else(|| "loot card posted".to_string(), |e| format!("post failed: {e}")),
            );
            set(match failed {
                None => Post::Sent { bag, at },
                Some(why) => Post::Failed { bag, at, why },
            });
            ctx.request_repaint();
        });
    }

    fn set(&mut self, key: &str, value: &str) {
        let logging = [lg_app::applog::ENABLED_KEY, lg_app::applog::DIR_KEY, lg_app::applog::KEEP_KEY].contains(&key);
        if let Err(e) = self.window.props.set(key, value, now_ms(), &self.app.zone) {
            lg_app::applog::err(&format!("cannot save the settings: {e}"));
        }
        if logging {
            lg_app::applog::configure(&self.window.props, &self.own.join("logs"));
        }
    }
}

impl Gui {
    /// Java `JFileChooser`: the system's picker on a thread of its own (the window goes on drawing), starting where
    /// the current choice is; one at a time.
    fn choose(&mut self, key: String, title: String, folder: bool) {
        if self.choosing.is_some() {
            return;
        }
        let current = self.window.props.get(&key).map(PathBuf::from);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut d = rfd::FileDialog::new().set_title(&title);
            let start = current.as_ref().map(|c| if folder { c.clone() } else { c.parent().map(PathBuf::from).unwrap_or_default() });
            if let Some(dir) = start.filter(|d| d.is_dir()) {
                d = d.set_directory(dir);
            }
            let picked = if folder { d.pick_folder() } else { d.add_filter("WAV sound (*.wav)", &["wav"]).pick_file() };
            let _ = tx.send(picked);
        });
        self.choosing = Some((key, rx));
    }

    /// Info > Logs > Export...: the system's save dialog on a thread of its own, then the file copied there.
    /// Java `WhatsNewDialog.showAfterUpdate`, then `WelcomeDialog` and the Newcomer's Guide: if this version is
    /// newer than the one that ran last, its release notes (and those in between) first. The first start ever only
    /// remembers the version (the greeting covers that).
    fn start_greeting(&mut self) {
        let version = env!("CARGO_PKG_VERSION");
        let last = self.window.props.get("lastRunVersion").map(str::to_string).filter(|v| !v.trim().is_empty());
        let used_before = self.window.props.get("welcomeShown") == Some("true");
        self.window.ask(lg_ui::window::Ask::Set("lastRunVersion".into(), version.into()));
        let due = match &last {
            Some(l) => lg_net::updater::compare(version, l) == std::cmp::Ordering::Greater,
            None => used_before,
        };
        if !due || self.updater.is_none() {
            self.window.begin_start(None);
            return;
        }
        let from = last.clone().unwrap_or_else(|| "an older version".into());
        self.window.begin_start(Some(from));
        let (tx, rx) = std::sync::mpsc::channel();
        self.notes = Some(rx);
        std::thread::spawn(move || {
            let got = match &last {
                Some(l) => lg_net::updater::release_notes(l, version, version),
                // an unknown old version: this release's notes
                None => lg_net::updater::release_notes("v0", version, version).map(|all| {
                    all.into_iter().filter(|n| lg_net::updater::compare(&n.version, version) == std::cmp::Ordering::Equal).collect()
                }),
            };
            let _ = tx.send(notes_of(got, "The release notes could not be loaded right now."));
        });
    }

    /// The first start's greeting: the Java app's records wanted from `dir`. If it holds them, the app starts again
    /// with them (`--take-over-java`) and this one closes without writing; else the greeting says so.
    fn take_over_java(&mut self, ctx: &egui::Context, dir: &str) {
        let dir = PathBuf::from(dir);
        if !lg_app::files::holds_data(&dir) {
            self.message(
                "The Java Loot Gobbler's records",
                &format!(
                    "No Loot Gobbler records were found in {}. You can still log in on the Server tab to get your synced records.",
                    dir.display()
                ),
            );
            self.window.begin_start(None);
            return;
        }
        self.set(crate::JAVA_OFFER, "pending");
        let mut args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
        args.push("--take-over-java".into());
        args.push(dir.clone().into_os_string());
        match std::env::current_exe().and_then(|exe| std::process::Command::new(exe).args(&args).spawn()) {
            Ok(_) => {
                lg_app::applog::line("app", &format!("starting again to take over {}", dir.display()));
                self.handing_over = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Err(e) => self.message("The Java Loot Gobbler's records", &format!("Loot Gobbler could not start again: {e}")),
        }
    }

    /// Info > Release Notes: every published release, the latest first; open at once, filled in when GitHub answers.
    fn release_notes(&mut self) {
        self.window.release_notes = Some(lg_ui::welcome::ReleaseNotes { from: None, notes: None });
        let (tx, rx) = std::sync::mpsc::channel();
        self.notes = Some(rx);
        std::thread::spawn(move || {
            let got = lg_net::updater::release_notes("v0", "v999999", env!("CARGO_PKG_VERSION"));
            let _ =
                tx.send(notes_of(got, "The release notes could not be loaded right now. Check your connection, or open them on GitHub."));
        });
    }

    /// A message over the window with its OK.
    fn message(&mut self, title: &str, text: &str) {
        self.window.ask(lg_ui::window::Ask::Confirm {
            title: title.into(),
            text: text.into(),
            yes: "OK".into(),
            no: String::new(),
            then: Box::new(lg_ui::window::Ask::Nothing),
        });
    }

    /// The update button as the updater stands (Java `UpdateButton.show`); a check's answer for About; the restart
    /// into a new version.
    fn updates(&mut self, ctx: &egui::Context) {
        use lg_net::updater::State;
        use lg_ui::shell::UpdateLook;
        let Some(u) = self.updater.clone() else { return };
        let (state, progress) = (u.state(), u.progress());
        let shell = &mut self.window.shell;
        shell.update_text = match state {
            State::Checking => "CHECKING...".into(),
            State::UpToDate => "UP TO DATE".into(),
            State::Available => "UPDATE AVAILABLE".into(),
            State::Downloading => format!("DOWNLOADING {}%", (progress * 100.0) as i64),
            State::Restarting => "RESTARTING...".into(),
            State::Failed => "UPDATE FAILED".into(),
            State::Idle => "CHECK UPDATES".into(),
        };
        shell.update_look = match state {
            State::Checking | State::Restarting => UpdateLook::Busy,
            State::Available => UpdateLook::Available,
            State::Downloading => UpdateLook::Downloading,
            _ => UpdateLook::Normal,
        };
        shell.update_progress = progress as f32;
        shell.update_tip = u.message();
        if matches!(state, State::Checking | State::Downloading) {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
        if let Some(answer) = u.take_answer() {
            self.message("Check for updates", &answer);
        }
        // the new version runs: close (all that saves on closing still runs), after RESTARTING showed a moment
        if state == State::Restarting {
            let since = *self.restarting.get_or_insert_with(std::time::Instant::now);
            if since.elapsed() >= std::time::Duration::from_millis(800) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            }
        }
    }

    fn export_log(&mut self, path: String) {
        let from = PathBuf::from(path);
        std::thread::spawn(move || {
            let name = from.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if let Some(to) = rfd::FileDialog::new().set_file_name(&name).save_file()
                && let Err(e) = std::fs::copy(&from, &to)
            {
                lg_app::applog::err(&format!("Could not export: {e}"));
            }
        });
    }

    /// The picker's answer, once it came: an item sound's WAV (played; one that cannot be played is refused), or
    /// the log folder.
    fn chosen(&mut self) {
        let Some((key, rx)) = &self.choosing else { return };
        let picked = match rx.try_recv() {
            Ok(p) => p,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(_) => None,
        };
        let key = key.clone();
        self.choosing = None;
        let Some(path) = picked else { return };
        let path = std::path::absolute(&path).unwrap_or(path);
        if key == lg_ui::window::JAVA_FOLDER_PICK {
            if let Some(o) = self.window.java_offer.as_mut() {
                o.path = path.display().to_string();
                o.take = true;
            }
            return;
        }
        if key == "logDir" {
            self.set(&key, &path.display().to_string());
            return;
        }
        if std::fs::read(&path).ok().and_then(|b| crate::sound::decode(&b)).is_some() {
            self.set(&key, &path.display().to_string());
            crate::sound::Sounds(&self.window.props).item(&key);
        } else {
            self.window.ask(lg_ui::window::Ask::Confirm {
                title: "Item Sounds".into(),
                text: "This file cannot be played. Please choose a WAV file.".into(),
                yes: "OK".into(),
                no: String::new(),
                then: Box::new(lg_ui::window::Ask::Nothing),
            });
        }
    }

    /// What should sound since the last frame: the app's bags, chat and trade requests, and the item sounds Java's
    /// timers play (an amulet save and its recharge, the matrix firing, a cooldown running out).
    fn sounds(&mut self) {
        let now = now_ms();
        let s = crate::sound::Sounds(&self.window.props);
        for h in std::mem::take(&mut self.app.heard) {
            match h {
                lg_app::Heard::Bag { object_type, items, enchants, shown } => {
                    if shown {
                        s.bag_contents(self.app.world.data(), &items, &enchants);
                    }
                    s.bag(object_type);
                }
                lg_app::Heard::Object(t) => s.object(self.app.world.data(), t),
                lg_app::Heard::Chat { channel, from_me, text } => s.chat(channel, from_me, &text),
                lg_app::Heard::Trade => s.trade(),
            }
        }
        // a dungeon entered with the modifiers of the visits of it before: "oh ooh" and the alert
        let entered = self.app.dungeon_visits.current.as_ref().map(|v| v.start);
        if entered != self.seen_visit {
            self.seen_visit = entered;
            if let Some(v) = &self.app.dungeon_visits.current
                && let Some(d) =
                    lg_app::suspects::dupe_on_entry(&self.app.dungeon_visits.visits, v, &self.app.world.data().dungeons.event_modifiers)
                && d.in_a_row >= lg_app::suspects::ALERT_ROW
            {
                lg_app::applog::line("dupes", &format!("{} entered with the modifiers of the {} before", v.dungeon, d.in_a_row - 1));
                s.dupe_alert();
                self.window.dupe_alert = Some(lg_ui::window::DupeAlert {
                    dungeon: v.dungeon.clone(),
                    modifiers: v.modifiers.clone(),
                    in_a_row: d.in_a_row,
                    test: false,
                });
            }
        }
        let saves = self.app.amulet_saves.count();
        // another account's records loaded (or back to yours): their saves are old, not new ones
        let player = self.app.players.active.clone();
        if player == self.seen_player && saves > self.seen_saves {
            s.item("amuletSoundFile");
        }
        self.seen_player = player;
        self.seen_saves = saves;
        let last = self.app.amulet_saves.saves.iter().rev().find(|x| !x.removed).map_or(0, |x| x.t);
        let ready = last + lg_app::amulet_saves::RECHARGE_MS;
        if last > 0 && self.seen_at < ready && ready <= now {
            s.item("amuletReadySoundFile");
        }
        if self.app.cooldowns.matrix_fired > self.seen_matrix {
            s.item("matrixBreakSoundFile");
        }
        self.seen_matrix = self.app.cooldowns.matrix_fired;
        for (sound, r) in &self.app.cooldowns.running {
            let end = r.start + r.duration_ms;
            let key = match sound {
                lg_app::item_cooldowns::Sound::Refinery => Some("refinerySoundFile"),
                lg_app::item_cooldowns::Sound::Alien => Some("alienSoundFile"),
                lg_app::item_cooldowns::Sound::Matrix => Some("matrixSoundFile"),
                // the pick, every 10 s: no sound
                lg_app::item_cooldowns::Sound::Pick => None,
            };
            if let Some(key) = key
                && self.seen_at < end
                && end <= now
            {
                s.item(key);
            }
        }
        self.seen_at = now;
    }

    /// The server and the sync, once a frame: the local changes noted (before the files are written, which
    /// clears what changed), the answers that came handed on, the run that is due started, the calls made.
    fn server(&mut self, ctx: &egui::Context) {
        let now = now_ms();
        let mut sync = std::mem::take(&mut self.app.sync);
        let (changed, soon) = self.app.sync_changes();
        for k in changed {
            sync.local_changed(k, now);
        }
        if soon {
            sync.upload_soon(now);
        }
        self.app.server.tick();
        self.app.server.drop_log_tick(now);
        self.app.server.reports_tick(now);
        self.app.server.sightings_tick(&self.app.dps_history.runs);
        // a dungeon's loot posted: kept as shared, so a restart does not offer it again
        if let Some(d) = self.app.dungeon_loot.iter_mut().rev().find(|d| !d.shared && lg_ui::discord_state::sent(d.key())) {
            d.shared = true;
            self.app.dungeon_loot_dirty = true;
        }
        if let Some(defs) = &self.app.missions.defs {
            self.app.server.seasons_tick(defs, now);
        }
        // the season running: your caravan's look is that season's
        if let Some(season) = self.app.server.guild.season_key() {
            self.app.profile.set_season(&season, now);
        }
        self.app.server.watch(now);
        self.app.server.mates_tick(now);
        // gUPE trades: checked against the partner's report; the verdicts go into the runs
        let checking = self.app.upe.checking();
        self.app.server.gupe_tick(&checking, now);
        for (char_id, at, ok, why) in std::mem::take(&mut self.app.server.gupe.verdicts) {
            self.app.upe_trade_checked(char_id, at, ok, why, now);
        }
        let answers: Vec<_> = self.net.rx.try_iter().collect();
        for d in answers {
            if let Some(d) = self.app.server.done(d) {
                let (url, token, ign) = self.link();
                let owner = self.window.props.get(lg_app::sync::KEY_OWNER).map(str::to_string);
                let link = lg_app::sync::Link { url: &url, token: &token, ign: &ign, owner: owner.as_deref() };
                if let Some(job) = sync.done(&mut self.app, &link, d, now) {
                    self.app.server.jobs.push(job);
                }
            }
        }
        sync.account(&self.app.server.account());
        // your drops onto your wagon; your collection on the server: the caravan again (when shown)
        let me = self.app.server.user.as_ref().filter(|_| !self.app.players.other()).map(|u| (u.id, u.ign.clone()));
        for (item, find) in std::mem::take(&mut self.app.collection.drops) {
            if let Some((id, ign)) = &me {
                self.app.server.guild.dropped(item, &find, *id, ign);
            }
        }
        if sync.uploaded.contains(&"collection") {
            self.app.server.guild.caravan_stale = true;
            // and the drop log fetches them
            self.app.server.guild.log.soon();
        }
        // you switched guilds and your profile told the server: everything guild-wide asked again, of the new one
        if sync.uploaded.contains(&"profile") {
            let now_guild = self.app.profile.guild.trim().to_lowercase();
            if self.guild_synced.as_ref().is_some_and(|g| *g != now_guild) {
                self.app.server.guild_changed();
            }
            self.guild_synced = Some(now_guild);
        }
        if sync.uploaded.contains(&"collection") || sync.uploaded.contains(&"dps_history") {
            self.app.server.profile_guild.stale = true; // your run or drops reached the server
        }
        // a run of yours ended: the quest map may move on; your run on the server: what it made of it
        // the battle passes' pictures not there yet: downloaded
        if self.app.missions.fetched != self.art_for {
            self.art_for = self.app.missions.fetched;
            if let Some(defs) = &self.app.missions.defs {
                lg_net::season_art(&self.own, defs);
            }
        }
        let latest = self.app.dps_history.runs.first().map(|r| r.start);
        if latest != self.seen_run {
            self.seen_run = latest;
            if let (Some((id, ign)), Some(run)) = (&me, self.app.dps_history.runs.first()) {
                let run = run.clone();
                self.app.server.guild.cleared(&run, *id, ign, now);
            }
        }
        if sync.uploaded.contains(&"dps_history") {
            if let Some(pc) = &mut self.app.server.guild.pending {
                pc.uploaded = true;
            }
            self.app.server.guild.maps_stale = true;
        }
        sync.uploaded.clear();
        for (k, v) in std::mem::take(&mut sync.props) {
            self.set(&k, &v);
        }
        let (url, token, ign) = self.link();
        let owner = self.window.props.get(lg_app::sync::KEY_OWNER).map(str::to_string);
        let link = lg_app::sync::Link { url: &url, token: &token, ign: &ign, owner: owner.as_deref() };
        if !self.app.players.other()
            && let Some(job) = sync.tick(&mut self.app, &link, now)
        {
            self.app.server.jobs.push(job);
        }
        for (k, v) in std::mem::take(&mut sync.props).into_iter().chain(std::mem::take(&mut self.app.server.props)) {
            self.set(&k, &v);
        }
        self.app.sync = sync;
        // a reset code is shown once, and copied (Java `resetPasswordFor`)
        if let Some(rc) = self.app.server.moderation.reset_code.take() {
            ctx.copy_text(rc.code.clone());
            let until = {
                const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
                let (y, m, d, h, mi, _) = self.app.zone.fields(rc.expires_at);
                format!("{d} {} {y}, {h:02}:{mi:02}", MONTHS[(m - 1) as usize])
            };
            self.window.ask(lg_ui::window::Ask::Confirm {
                title: "Password reset code".into(),
                text: format!(
                    "Reset code for {} (copied):\n{}\n\nPass it on to {} privately. In Loot Gobbler they choose \"Forgot password?\"\nand enter their IGN, this code and a new password. Works once, until {until}.\nIt is shown only now. A new code replaces this one.",
                    rc.ign, rc.code, rc.ign
                ),
                yes: "OK".into(),
                no: String::new(),
                then: Box::new(lg_ui::window::Ask::Nothing),
            });
        }
        for job in std::mem::take(&mut self.app.server.jobs) {
            self.net.run(job, Some(ctx));
        }
        // a scheduled upload wakes the window
        ctx.request_repaint_after(std::time::Duration::from_secs(1));
    }

    /// The Server tab's buttons.
    fn server_ask(&mut self, s: lg_ui::window::ServerAsk) {
        use lg_ui::window::ServerAsk as S;
        let server = &mut self.app.server;
        match s {
            S::Connect(a) => {
                server.connection_feedback.clear();
                server.test = None;
                server.connect(&a);
            }
            S::Test(a) => server.test_connection(&a),
            S::Forget => server.disconnect(),
            S::Login(ign, pw) => server.login(&ign, &pw),
            S::Register(pw, token) => {
                let known = self.app.characters.player_name.clone();
                self.app.server.register(known.as_deref(), &pw, &token);
            }
            S::Redeem(t) => server.redeem(&t),
            S::Logout => server.logout(),
            S::SyncNow => self.app.sync.sync_now(),
            S::Forgot { ign, code, password, again } => server.forgot_password(&ign, &code, &password, &again),
            S::Change { with_code, proof, password, again } => server.change_password(with_code, &proof, &password, &again),
            S::OpenForgot(_) | S::OpenChange => {} // the window opens these
            S::RefreshModeration => server.refresh_moderation(),
            S::GuildRefresh => server.guild_refresh(),
            S::MarkRead => server.unread = false,
            S::RunLooks(d, start, dur) => server.run_looks(&d, start, dur),
            S::RetryLooks(key) => server.retry_looks(&key),
            S::CaravanLoad => server.caravan_load(),
            S::AnimalLoad => server.animal_load(),
            S::AnimalVote(k) => server.animal_vote(k),
            S::ReportCheater { ign, reason, dungeon } => server.report_cheater(&ign, &reason, &dungeon),
            S::WithdrawReport(ign) => server.withdraw_report(&ign),
            S::TogetherLoad(most) => server.together_load(most),
            S::DailyLoad(days, tz) => server.daily_load(days, tz),
            S::ClearReports(ign) => server.clear_reports(&ign),
            S::MapsLoad => server.maps_load(),
            S::ProfileGuildLoad => server.profile_guild_load(),
            S::OpenMember(id) => server.open_member(id),
            S::Accept(id, ign) => server.accept(id, &ign),
            S::Deny(id, ign) => server.deny(id, &ign),
            S::Demote(id, ign, role) => server.set_role(id, &ign, &role),
            S::ResetCode(id) => server.reset_code_for(id),
            S::Remove(id, ign) => server.remove(id, &ign),
            S::CreateToken(note, hours) => server.create_token(&note, hours),
            S::TokenCopied => server.moderation.tokens_feedback = "Token copied.".into(),
            S::RevokeToken(id) => server.revoke_token(id),
            S::SaveScoring(f, d, r) => server.save_scoring(lg_app::server::ScoreWeights { feed_power: f, difficulty: d, rarity: r }),
            S::SaveGuild(b) => server.save_guild(b),
            S::SaveGuildHooks(h) => server.save_guild_hooks(&h),
            S::Feedback(0, t) => server.moderation.scoring_feedback = t,
            S::Feedback(2, t) => server.moderation.hooks_feedback = t,
            S::Feedback(_, t) => server.moderation.guild_feedback = t,
            S::Adopt => {
                let ign = server.user.as_ref().map(|u| u.ign.clone());
                if let Some(ign) = ign {
                    self.app.sync.adopt(&ign);
                }
            }
        }
    }

    /// Java `ServerSync.flush(5_000)` on closing: the changes not uploaded yet go up now, waiting at most 5 s.
    fn flush(&mut self) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let now = now_ms();
        let mut sync = std::mem::take(&mut self.app.sync);
        let (changed, _) = self.app.sync_changes();
        for k in changed {
            sync.local_changed(k, now);
        }
        let (url, token, ign) = self.link();
        let owner = self.window.props.get(lg_app::sync::KEY_OWNER).map(str::to_string);
        let link = lg_app::sync::Link { url: &url, token: &token, ign: &ign, owner: owner.as_deref() };
        // a run already waiting for the server goes on; else the upload starts
        let mut job = if sync.busy() { None } else { sync.flush(&mut self.app, &link, now) };
        loop {
            if let Some(j) = job.take() {
                self.net.run(j, None);
            } else if !sync.busy() {
                break;
            }
            let Some(left) = deadline.checked_duration_since(std::time::Instant::now()) else {
                lg_app::applog::err("upload on closing did not finish");
                break;
            };
            match self.net.rx.recv_timeout(left) {
                Ok(d) => {
                    if let Some(d) = self.app.server.done(d) {
                        job = sync.done(&mut self.app, &link, d, now_ms());
                    }
                }
                Err(_) => {
                    lg_app::applog::err("upload on closing did not finish");
                    break;
                }
            }
        }
        self.app.sync = sync;
    }

    fn link(&self) -> (String, String, String) {
        let s = &self.app.server;
        (s.url.clone(), s.token.clone(), s.user.as_ref().map_or(String::new(), |u| u.ign.clone()))
    }

    /// Java `WindowMemory.save`: maximized or not, and the normal bounds, once the window rests.
    fn remember_bounds(&mut self, ctx: &egui::Context) {
        let (rect, maximized, minimized) = ctx.input(|i| {
            let v = i.viewport();
            (v.outer_rect, v.maximized.unwrap_or(false), v.minimized.unwrap_or(false))
        });
        let Some(r) = rect else { return };
        let now = (format!("{},{},{},{}", r.left().round(), r.top().round(), r.width().round(), r.height().round()), maximized);
        if minimized {
            return;
        }
        match &self.bounds {
            None => self.bounds = Some(now),
            Some(b) if *b != now => {
                self.bounds = Some(now);
                self.bounds_changed = Some(std::time::Instant::now());
            }
            _ => {}
        }
        if self.bounds_changed.is_some_and(|t| t.elapsed().as_millis() >= 600)
            && let Some((b, max)) = self.bounds.clone()
        {
            self.bounds_changed = None;
            self.set("windowMaximized", if max { "true" } else { "false" });
            if !max {
                self.set("windowBounds", &b);
            }
        }
    }
}

impl Gui {
    /// The records the window shows: another account's when one is viewed, else the live ones.
    fn shown_mut(&mut self) -> &mut lg_app::App {
        self.viewed.as_mut().unwrap_or(&mut self.app)
    }

    /// The viewed account's records written (what was changed in them while shown).
    fn save_viewed(&mut self) {
        if let Some(v) = &mut self.viewed
            && let Err(e) = v.save_changed(&self.own)
        {
            lg_app::applog::err(&format!("cannot save {}'s records: {e}", v.account()));
        }
    }

    /// The account bar's pick: that account's records shown (the one played: the live records again).
    fn view_account(&mut self, name: &str) {
        self.save_viewed();
        self.viewed = None;
        if name.trim().eq_ignore_ascii_case(self.app.account().trim()) {
            lg_app::applog::line("app", &format!("showing the account played again: {name}"));
            return;
        }
        self.viewed = self.app.view_of(name, now_ms());
        lg_app::applog::line("app", &format!("viewing {name}'s records; the sniffer keeps recording {}", self.app.account()));
    }
}

impl eframe::App for Gui {
    /// Closing: the sync's last upload, then the files.
    fn on_exit(&mut self) {
        if self.handing_over {
            lg_app::applog::line("app", "Closing: the app started again with the Java app's records");
            return;
        }
        self.flush();
        lg_app::applog::line("app", "Closing");
        if let Err(e) = self.app.save_changed(&self.own) {
            lg_app::applog::err(&format!("cannot save into {}: {e}", self.own.display()));
        }
        self.save_viewed();
        if self.restart_on_exit {
            let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
            if let Err(e) = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).args(&args).spawn()) {
                lg_app::applog::err(&format!("cannot start again: {e}"));
            }
        }
    }

    /// The mouse wheel scrolls as in the Java app (see `widgets::java_wheel`).
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        lg_ui::widgets::java_wheel(raw_input);
    }

    /// The main window's ground: whole (its window can be see-through, for the overlays'; theirs clear see-through).
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.panel_fill.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // a slow frame is written to the log with what took the time (to find where the window lags)
        let t0 = std::time::Instant::now();
        let mut packets = 0usize;
        // what was captured since the last frame
        if let Some(c) = &self.capture {
            let frames: Vec<_> = c.frames.try_iter().take(5000).collect();
            packets = frames.len();
            for f in frames {
                self.feeder.frame(&mut self.app, &self.own, f.link_type, (f.micros / 1000) as i64, &f.data);
            }
        }
        // the game's web API: asked on threads of their own (a slow answer froze the window), taken in as they come
        for (token, job) in std::mem::take(&mut self.app.web_jobs) {
            let tx = self.web_answers.0.clone();
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                let answers = lg_net::run_job(&token, &job);
                let _ = tx.send((job, answers));
                ctx.request_repaint();
            });
        }
        while let Ok((job, answers)) = self.web_answers.1.try_recv() {
            if let Some(line) = self.app.web_answered(&job, answers, now_ms()) {
                self.window.characters.refresh_status = line;
            }
        }
        self.window.shell.sniffing = self.capture.is_some();
        // the account viewed is now the one played: its records are the live ones again
        if self.viewed.as_ref().is_some_and(|v| v.players.active == self.app.players.active) {
            self.save_viewed();
            self.viewed = None;
        }
        self.window.account.live = self.app.account();
        self.window.shell.playing = if let Some(v) = &self.viewed {
            let name = v.account();
            Some((
                format!("VIEWING {}", name.to_uppercase()),
                format!("{name}'s records are shown; the sniffer keeps recording {}", self.app.account()),
            ))
        } else if self.app.env.testing() {
            Some(("TESTING SERVER".into(), "On the testing game: nothing is tracked there".into()))
        } else {
            self.app.players.active.as_ref().map(|n| {
                (
                    format!("PLAYING AS {}", n.to_uppercase()),
                    format!(
                        "Not {}: {n}'s records are kept apart (in players/{n}), and not synced or shown to the guild",
                        self.app.players.main
                    ),
                )
            })
        };
        self.updates(ui.ctx());
        let ids = ["dungeon", "mana", "dps", "buffs"];
        let on_key = |id: &str| lg_ui::overlay_page::key_of(id, "On");
        self.window.shell.overlays_on = ids.iter().any(|id| self.window.props.get(&on_key(id)) == Some("true"));
        // minimized or covered, the window still runs while the sniffer listens or an overlay is up: the packets are
        // taken in as they come (else they pile up and are all worked through at once when it shows again, the
        // window frozen meanwhile), sounds play, the overlays (windows of their own) follow, the records are saved
        if self.capture.is_some() || self.window.shell.overlays_on {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
        }
        let t_packets = t0.elapsed();
        self.sounds();
        self.chosen();
        self.granted();
        if self.granting.is_some() {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
        let t1 = std::time::Instant::now();
        self.server(ui.ctx());
        let t_server = t1.elapsed();
        // what the views asked for last frame is done before this one is drawn
        let t1 = std::time::Instant::now();
        if !self.handing_over
            && let Err(e) = self.app.save_changed(&self.own)
        {
            lg_app::applog::err(&format!("cannot save into {}: {e}", self.own.display()));
        }
        if !self.handing_over {
            self.save_viewed();
        }
        let t_save = t1.elapsed();
        let t1 = std::time::Instant::now();
        let mut all = ui.new_child(egui::UiBuilder::new().max_rect(ui.ctx().content_rect()));
        self.window.show(&mut all, self.viewed.as_ref().unwrap_or(&self.app), now_ms());
        let t_view = t1.elapsed();
        // the Server tab took these in
        self.app.server.clear_password = false;
        self.app.server.clear_register_token = false;
        self.app.server.clear_redeem = false;
        self.app.server.moderation.clear_note = false;
        let mut asks = Vec::new();
        let t1 = std::time::Instant::now();
        self.overlays.show(ui.ctx(), &mut self.window.icons, &self.app, &self.window.props, now_ms(), &mut asks);
        let t_overlays = t1.elapsed();
        let total = t0.elapsed();
        if total.as_millis() >= 80 {
            let ms = |d: std::time::Duration| d.as_millis();
            lg_app::applog::line(
                "slow",
                &format!(
                    "frame {} ms: packets {} ({packets}), server {}, save {}, view {} ({}), overlays {}",
                    ms(total),
                    ms(t_packets),
                    ms(t_server),
                    ms(t_save),
                    ms(t_view),
                    self.window.shown(),
                    ms(t_overlays)
                ),
            );
        }
        for a in asks {
            self.window.ask(a);
        }
        for ask in self.window.take_asks() {
            match ask {
                lg_ui::window::Ask::Set(k, v) => self.set(&k, &v),
                lg_ui::window::Ask::Discord(d) => self.discord(ui.ctx(), d),
                lg_ui::window::Ask::ClearChat => self.app.chat.clear(),
                // what changes records: those shown (another account's, when one is viewed)
                lg_ui::window::Ask::HideVisit(start) => self.shown_mut().dungeon_visits.remove(start),
                lg_ui::window::Ask::ClearVisits => self.shown_mut().dungeon_visits.clear(),
                lg_ui::window::Ask::HideRun(start) => self.shown_mut().dps_history.remove(start),
                lg_ui::window::Ask::ClearRuns => self.shown_mut().dps_history.clear(),
                lg_ui::window::Ask::ClearCollection => self.shown_mut().collection.clear(),
                lg_ui::window::Ask::ToggleChar(id, favorite) => self.shown_mut().characters.toggle(id, favorite, now_ms()),
                lg_ui::window::Ask::BalloonColour(c) => self.shown_mut().profile.set_balloon(c, now_ms()),
                lg_ui::window::Ask::BalloonTether(s) => self.shown_mut().profile.set_tether(s, now_ms()),
                lg_ui::window::Ask::WagonPaint(k) => self.shown_mut().profile.set_paint(k, now_ms()),
                lg_ui::window::Ask::WagonWheels(k) => self.shown_mut().profile.set_wheels(k, now_ms()),
                lg_ui::window::Ask::UpeMark { char_id, on, mode, no_pet } => {
                    self.shown_mut().upe_mark(char_id, on, mode.as_deref(), no_pet)
                }
                lg_ui::window::Ask::UpeMode(char_id, mode) => self.shown_mut().upe_mode(char_id, &mode),
                lg_ui::window::Ask::UpeNoPet(char_id, no_pet) => self.shown_mut().upe_no_pet(char_id, no_pet),
                lg_ui::window::Ask::ViewAccount(name) => self.view_account(&name),
                lg_ui::window::Ask::Choose { key, title, folder } => self.choose(key, title, folder),
                lg_ui::window::Ask::Server(s) => self.server_ask(s),
                lg_ui::window::Ask::ExportLog(path) => self.export_log(path),
                lg_ui::window::Ask::CheckUpdates => match &self.updater {
                    Some(u) => {
                        if let Some(page) = u.clicked()
                            && let Err(e) = lg_ui::info::open_url(&page)
                        {
                            lg_app::applog::err(&format!("cannot open {page}: {e}"));
                        }
                    }
                    None => self.message("Check for updates", "Updates are not checked with --offline."),
                },
                lg_ui::window::Ask::ReleaseNotes => self.release_notes(),
                lg_ui::window::Ask::TakeOverJava(dir) => self.take_over_java(&ui.ctx().clone(), &dir),
                lg_ui::window::Ask::GrantCapture => self.grant_capture(),
                lg_ui::window::Ask::Restart => {
                    self.restart_on_exit = true;
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
                lg_ui::window::Ask::OpenUrl(url) => {
                    let url = if url.is_empty() { lg_net::updater::releases_page() } else { url };
                    if let Err(e) = lg_ui::info::open_url(&url) {
                        lg_app::applog::err(&format!("cannot open {url}: {e}"));
                    }
                }
                lg_ui::window::Ask::CheckUpdatesAbout => match &self.updater {
                    Some(u) => u.check_and_answer(),
                    None => self.message("Check for updates", "Updates are not checked with --offline."),
                },
                lg_ui::window::Ask::RefreshMissions => self.app.refresh_missions(now_ms()),
                lg_ui::window::Ask::RefreshCharacters => {
                    let status = self.app.refresh_characters(self.capture.is_some(), now_ms());
                    self.window.characters.refresh_status = status;
                }
                lg_ui::window::Ask::Confirm { .. } | lg_ui::window::Ask::Nothing | lg_ui::window::Ask::OpenDialog(_) => {}
                lg_ui::window::Ask::Play(what) => {
                    let s = crate::sound::Sounds(&self.window.props);
                    match what.split_once(':') {
                        Some(("item", key)) => s.item(key),
                        Some(("startup", id)) => s.startup(id),
                        Some(("dupe", _)) => s.dupe_alert(),
                        Some(("ping", key)) => s.ping(match key {
                            "pingSound.enchant" => crate::sound::Ping::Enchant,
                            "pingSound.dungeon" => crate::sound::Ping::Dungeon,
                            "pingSound.item" => crate::sound::Ping::Item,
                            _ => crate::sound::Ping::Entity,
                        }),
                        _ => s.play(&what),
                    }
                }
            }
        }
        // Java `Overlay.toggleAll`: hide those on (and remember which), or show those again (the dungeon one if none)
        if self.window.shell.clicked_overlay {
            let ids = ["dungeon", "mana", "dps", "buffs", "share"];
            let on_key = |id: &str| lg_ui::overlay_page::key_of(id, "On");
            let on: Vec<&str> = ids.iter().copied().filter(|id| self.window.props.get(&on_key(id)) == Some("true")).collect();
            if !on.is_empty() {
                for id in &on {
                    self.set(&on_key(id), "false");
                }
                self.set("overlayLast", &on.join(","));
            } else {
                let last = self.window.props.get("overlayLast").unwrap_or("").to_string();
                let again: Vec<&str> = ids.iter().copied().filter(|id| format!(",{last},").contains(&format!(",{id},"))).collect();
                if again.is_empty() {
                    self.set(&on_key("dungeon"), "true");
                }
                for id in again {
                    self.set(&on_key(id), "true");
                }
            }
        }
        if self.window.shell.clicked_sniffer {
            if let Some(mut c) = self.capture.take() {
                c.stop();
                self.set("sniffer", "F");
            } else {
                self.start();
                if self.capture.is_some() {
                    self.set("sniffer", "T");
                }
            }
        }
        self.remember_bounds(ui.ctx());
        // the test hook: LG_TRY=card:<charId> or LG_TRY=grid presses that "Copy as image" after start-up
        self.frames += 1;
        if self.frames == 2
            && let Some(u) = &self.updater
        {
            // Java `Updater.start`: first check a few seconds after start, then every hour
            u.start();
        }
        if self.frames == 2 {
            self.start_greeting();
        }
        // release notes that came in
        if let Some(rx) = &self.notes
            && let Ok(got) = rx.try_recv()
        {
            if let Some(n) = &mut self.window.release_notes {
                n.notes = Some(got);
            }
            self.notes = None;
        }
        // LG_TRY=guide-next:<step>: the guide at that step, then Next pressed
        if let Ok(t) = std::env::var("LG_TRY")
            && let Some(n) = t.strip_prefix("guide-next:").and_then(|n| n.parse::<usize>().ok())
        {
            match self.frames {
                30 => self.window.guide.start_at(n),
                90 => self.window.guide.next(),
                _ => {}
            }
        }
        if self.frames == 60 && std::env::var("LG_TRY").is_ok_and(|t| t == "bell") {
            self.window.shell.bell_open = true;
        }
        if self.frames == 32 && std::env::var("LG_TRY").is_ok_and(|t| t == "hide-run-close") {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.frames == 30
            && let Ok(t) = std::env::var("LG_TRY")
        {
            match t.strip_prefix("card:").and_then(|i| i.parse::<i32>().ok()) {
                Some(id) => {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("lg-copy-card"), id));
                }
                None if t.starts_with("open:") => self.window.open(&t[5..]),
                None if t == "wizard" => {
                    self.window.open("Game Modes");
                    self.window.game_modes.wizard = Some(lg_ui::game_mode_wizard::Wizard::new());
                }
                None if t.starts_with("guide:") => self.window.guide.start_at(t[6..].parse().unwrap_or(0)),
                None if t.starts_with("info:") => {
                    let mut asks = Vec::new();
                    self.window.info.open(&t[5..], &mut asks);
                    for a in asks {
                        self.window.ask(a);
                    }
                }
                None if t.starts_with("visit:") => {
                    self.window.open("Battles");
                    self.window.battles.selected = t[6..].parse().unwrap_or(-1);
                    self.window.battles.reveal = true;
                }
                None if t.starts_with("member:") => {
                    self.window.open("Guild:Member");
                    self.app.server.open_member(t[7..].parse().unwrap_or(0));
                }
                // the upload on closing: a run hidden, then the window closed before the upload that would follow
                None if t == "hide-run-close" => {
                    if let Some(start) = self.app.dps_history.runs.iter().find(|r| !r.hidden).map(|r| r.start) {
                        self.app.dps_history.remove(start);
                        lg_app::applog::line("app", &format!("hid the run of {start}"));
                    }
                }
                None if t == "grid" => {
                    self.window.open("Inventory");
                    self.window.inventory.copy_image_now();
                }
                None => {}
            }
        }
        // the clocks and the live views move on; packets come in between
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(200));
    }
}

/// The updater's notes for the release notes window, or the words for when they could not be loaded.
fn notes_of(got: Result<Vec<lg_net::updater::Notes>, String>, failed: &str) -> Result<Vec<lg_ui::welcome::Note>, String> {
    got.map(|v| v.into_iter().map(|n| lg_ui::welcome::Note { version: n.version, published: n.published, body: n.body }).collect())
        .map_err(|_| failed.to_string())
}
