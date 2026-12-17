//! The whole window (Java: `TomatoGUI`): the frame around the views, every tab's view with its state, the
//! settings it shows, the icons. Shown by the app each frame, and by `ui-shot` for pictures.

use crate::icons::Icons;
use crate::{battles, characters, game_modes, guild, inventory, profile, shell, social, theme};
use lg_app::properties::Properties;
use std::path::Path;

/// What the duplicated dungeon alert shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DupeAlert {
    pub dungeon: String,
    /// The modifiers (mods.xml ids).
    pub modifiers: Vec<String>,
    /// How many visits of it in a row have them, this one included.
    pub in_a_row: usize,
    /// A test (the What's New tour's): with the loudness slider, over the window without blocking it.
    pub test: bool,
}

/// What a view asks the app to do (the views only read the records and the settings).
#[derive(Debug, Clone, PartialEq)]
pub enum Ask {
    /// Save a setting.
    Set(String, String),
    /// Empty the chat log.
    ClearChat,
    /// Mark a finished dungeon visit (by its start) removed.
    HideVisit(i64),
    /// Every dungeon visit gone.
    ClearVisits,
    /// Mark a saved run (by its start) removed.
    HideRun(i64),
    /// Every saved run gone.
    ClearRuns,
    /// The whole collection history gone.
    ClearCollection,
    /// A character's favourite (true) or dead (false) mark switched by hand.
    ToggleChar(i32, bool),
    /// Your loot caravan balloon's colour picked (0-8).
    BalloonColour(i32),
    /// How your balloon is tied to your wagon, picked (0-4).
    BalloonTether(i32),
    /// Your wagon's paint picked (0-5).
    WagonPaint(i32),
    /// Your wagon's wheels picked (0-3).
    WagonWheels(i32),
    /// Nothing (what a message's button asks).
    Nothing,
    /// Play a sound: a bundled file ("pm.wav"), "item:<setting key>" or "startup:<id>" (Settings' previews).
    Play(String),
    /// Game Modes: start (with the mode and no-pet choice) or end a character's run.
    UpeMark { char_id: i32, on: bool, mode: Option<String>, no_pet: Option<bool> },
    /// Game Modes: a run's mode changed (its guild version on or off).
    UpeMode(i32, String),
    /// Game Modes: playing without a pet on or off.
    UpeNoPet(i32, bool),
    /// Settings > Ping Lists: the editor (0 chat, 1 item, 2 enchant, 3 entity, 4 dungeon pings, 5 ping sounds).
    OpenDialog(usize),
    /// A file (a WAV for an item sound) or a folder (the logs') picked for a setting, with the dialog's title.
    Choose { key: String, title: String, folder: bool },
    /// Ask first (Java `JOptionPane.showConfirmDialog`): title, text, the yes and no buttons; yes asks `then`. With
    /// `no` empty it is a message (`showMessageDialog`): one button, nothing asked.
    Confirm { title: String, text: String, yes: String, no: String, then: Box<Ask> },
    /// The Server tab: something for the server or the sync.
    Server(ServerAsk),
    /// Characters: REFRESH (the whole character list from the game servers).
    RefreshCharacters,
    /// The account bar: an account's records shown in the window (the one played: back to the live records).
    ViewAccount(String),
    /// The Quests page's Refresh: the battle pass missions asked from the game again.
    RefreshMissions,
    /// Info > Logs: a log file saved elsewhere (its path).
    ExportLog(String),
    /// Social > Discord and the Share this bag overlay.
    Discord(DiscordAsk),
    /// CHECK UPDATES (the status bar, About).
    CheckUpdates,
    /// Info > About's "Check for updates": checks now and answers in a message.
    CheckUpdatesAbout,
    /// Info > Release Notes: every release's notes, loaded from GitHub.
    ReleaseNotes,
    /// A web page to open (empty: the releases page).
    OpenUrl(String),
    /// The first start's greeting: the Java app's records taken over from this folder (the app starts again).
    TakeOverJava(String),
    /// Linux: the system's password prompt gives the program the right to capture (then it starts again).
    GrantCapture,
    /// Start the app again once this one has saved and closed (a granted capture right applies to a new start).
    Restart,
}

/// What the Server tab asks of the server (Java `ServerPanel`'s buttons).
#[derive(Debug, Clone, PartialEq)]
pub enum ServerAsk {
    Connect(String),
    Test(String),
    Forget,
    Login(String, String),
    /// The password and the role token (the IGN is the one the game showed).
    Register(String, String),
    Redeem(String),
    Logout,
    SyncNow,
    /// The files on this PC become the logged-in account's.
    Adopt,
    /// The password dialogs: Forgot password (with the IGN typed so far), Change password.
    OpenForgot(String),
    OpenChange,
    /// Their OK: a new password with a reset code; or proven with the current password or a reset code.
    Forgot {
        ign: String,
        code: String,
        password: String,
        again: String,
    },
    Change {
        with_code: bool,
        proof: String,
        password: String,
        again: String,
    },
    /// Moderation (moderators and admins): the lists again, and the actions on a player (id, IGN).
    RefreshModeration,
    Accept(i64, String),
    Deny(i64, String),
    /// Demoted to this role ("user" or "moderator").
    Demote(i64, String, String),
    ResetCode(i64),
    Remove(i64, String),
    /// Moderator tokens (admins): one made (note, hours valid), one copied, one revoked.
    CreateToken(String, i32),
    TokenCopied,
    RevokeToken(i64),
    /// Item score weights and guild settings (admins).
    SaveScoring(f64, f64, f64),
    SaveGuild(f64),
    /// The guild's Discord webhooks (admins).
    SaveGuildHooks(Vec<lg_app::discord::Hook>),
    /// A finished visit's guildmates from the server (dungeon, start, duration); asked again for those awaited.
    RunLooks(String, i64, i64),
    RetryLooks(String),
    /// The bell was opened: nothing new any more.
    MarkRead,
    /// The Guild tab: load the leaderboard and drops again; open a member's profile.
    GuildRefresh,
    /// The loot caravan again (the minute's check while it is shown, a click on Refresh).
    CaravanLoad,
    /// The vote for the caravan's animal; your vote (0-3).
    AnimalLoad,
    AnimalVote(i32),
    /// Cheater reports: a player reported (why, the dungeon), your report taken back, a player's reports cleared
    /// (moderators).
    ReportCheater {
        ign: String,
        reason: String,
        dungeon: String,
    },
    WithdrawReport(String),
    /// The Playbag's who plays with whom over the whole guild (at most this many named).
    TogetherLoad(usize),
    /// The guild's dungeons per day: days, time zone (minutes east of UTC).
    DailyLoad(usize, i32),
    ClearReports(String),
    /// The quest maps again.
    MapsLoad,
    /// The Profile's guild card again.
    ProfileGuildLoad,
    OpenMember(i64),
    /// A line under a section (0 item scores, 1 guild): what was typed cannot be used.
    Feedback(u8, String),
}

/// Asks the window to open a tab or page after this frame (see [`Window::open`]; also "Battles:run:<start>" for a
/// run under DPS, "Inventory:item:<id>" for an item). For views deep in helpers that have no context.
pub fn open_later(ctx: &egui::Context, spec: impl Into<String>) {
    let spec = spec.into();
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("lg-open"), spec));
}

/// A step for [`after`]: a tab or page to open, or an ask.
#[derive(Clone)]
pub enum Step {
    Open(String),
    Ask(Ask),
}

/// A step done `secs` from now (for transitions told in steps: one thing, a moment, the next).
pub fn after(ctx: &egui::Context, secs: f64, step: Step) {
    let due = ctx.input(|i| i.time) + secs;
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<(f64, Step)>>(egui::Id::unique("lg-steps")).push((due, step)));
    ctx.request_repaint_after_secs(secs as f32);
}

/// Asks after this frame, from helpers deep in a view without its context (see [`open_later`]).
/// What the Discord page and the Share this bag overlay ask for.
#[derive(Debug, Clone, PartialEq)]
pub enum DiscordAsk {
    /// A webhook looked up (does it work, and its name).
    Check(String),
    /// A sample bag posted to every webhook.
    Test,
    /// The Share overlay's bag (else the dungeon it offers) posted to every webhook.
    Share,
    /// A dungeon visit's loot (the visit's start) posted to every webhook.
    ShareVisit(i64),
}

pub fn ask_later(ctx: &egui::Context, ask: Ask) {
    ctx.data_mut(|d| d.get_temp_mut_or_default::<Vec<Ask>>(egui::Id::unique("lg-asks")).push(ask));
}

pub struct Window {
    pub shell: shell::Shell,
    pub palette: theme::Palette,
    pub icons: Icons,
    /// The tab shown last frame, and the tab switched to with when (its icon growing and fading).
    tab_seen: String,
    tab_flash: Option<(String, f64)>,
    /// When "Mark current" was last kept up (ms).
    marked_at: i64,
    /// The tab whose page was drawn last, and the slide of a new one in (its side: -1 from the left, 1 from the right,
    /// and since when).
    slide_seen: String,
    slide: Option<(f32, f64)>,
    pub en: lg_app::loadout::Enchantments,
    pub loadout: lg_app::loadout::Settings,
    pub props: Properties,
    pub profile: profile::Profile,
    pub info: crate::info::Info,
    pub characters: characters::CharactersView,
    pub inventory: inventory::InventoryView,
    pub game_modes: game_modes::GameModesView,
    pub battles: battles::BattlesView,
    pub social: social::SocialView,
    pub guild: guild::GuildView,
    pub guide: crate::guide::Guide,
    pub tour: crate::guide::FeatureTour,
    /// The account bar (the character icon left of the tabs opens it).
    pub account: crate::account::AccountBar,
    /// The greeting of the very first start, the release notes window, and what of the start is still to come
    /// (Java `TomatoGUI`: the release notes after an update, then the greeting, then the Newcomer's Guide).
    pub welcome: bool,
    /// The first start's offer to take over the Java app's records (shown in the greeting).
    pub java_offer: Option<crate::welcome::JavaOffer>,
    pub release_notes: Option<crate::welcome::ReleaseNotes>,
    start: StartStep,
    /// The Newcomer's Guide shows a sample dungeon in the menu bar: since when it is "in" it.
    preview_since: Option<i64>,
    themed: bool,
    /// What the views asked for in the last frame; the app takes them (`take_asks`).
    asks: Vec<Ask>,
    /// The question shown over the window, if any.
    confirm: Option<Ask>,
    /// "Oh ooh": the dungeon just entered has the modifiers of the visits of it before (shown until closed).
    pub dupe_alert: Option<DupeAlert>,
    /// "Copy as image": the character whose card is drawn for the grab, and for how many frames yet.
    card: Option<(i32, u8)>,
    /// A ping editor open over the window.
    dialog: Option<crate::dialogs::Dialog>,
    /// A ping editor to open next frame (it needs the game data).
    pending_dialog: Option<usize>,
}

/// Java `withNewTabs`: the saved order plus the tabs new since it was saved, each in front of the saved tab that
/// follows it in the default order; unknown names left out.
fn with_new_tabs(saved: &str) -> Vec<String> {
    let mut names: Vec<String> = saved.split('|').filter(|t| shell::TABS.contains(t)).map(str::to_string).collect();
    names.dedup();
    for i in (0..shell::TABS.len()).rev() {
        if names.iter().any(|n| n == shell::TABS[i]) {
            continue;
        }
        let at = shell::TABS[i + 1..].iter().find_map(|t| names.iter().position(|n| n == t)).unwrap_or(names.len());
        names.insert(at, shell::TABS[i].to_string());
    }
    names
}

/// What of the start waits for a window to close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StartStep {
    Done,
    Notes,
    Welcome,
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

const GUILD_PAGES: [&str; 7] = crate::guild::PAGES;

/// The folder picker's key for the Java app's folder (the first start's greeting): the pick fills the offer.
pub const JAVA_FOLDER_PICK: &str = "javaFolderPick";

impl Window {
    /// With the game data in `assets` and the settings (`realmShark.properties`).
    pub fn new(assets: &Path, props: Properties) -> Window {
        if let Some(folder) = assets.parent() {
            crate::quests::set_folder(folder);
        }
        let loadout = lg_app::loadout::Settings::from(&props);
        let palette = theme::palette(props.get("theme"));
        // the saved tab order (Java `restoreOrder`); the app opens on the tab dragged to the far left
        let mut shell = shell::Shell::default();
        if let Some(saved) = props.get("tabOrder").filter(|s| !s.trim().is_empty()) {
            shell.order = with_new_tabs(&saved.replace("DPS Logger", "Battles"));
            shell.selected = shell.order[0].clone();
        }
        Window {
            shell,
            palette,
            icons: Icons::new(assets),
            en: lg_app::loadout::Enchantments::load(&assets.join("xml")),
            loadout,
            props,
            profile: profile::Profile::default(),
            characters: characters::CharactersView::default(),
            info: Default::default(),
            inventory: inventory::InventoryView::default(),
            game_modes: game_modes::GameModesView::default(),
            battles: battles::BattlesView { selected: -1, ..Default::default() },
            social: social::SocialView::default(),
            guild: guild::GuildView::default(),
            guide: Default::default(),
            tour: Default::default(),
            account: Default::default(),
            tab_seen: String::new(),
            tab_flash: None,
            marked_at: 0,
            slide_seen: String::new(),
            slide: None,
            welcome: false,
            java_offer: None,
            release_notes: None,
            start: StartStep::Done,
            preview_since: None,
            themed: false,
            asks: Vec::new(),
            confirm: None,
            dupe_alert: None,
            card: None,
            dialog: None,
            pending_dialog: None,
        }
    }

    /// [`Window::open`], and the views only the tours open: "Inventory:melt:craftable" (Items and ST Sets melted,
    /// the bar of a set whose missing piece can be forged open; Collector Mode on, as off there are no suggestions).
    pub fn open_tour(&mut self, spec: &str) {
        match spec {
            "Inventory:melt:craftable" => {
                self.open("Inventory");
                if !self.inventory.melt {
                    self.inventory.melt = true;
                    self.inventory.melt_exit = 0;
                }
                self.inventory.tour_pick = true;
                use lg_app::st_forge::Mode;
                if Mode::of(self.props.get(Mode::KEY)) == Mode::Off {
                    self.asks.push(Ask::Set(Mode::KEY.into(), Mode::Collector.value().into()));
                }
            }
            // the account bar open, a box of it open (its loot, your accounts)
            "Account:loot" | "Account:accounts" => {
                self.open("Profile");
                self.account.preview(Some(if spec == "Account:loot" { 0 } else { 1 }), None, false);
            }
            // the Game Modes tab at the C-UPE (the account bar closed)
            "Game Modes:CUPE" => {
                self.account.open = false;
                self.open("Game Modes");
                self.game_modes.category = "UPE".into();
                self.game_modes.variant = lg_app::upe::CUPE.into();
            }
            _ => self.open(spec),
        }
    }

    /// Another tab: its icon in the middle of the window, quickly growing from small to big while it fades out.
    fn flash_tab(&mut self, ui: &egui::Ui, app: &lg_app::App, now: i64) {
        let time = ui.input(|i| i.time);
        if self.tab_seen != self.shell.selected {
            if !self.tab_seen.is_empty() {
                self.tab_flash = Some((self.shell.selected.clone(), time));
            }
            self.tab_seen = self.shell.selected.clone();
        }
        let Some((tab, start)) = self.tab_flash.clone() else { return };
        const LENGTH: f64 = 0.55;
        let t = ((time - start) / LENGTH) as f32;
        if t >= 1.0 {
            self.tab_flash = None;
            return;
        }
        let ctx = ui.ctx();
        let data = app.world.data();
        // the tab's sign: you (the character you play most) on the Profile, else a thing of the game
        let tex = match tab.as_str() {
            "Profile" => app.characters.most_played(now).and_then(|c| {
                let id = if c.skin > 0 { c.skin } else { c.class_type };
                self.icons.skin(ctx, data, id, c.tex1, c.tex2, 128)
            }),
            "Inventory" => self.icons.object(ctx, data, 1284, 128),  // Vault Chest
            "Characters" => self.icons.object(ctx, data, 782, 128),  // Wizard
            "Game Modes" => self.icons.object(ctx, data, 1796, 128), // Realm Portal
            "Battles" => self.icons.object(ctx, data, 2827, 128),    // Sword of Acclaim
            "Social" => self.icons.object(ctx, data, 1860, 128),     // Gift Chest
            "Guild" => self.icons.object(ctx, data, 1839, 128),      // Guild Hall Portal
            "Server" => self.icons.object(ctx, data, 1810, 128),     // Nexus Portal
            _ => None,
        };
        let id = tex
            .map(|t| t.id())
            .or_else(|| ctx.data_mut(|d| d.get_temp::<egui::TextureHandle>(egui::Id::unique("lg-title-icon"))).map(|t| t.id()));
        let Some(id) = id else { return };
        // fast out of the start, slowing as it grows; gone by the end
        let grow = 1.0 - (1.0 - t).powi(3);
        let size = 96.0 + 224.0 * grow;
        let alpha = (1.0 - t).powf(1.6) * 0.85;
        let screen = ctx.content_rect();
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("lg-tab-flash")));
        let r = egui::Rect::from_center_size(screen.center(), egui::vec2(size, size));
        painter.image(
            id,
            r,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE.gamma_multiply(alpha),
        );
        ctx.request_repaint();
    }

    /// Opens a tab, or a page of it: "Inventory:st", "Inventory:log", "Characters:<charId|classes|pets>",
    /// "Battles:dps|overlay", "Social:discord", "Guild:<page name>".
    /// The tab shown (for the log).
    pub fn shown(&self) -> &str {
        &self.tab_seen
    }

    pub fn open(&mut self, spec: &str) {
        // a test of the duplicated dungeon alert over the page shown (and its sound)
        if spec == "Alert:dupe-test" {
            self.dupe_alert = Some(DupeAlert {
                dungeon: "Lost Halls".into(),
                modifiers: vec!["FEEBLEMINIONS_2".into(), "FEEBLEBOSS_3".into()],
                in_a_row: 3,
                test: true,
            });
            self.asks.push(Ask::Play("dupe:alert".into()));
            return;
        }
        let (tab, page) = spec.split_once(':').map_or((spec, ""), |(t, p)| (t, p));
        self.shell.selected = tab.to_string();
        match (tab, page) {
            ("Inventory", p) if p.starts_with("upe:") => {
                // Java `showUpe`: the run's own finds
                self.inventory.page = 0;
                self.inventory.upe_char = p[4..].parse().unwrap_or(0);
            }
            // the Overview's Suggest Inventory Optimization: the Items page with it on
            ("Inventory", "optimize") => {
                self.inventory.page = 0;
                self.inventory.melt = false;
                self.inventory.opt = true;
            }
            // the same, the spare copies by feed power or (forge) by what dismantling gives
            ("Inventory", p @ ("optimize:feed" | "optimize:forge")) => {
                self.inventory.page = 0;
                self.inventory.melt = false;
                self.inventory.opt = true;
                self.inventory.opt_sort = if p == "optimize:feed" { 1 } else { 2 };
            }
            ("Inventory", p) if p.starts_with("item:") => {
                // Java `showItem`: the Items page, the item scrolled to and pulsing, its history beside the grid
                self.inventory.page = 0;
                self.inventory.upe_char = 0;
                match p[5..].parse::<i32>() {
                    Ok(id) => self.inventory.show_item = Some(id),
                    Err(_) => self.inventory.search = p[5..].to_string(),
                }
            }
            // the Sets page: "st" its ST sets, "themed" its themed sets
            ("Inventory", which @ ("st" | "themed")) => {
                self.inventory.page = 1;
                self.inventory.sets_themed = which == "themed";
            }
            ("Inventory", p) => self.inventory.page = ["", "st", "forge", "keys", "log"].iter().position(|x| *x == p).unwrap_or(0),
            ("Characters", "classes") => self.characters.page = 1,
            ("Characters", "pets") => self.characters.page = 2,
            // from the Fame Bonuses page: pick a character by focusing it (its eyes lit), then back
            ("Characters", "pick-focus") => {
                self.characters.page = 0;
                self.characters.pick = Some(crate::characters::PickHint::new());
            }
            ("Characters", p) if p.starts_with("class:") => {
                self.characters.page = 1;
                self.characters.open_class = p[6..].parse().ok();
            }
            ("Characters", id) if !id.is_empty() => {
                self.characters.page = 0;
                self.characters.selected = id.parse().unwrap_or(0);
                self.characters.reveal = true;
            }
            // "Profile:quests:<season:mission>": the Quests page at that mission
            ("Profile", p) if p.starts_with("quests:") => {
                self.profile.page = 1;
                self.profile.quests.show_mission(&p[7..]);
            }
            // "Profile:fame:<bonus>": the Fame Bonuses page, that bonus's dungeons open
            ("Profile", p) if p.starts_with("fame:") => {
                self.profile.page = 2;
                self.profile.fame.show_bonus(&p[5..]);
            }
            ("Profile", p) => self.profile.page = ["", "quests", "fame", "playbag", "stats"].iter().position(|x| *x == p).unwrap_or(0),
            ("Battles", p) if p.starts_with("visit:") => {
                // a dungeon visit under Battles > Dungeons
                self.battles.page = 0;
                self.battles.selected = p[6..].parse().unwrap_or(0);
                // the list scrolled to it
                self.battles.reveal = true;
            }
            // from the Overview's cheaters: the runs with a cheater or a potential one tagged
            ("Battles", "cheaters" | "potential") => {
                self.battles.page = 1;
                self.battles.dps.show_cheaters = 1;
            }
            // from the Overview's Duped Dungeons: the dungeons, those that look duped framed in gold
            ("Battles", "dupes") => {
                self.battles.page = 0;
                self.battles.show_dupes = true;
            }
            ("Battles", p) => self.battles.page = ["", "dps", "overlay"].iter().position(|x| *x == p).unwrap_or(0),
            ("Social", p) => self.social.page = ["", "discord"].iter().position(|x| *x == p).unwrap_or(0),
            ("Guild", p) => self.guild.page = GUILD_PAGES.iter().position(|x| *x == p).unwrap_or(0),
            _ => {}
        }
    }

    /// What the views asked for since the last call. Settings asked to be saved are taken into the shown settings
    /// at once (the caller writes them to the file); a new theme is applied.
    pub fn take_asks(&mut self) -> Vec<Ask> {
        let mut asks = std::mem::take(&mut self.asks);
        // the ping editors open here (Java plays a sound as one opens)
        if let Some(i) = asks.iter().position(|a| matches!(a, Ask::OpenDialog(_))) {
            let Ask::OpenDialog(k) = asks.remove(i) else { unreachable!() };
            self.pending_dialog = Some(k);
            match k {
                0 => asks.push(Ask::Play("pm.wav".into())),
                1 | 3 => asks.push(Ask::Play("custom.wav".into())),
                _ => {}
            }
        }
        // the password dialogs open here
        if let Some(i) = asks.iter().position(|a| matches!(a, Ask::Server(ServerAsk::OpenForgot(_) | ServerAsk::OpenChange))) {
            self.dialog = Some(match asks.remove(i) {
                Ask::Server(ServerAsk::OpenForgot(ign)) => crate::dialogs::Dialog::password(false, &ign),
                _ => crate::dialogs::Dialog::password(true, ""),
            });
        }
        // a question is shown, not done
        if let Some(i) = asks.iter().position(|a| matches!(a, Ask::Confirm { .. })) {
            self.confirm = Some(asks.remove(i));
        }
        for a in &asks {
            if let Ask::Set(k, v) = a {
                self.props.set_in_memory(k, v);
                if k == "theme" {
                    self.palette = theme::palette(Some(v));
                    self.themed = false;
                }
            }
        }
        asks
    }

    /// Once the window is up (Java `TomatoGUI`): with `notes` the release notes after an update come first (shown
    /// while they load); then on the very first start the greeting; then the Newcomer's Guide.
    pub fn begin_start(&mut self, notes: Option<String>) {
        match notes {
            Some(from) => {
                self.release_notes = Some(crate::welcome::ReleaseNotes { from: Some(from), notes: None });
                self.start = StartStep::Notes;
            }
            None => self.after_notes(),
        }
    }

    fn after_notes(&mut self) {
        if self.props.get("welcomeShown") != Some("true") {
            self.asks.push(Ask::Set("welcomeShown".into(), "true".into()));
            self.welcome = true;
            self.start = StartStep::Welcome;
            // new to the app: nothing is new to them
            self.tour.first_start(&self.props);
        } else {
            self.after_welcome();
        }
    }

    /// The Newcomer's Guide, then (not while it runs) the What's New tour not seen yet.
    fn after_welcome(&mut self) {
        self.start = StartStep::Done;
        self.guide.after_start(&self.props);
        self.tour.after_start(&self.props, self.guide.running());
    }

    /// Asks as a view would (for parts outside the views, e.g. the overlay windows).
    pub fn ask(&mut self, a: Ask) {
        self.asks.push(a);
    }

    /// The question shown over the window, if any.
    pub fn asking(&self) -> Option<&Ask> {
        self.confirm.as_ref()
    }

    /// Java `LoadoutCard.copyButton`: the card drawn over the window for two frames, the first grabbed, cropped and
    /// put on the clipboard; the button says "Copied" a moment.
    fn grab_card(&mut self, ui: &egui::Ui, app: &lg_app::App) {
        let ctx = ui.ctx().clone();
        if let Some(id) = ctx.data_mut(|d| d.remove_temp::<i32>(egui::Id::unique("lg-copy-card"))) {
            self.card = Some((id, 2));
        }
        let Some((id, left)) = self.card else { return };
        let Some(ch) = app.characters.get(id) else {
            self.card = None;
            return;
        };
        let ppp = ctx.pixels_per_point();
        let k = crate::card::SCALE / ppp;
        let rarity = self.characters.rarity(&ctx);
        let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("lg-card")));
        let mode = crate::card::mode_of(app, id);
        let r =
            crate::card::paint(&painter, &ctx, &mut self.icons, app.world.data(), &rarity, &self.palette, ch, mode, ui.max_rect().min, k);
        if left == 2 {
            let c2 = ctx.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |frame| {
                c2.copy_image(crate::card::crop(&frame, r, ppp, k));
                c2.data_mut(|d| d.insert_temp(egui::Id::unique("lg-card-copied"), now_ms()));
                c2.request_repaint();
            })));
        }
        self.card = if left > 1 { Some((id, left - 1)) } else { None };
        ctx.request_repaint();
    }

    /// The duplicated dungeon alert: the portal, the name with its tag, how often you did it, the modifiers' effects;
    /// OK closes it, "Show dupes" opens the dungeons with the dupes shown.
    fn dupe_popup(&mut self, ctx: &egui::Context, app: &lg_app::App) {
        let Some(a) = &self.dupe_alert else { return };
        let p = self.palette;
        let data = app.world.data();
        let portal = data.dungeons.portal_by_name.get(&a.dungeon).copied().unwrap_or(-1);
        let icon = self.icons.portal(ctx, data, portal, 64.0);
        let effects: Vec<String> = a
            .modifiers
            .iter()
            .filter(|m| !m.starts_with('|'))
            .map(|m| match data.dungeons.modifier_text.get(m) {
                Some((_, about)) if !about.is_empty() => about.clone(),
                Some((name, _)) => name.clone(),
                None => m.clone(),
            })
            .collect();
        let level = if a.in_a_row >= 3 { lg_app::suspects::Level::Sure } else { lg_app::suspects::Level::Potential };
        let mut close = false;
        let mut show = false;
        let test = a.test;
        let vol = self.props.get("dupeAlertVolume").and_then(|v| v.trim().parse::<i32>().ok()).unwrap_or(100).clamp(0, 100);
        let mut set_vol: Option<i32> = None;
        let draw = |ui: &mut egui::Ui| {
            // the look of the guide's cards: paper, a gold edge, a soft shadow
            use crate::jtext;
            use egui::{Align2, Stroke, StrokeKind, pos2, vec2};
            let painter = ui.painter().clone();
            let f = crate::theme::body(18.0);
            let mf = crate::widgets::text(16.0);
            let tf = crate::guide::title_font();
            let (lh, mh, th) = (jtext::height(&painter, &f), jtext::height(&painter, &mf), jtext::height(&painter, &tf));
            let nf = crate::widgets::text(26.0);
            let nh = jtext::height(&painter, &nf);
            let title = "Oh ooh!";
            let lines = ["This dungeon might be duped.".to_string(), format!("You have done {} of them with these modifiers.", a.in_a_row)];
            let text_w = lines
                .iter()
                .map(|l| jtext::width(&painter, l, &f))
                .chain(effects.iter().map(|e| jtext::width(&painter, e, &mf)))
                .fold(jtext::width(&painter, &a.dungeon, &nf) + 130.0, f32::max);
            let (pad_x, pad_y, gap) = (18.0, 14.0, 16.0);
            let buttons_w = crate::guide::button_w(&painter, "SHOW DUPES") + 8.0 + crate::guide::button_w(&painter, "OK");
            let w = (pad_x + 64.0 + gap + text_w).max(pad_x + buttons_w) + pad_x;
            let body_h = (nh + 2.0 * lh + 8.0 + effects.len() as f32 * mh).max(64.0);
            // a test: the loudness slider and where to find it later
            let hint = "You can change it later in Settings > Sound & Pings.";
            let test_h = if test { 14.0 + 30.0 + mh } else { 0.0 };
            let w = w.max(pad_x + jtext::width(&painter, hint, &mf) + pad_x);
            let h = pad_y + th + 10.0 + body_h + test_h + 14.0 + 34.0 + pad_y;
            let (r, _) = ui.allocate_exact_size(vec2(w, h), egui::Sense::click());
            painter.rect_filled(r.translate(vec2(4.0, 6.0)), 7.0, egui::Color32::from_black_alpha(90));
            painter.rect_filled(r, 7.0, p.paper);
            painter.rect_stroke(r.shrink(1.0), 7.0, Stroke::new(2.0, p.gold), StrokeKind::Middle);
            let x = r.left() + pad_x;
            let mut y = r.top() + pad_y;
            jtext::draw(&painter, pos2(x, y), Align2::LEFT_TOP, title, &tf, p.gold);
            y += th + 10.0;
            if let Some((t, k)) = &icon {
                let room = egui::Rect::from_min_size(pos2(x, y), vec2(64.0, 64.0));
                painter.image(
                    t.id(),
                    egui::Rect::from_center_size(room.center(), room.size() * *k),
                    crate::detail::uv(),
                    egui::Color32::WHITE,
                );
            }
            let tx = x + 64.0 + gap;
            let name = jtext::draw(&painter, pos2(tx, y), Align2::LEFT_TOP, &a.dungeon, &nf, p.ink);
            let (t, c) = crate::suspects::tag_of(level, "DUPE");
            crate::widgets::tag(&painter, pos2(name.right() + 10.0, name.center().y), &t, c);
            let mut ty = y + nh;
            for l in &lines {
                jtext::draw(&painter, pos2(tx, ty), Align2::LEFT_TOP, l, &f, p.ink);
                ty += lh;
            }
            ty += 8.0;
            for e in &effects {
                jtext::draw(&painter, pos2(tx, ty), Align2::LEFT_TOP, e, &mf, crate::battles::MODIFIER_GREEN);
                ty += mh;
            }
            crate::guide::mark(ui, "dupe.alert", r);
            if test {
                let cy = r.top() + pad_y + th + 10.0 + body_h + 14.0 + 15.0;
                let lr = jtext::draw(&painter, pos2(x, cy), Align2::LEFT_CENTER, "Loudness", &f, p.ink);
                let sx = lr.right() + 12.0;
                let sw = r.right() - pad_x - sx;
                let zone = egui::Rect::from_min_size(pos2(sx, cy - 15.0), vec2(sw, 30.0));
                let resp = ui.interact(zone, ui.scope_id().with("dupe-alert-loudness"), egui::Sense::click_and_drag());
                let (from, to) = (sx + 15.0, sx + sw - 15.0);
                let at = |q: egui::Pos2| ((q.x - from) / (to - from)).clamp(0.0, 1.0);
                // while dragged the knob follows the pointer; let go (or a click): saved and heard
                let shown = match resp.interact_pointer_pos() {
                    Some(q) if resp.dragged() => at(q),
                    _ => vol as f32 / 100.0,
                };
                crate::settings::slider(&painter, &p, sx, cy, sw, shown);
                if (resp.clicked() || resp.drag_stopped())
                    && let Some(q) = resp.interact_pointer_pos()
                {
                    set_vol = Some((at(q) * 100.0).round() as i32);
                }
                jtext::draw(&painter, pos2(x, cy + 15.0), Align2::LEFT_TOP, hint, &mf, crate::theme::fixed::MUTED);
            }
            let by = r.bottom() - pad_y - 34.0;
            let ow = crate::guide::button_w(&painter, "OK");
            let sw = crate::guide::button_w(&painter, "SHOW DUPES");
            let ok = egui::Rect::from_min_size(pos2(r.right() - pad_x - ow, by), vec2(ow, 34.0));
            let sr = egui::Rect::from_min_size(pos2(ok.left() - 8.0 - sw, by), vec2(sw, 34.0));
            if !test && crate::guide::button(ui, &p, sr, "SHOW DUPES", false, true) {
                show = true;
            }
            crate::guide::mark(ui, "dupe.alert.ok", ok);
            if crate::guide::button(ui, &p, ok, "OK", true, true) {
                close = true;
            }
        };
        // the real one asks first; a test stays beside the tour's card
        let closed = if test {
            egui::Area::new(egui::Id::unique("dupe-alert-test"))
                .order(egui::Order::Middle)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .show(ctx, draw);
            false
        } else {
            egui::Modal::new(egui::Id::unique("dupe-alert")).frame(egui::Frame::NONE).show(ctx, draw).should_close()
        };
        if let Some(v) = set_vol {
            self.asks.push(Ask::Set("dupeAlertVolume".into(), v.to_string()));
            self.asks.push(Ask::Play("dupe:alert".into()));
        }
        if show {
            self.open("Battles:dupes");
        }
        if close || show || closed {
            self.dupe_alert = None;
        }
    }

    /// The question asked over the window: its buttons answer it, closing it is "no".
    fn question(&mut self, ctx: &egui::Context) {
        let Some(Ask::Confirm { title, text, yes, no, then }) = &self.confirm else { return };
        let p = self.palette;
        let mut answer: Option<bool> = None;
        let modal = egui::Modal::new(egui::Id::unique("question")).frame(egui::Frame::NONE).show(ctx, |ui| {
            let f = crate::widgets::text(18.0);
            let painter = ui.painter().clone();
            let lines: Vec<&str> = text.lines().collect();
            let lh = crate::jtext::height(&painter, &f);
            let tw = lines.iter().map(|l| crate::jtext::width(&painter, l, &f)).fold(0.0, f32::max);
            let w = (tw + 48.0).max(360.0);
            let h = 34.0 + 20.0 + lines.len() as f32 * lh + 20.0 + 36.0 + 16.0;
            let (r, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
            painter.rect(r, 0.0, p.paper, egui::Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
            let head = egui::Rect::from_min_size(r.min, egui::vec2(w, 34.0));
            painter.rect_filled(head, 0.0, p.title);
            crate::jtext::draw(&painter, egui::pos2(head.left() + 12.0, head.center().y), egui::Align2::LEFT_CENTER, title, &f, p.title_fg);
            let mut y = head.bottom() + 20.0;
            for l in &lines {
                crate::jtext::draw(&painter, egui::pos2(r.left() + 24.0, y), egui::Align2::LEFT_TOP, l, &f, p.ink);
                y += lh;
            }
            let small = crate::widgets::small();
            let bw = |t: &str| (crate::jtext::width(&painter, &t.to_uppercase(), &small) + 32.0).max(108.0);
            let nr = egui::Rect::from_min_size(egui::pos2(r.right() - 16.0 - bw(no), r.bottom() - 16.0 - 36.0), egui::vec2(bw(no), 36.0));
            let yr = egui::Rect::from_min_size(egui::pos2(nr.left() - 8.0 - bw(yes), nr.top()), egui::vec2(bw(yes), 36.0));
            if !no.is_empty() && crate::inventory::button(ui, &p, yr, yes, false, "question-yes") {
                answer = Some(true);
            }
            if no.is_empty() {
                // a message: its one button at the right
                let one = egui::Rect::from_min_size(egui::pos2(r.right() - 16.0 - bw(yes), nr.top()), egui::vec2(bw(yes), 36.0));
                if crate::inventory::button(ui, &p, one, yes, false, "question-ok") {
                    answer = Some(false);
                }
                return;
            }
            if crate::inventory::button(ui, &p, nr, no, false, "question-no") {
                answer = Some(false);
            }
        });
        if modal.should_close() && answer.is_none() {
            answer = Some(false);
        }
        if let Some(a) = answer {
            if a {
                self.asks.push((**then).clone());
            }
            self.confirm = None;
        }
    }

    /// The whole window in `ui`.
    pub fn show(&mut self, ui: &mut egui::Ui, app: &lg_app::App, now: i64) {
        crate::guide::begin_frame(ui.ctx());
        if !self.themed {
            theme::apply(ui.ctx(), &self.palette);
            self.themed = true;
        }
        let palette = self.palette;
        self.shell.notifications = app.server.notifications.iter().map(|n| (n.title.clone(), n.text.clone())).collect();
        self.shell.unread = app.server.unread;
        // Java `StatusBar.showServer`: grey when no server is set up, green when connected, else red
        let s = &app.server;
        (self.shell.server, self.shell.server_tip) = if s.url.trim().is_empty() {
            (shell::Server::NotConfigured, "No Loot Gobbler server set up. Click to open the Server tab.".into())
        } else if s.state == lg_app::server::State::Online {
            let who = s.user.as_ref().map_or(" (not logged in)".to_string(), |u| format!(" as {}", u.ign));
            (shell::Server::Connected, format!("Connected to {}{who}. Click to open the Server tab.", s.url))
        } else {
            let why = if s.state == lg_app::server::State::Connecting {
                "connecting..."
            } else if s.error.trim().is_empty() {
                "not connected"
            } else {
                &s.error
            };
            (shell::Server::Offline, format!("{}: {why}. Click to open the Server tab.", s.url))
        };
        // the focus boxes under the focus line: the runs that can be the focus, the one picked
        let data = app.world.data();
        let hidden = crate::focus::hidden(&self.props);
        let focus_value = self.props.get(crate::focus::KEY).unwrap_or("").to_string();
        self.shell.focus_boxes = crate::focus::candidates(app)
            .into_iter()
            // a run taken out of the row stays out until it is the focus again
            .filter(|(r, _)| !hidden.contains(&r.char_id) || focus_value == format!("run:{}", r.char_id))
            .map(|(r, ch)| {
                let skin = if ch.skin > 0 { ch.skin } else { ch.class_type };
                shell::FocusBox {
                    id: r.char_id,
                    title: ch.class_name.clone(),
                    sub: format!("{}{}", lg_app::upe::named(&r.mode), if ch.seasonal { " · seasonal" } else { "" }),
                    icon: self.icons.skin(ui.ctx(), data, skin, ch.tex1, ch.tex2, 72).map(|t| t.id()),
                }
            })
            .collect();
        // then the characters added with their eye (Characters tab), each with its own look
        for ch in crate::focus::char_candidates(app, &self.props) {
            let skin = if ch.skin > 0 { ch.skin } else { ch.class_type };
            self.shell.focus_boxes.push(shell::FocusBox {
                id: ch.char_id,
                title: ch.class_name.clone(),
                sub: format!("character{}", if ch.seasonal { " · seasonal" } else { "" }),
                icon: self.icons.skin(ui.ctx(), data, skin, ch.tex1, ch.tex2, 72).map(|t| t.id()),
            });
        }
        // then the periods picked on the Playbag's difficulty chart
        for period in crate::focus::periods(&self.props) {
            let (title, sub) = period_words(app, period, now);
            self.shell.focus_boxes.push(shell::FocusBox {
                id: period.id(),
                title,
                sub,
                icon: self.icons.object(ui.ctx(), data, 2827, 72).map(|t| t.id()),
            });
        }
        // then the players picked on the Playbag's sankey, each in the look of your latest run with them
        for name in crate::focus::mates(&self.props) {
            let key = name.to_lowercase();
            let mut look = (0, 0, 0, 0);
            let mut runs = 0;
            for r in app.dps_history.runs.iter().filter(|r| !r.hidden && !r.guild_hall) {
                if let Some(pl) = r.bosses.iter().flat_map(|b| &b.players).find(|pl| pl.name.to_lowercase() == key) {
                    runs += 1;
                    look = (pl.class_type, pl.skin, pl.tex1, pl.tex2);
                }
            }
            let skin = if look.1 > 0 { look.1 } else { look.0 };
            // and in how many of them they were a potential cheater
            let flagged = crate::suspects::runs_with(app, &key).1;
            let sub = format!("{runs} run{}", if runs == 1 { "" } else { "s" });
            self.shell.focus_boxes.push(shell::FocusBox {
                id: crate::focus::mate_id(&name),
                title: format!("With {name}"),
                sub: if flagged > 0 { format!("{sub} · {flagged} pot. cheater") } else { sub },
                icon: (skin > 0).then(|| self.icons.skin(ui.ctx(), data, skin, look.2, look.3, 72).map(|t| t.id())).flatten(),
            });
        }
        // in the order they were dragged into (the ones not placed yet after them, as they come)
        let placed: Vec<i32> = self.props.get("focusOrder").unwrap_or("").split(',').filter_map(|s| s.trim().parse().ok()).collect();
        self.shell.focus_boxes.sort_by_key(|b| placed.iter().position(|id| *id == b.id).unwrap_or(usize::MAX));
        // a box new in the row joins at its right end: the order is kept with it at the end, so the next new one
        // comes after it
        if self.shell.focus_boxes.iter().any(|b| !placed.contains(&b.id)) {
            let ids: Vec<i32> = self.shell.focus_boxes.iter().map(|b| b.id).collect();
            self.asks.push(Ask::Set("focusOrder".into(), crate::focus::chars_value(&ids)));
        }
        self.shell.focus_on = crate::focus::focused_char(app, &self.props)
            .map(|c| c.char_id)
            .or_else(|| crate::focus::focused_period(&self.props).map(|p| p.id()))
            .or_else(|| crate::focus::focused_mate(&self.props).map(|m| crate::focus::mate_id(&m)));
        // the account icon: the character the account bar shows
        self.shell.account_icon = crate::account::shown_char(app, &self.props, now).and_then(|ch| {
            let skin = if ch.skin > 0 { ch.skin } else { ch.class_type };
            self.icons.skin(ui.ctx(), data, skin, ch.tex1, ch.tex2, 40).map(|t| t.id())
        });
        self.shell.account_open = self.account.open;
        // "Mark current" on: missions that open to you are tracked too (checked every two seconds)
        if now - self.marked_at >= 2_000 {
            self.marked_at = now;
            if let Some((v, seen)) = self.profile.quests.keep_marked(app, &self.props, now) {
                self.asks.push(Ask::Set(lg_app::quest_route::KEY.into(), v));
                self.asks.push(Ask::Set(lg_app::quest_route::MARK_SEEN_KEY.into(), seen));
            }
        }
        // the seasons the missions show, kept (the account bar's season list)
        if let Some(v) = crate::account::to_keep(app, &self.props) {
            self.asks.push(Ask::Set(crate::account::SEASONS_KEY.into(), v));
        }
        let order = self.shell.order.clone();
        let Window {
            shell,
            icons,
            en,
            loadout,
            props,
            profile,
            characters,
            inventory,
            game_modes,
            battles,
            social,
            guild,
            asks,
            slide_seen,
            slide,
            ..
        } = self;
        shell.show(ui, &palette, |ui, tab| {
            // another tab: its page slides in from the side it lies on, a gold swoosh crossing the same way
            let time = ui.input(|i| i.time);
            if slide_seen.as_str() != tab {
                if !slide_seen.is_empty() {
                    let at = |t: &str| order.iter().position(|o| o == t).unwrap_or(0);
                    *slide = Some((if at(tab) >= at(slide_seen) { 1.0 } else { -1.0 }, time));
                }
                *slide_seen = tab.to_string();
            }
            const SLIDE: f64 = crate::widgets::SLIDE_S;
            let page = ui.max_rect();
            let moving = slide.map(|(side, start)| (side, ((time - start) / SLIDE) as f32)).filter(|(_, t)| *t < 1.0);
            if moving.is_none() {
                *slide = None;
            }
            let shift = moving.map_or(0.0, |(side, t)| side * 90.0 * (1.0 - t).powi(3));
            let mut slid = ui.new_child(egui::UiBuilder::new().max_rect(page.translate(egui::vec2(shift, 0.0))));
            slid.set_clip_rect(ui.clip_rect());
            let ui = &mut slid;
            let mut c = profile::Ctx { app, p: &palette, icons, now, en, loadout, props, asks };
            match tab {
                "Profile" => {
                    let rarity = characters.rarity(ui.ctx());
                    profile.show(ui, &mut c, &rarity);
                }
                "Inventory" => {
                    let rarity = characters.rarity(ui.ctx());
                    inventory.show(ui, &mut c, &rarity);
                    inventory.grab_step(ui, &mut c, &rarity)
                }
                "Characters" => characters.show(ui, &mut c),
                "Game Modes" => game_modes.show(ui, &mut c),
                "Battles" => {
                    let rarity = characters.rarity(ui.ctx());
                    battles.show(ui, &mut c, &rarity)
                }
                "Social" => social.show(ui, &mut c),
                "Guild" => {
                    let rarity = characters.rarity(ui.ctx());
                    guild.show(ui, &mut c, &rarity);
                }
                "Server" => crate::server::show(ui, &mut c),
                "Settings" => crate::settings::show(ui, &mut c),
                _ => {}
            }
            if let Some((side, t)) = moving {
                crate::widgets::swoosh(ui.ctx(), &palette, page, side, t);
                ui.ctx().request_repaint();
            }
        });
        // the dungeon you are in, in the menu bar after the menus: as high as Java's menu bar (30 px less its
        // line), centred in the taller title bar
        let bar = self.shell.menu_rect;
        let badge_h = 30.0 - 1.5;
        let (badge, open_run) = crate::title_badge::show(
            ui,
            &mut self.icons,
            app,
            now,
            egui::pos2(self.shell.menu_end + 12.0, bar.center().y - badge_h / 2.0),
            badge_h,
            self.preview_since,
        );
        if let Some(r) = badge {
            crate::guide::mark(ui, "title.dungeon", r);
        }
        if open_run {
            // the dungeon you are in, under Battles > Dungeons
            self.open("Battles");
            if let Some(v) = &app.dungeon_visits.current {
                self.battles.selected = v.start;
            }
        }
        if let Some(ids) = self.shell.focus_order.take() {
            self.asks.push(Ask::Set("focusOrder".into(), crate::focus::chars_value(&ids)));
        }
        if let Some(pick) = self.shell.clicked_focus {
            let period = pick.and_then(|id| crate::focus::periods(&self.props).into_iter().find(|p| p.id() == id));
            let mate = pick.and_then(|id| crate::focus::mates(&self.props).into_iter().find(|m| crate::focus::mate_id(m) == id));
            let value = match (period, mate) {
                (Some(p), _) => crate::focus::period_value(p),
                (None, Some(m)) => crate::focus::mate_value(&m),
                (None, None) => crate::focus::value_for(app, pick),
            };
            self.asks.push(Ask::Set(crate::focus::KEY.into(), value));
        }
        // a box taken out of the row (dropped on the cross, or its own cross clicked): a period or a character added
        // with its eye leaves its list, a run is hidden; the focus on it ends
        if let Some(id) = self.shell.deleted_focus.take() {
            if self.shell.focus_on == Some(id) {
                self.asks.push(Ask::Set(crate::focus::KEY.into(), String::new()));
            }
            // it gives up its place too: back in the row, it joins at the right end
            let order: Vec<i32> =
                self.props.get("focusOrder").unwrap_or("").split(',').filter_map(|s| s.trim().parse().ok()).filter(|o| *o != id).collect();
            self.asks.push(Ask::Set("focusOrder".into(), crate::focus::chars_value(&order)));
            let periods = crate::focus::periods(&self.props);
            let chars = crate::focus::chars(&self.props);
            let mates = crate::focus::mates(&self.props);
            if periods.iter().any(|p| p.id() == id) {
                let left: Vec<_> = periods.into_iter().filter(|p| p.id() != id).collect();
                self.asks.push(Ask::Set(crate::focus::PERIODS_KEY.into(), crate::focus::periods_value(&left)));
            } else if mates.iter().any(|m| crate::focus::mate_id(m) == id) {
                let left: Vec<String> = mates.into_iter().filter(|m| crate::focus::mate_id(m) != id).collect();
                self.asks.push(Ask::Set(crate::focus::MATES_KEY.into(), crate::focus::mates_value(&left)));
            } else if chars.contains(&id) && !crate::focus::candidates(app).iter().any(|(r, _)| r.char_id == id) {
                let left: Vec<i32> = chars.into_iter().filter(|c| *c != id).collect();
                self.asks.push(Ask::Set(crate::focus::CHARS_KEY.into(), crate::focus::chars_value(&left)));
            } else {
                let mut hidden = crate::focus::hidden(&self.props);
                if !hidden.contains(&id) {
                    hidden.push(id);
                }
                self.asks.push(Ask::Set(crate::focus::HIDDEN_KEY.into(), crate::focus::chars_value(&hidden)));
            }
        }
        if self.shell.clicked_account {
            self.account.open = !self.account.open;
        }
        {
            // the account bar over the window, from under the title bar down to the status bar
            let screen = ui.ctx().content_rect();
            let below_title = self.shell.menu_rect.bottom();
            let bottom = screen.bottom() - 43.0;
            let Window { icons, en, loadout, props, asks, account, shell, .. } = self;
            let mut c = profile::Ctx { app, p: &palette, icons, now, en, loadout, props, asks };
            account.show(ui.ctx(), &mut c, below_title, bottom, shell.sniffing);
        }
        if self.shell.order_changed {
            self.asks.push(Ask::Set("tabOrder".into(), self.shell.order.join("|")));
        }
        if self.shell.clicked_server {
            self.open("Server");
        }
        match self.shell.clicked_info {
            Some("Quick tour") => self.guide.start_quick(),
            Some("Release Notes") => self.asks.push(Ask::ReleaseNotes),
            Some("What's New Tour") => {
                if !self.tour.show_latest(self.guide.running()) {
                    self.asks.push(Ask::Confirm {
                        title: "What's New Tour".into(),
                        text: "No tour yet: the new features of the next releases are shown here.".into(),
                        yes: "OK".into(),
                        no: String::new(),
                        then: Box::new(Ask::Nothing),
                    });
                }
            }
            Some(item) => self.info.open(item, &mut self.asks),
            None => {}
        }
        if self.shell.clicked_updates {
            self.asks.push(Ask::CheckUpdates);
        }
        self.info.show(ui.ctx(), &self.palette, &mut self.asks);
        // the game mode wizard, over whichever tab is open (Java: a window of its own)
        if let Some(w) = &mut self.game_modes.wizard {
            match w.show(ui.ctx(), &self.palette, app, &mut self.icons, self.shell.sniffing) {
                crate::game_mode_wizard::Out::Keep => {}
                crate::game_mode_wizard::Out::Close => self.game_modes.wizard = None,
                crate::game_mode_wizard::Out::Asks(a) => self.asks.extend(a),
            }
        }
        // the bell: opening it takes the dot away; an entry opens where it is dealt with (the approval queue)
        if self.shell.clicked_bell {
            self.asks.push(Ask::Server(ServerAsk::MarkRead));
        }
        if self.shell.clicked_notification.is_some() {
            self.open("Server");
            self.asks.push(Ask::Server(ServerAsk::RefreshModeration));
        }
        if let Some(k) = self.pending_dialog.take() {
            use crate::dialogs::Dialog;
            let data = app.world.data();
            self.dialog = Some(match k {
                0 => Dialog::list(&self.props, "chatPingMessages", "Chat Messages Ping Customization", "Chat Message", false),
                1 => Dialog::list(&self.props, "itemPings", "Item Ping Customization", "Item ID or Name", false),
                2 => Dialog::enchants(&self.props, data),
                3 => Dialog::list(&self.props, "entityIdPings", "Entity ID Ping Customization", "Entity ID", true),
                4 => Dialog::dungeons(&self.props, data),
                _ => Dialog::ping_sounds(&self.props),
            });
        }
        if let Some(d) = &mut self.dialog
            && !crate::dialogs::show(ui.ctx(), &self.palette, &self.props, d, &mut self.asks)
        {
            self.dialog = None;
        }
        // the greeting and the release notes
        if self.welcome {
            match crate::welcome::welcome(ui.ctx(), &self.palette, &mut self.java_offer) {
                crate::welcome::Greeting::Keep => {}
                crate::welcome::Greeting::Browse => self.asks.push(Ask::Choose {
                    key: JAVA_FOLDER_PICK.into(),
                    title: "The Java Loot Gobbler's folder".into(),
                    folder: true,
                }),
                crate::welcome::Greeting::Close => {
                    self.welcome = false;
                    // the Java app's records wanted: the app starts again with them
                    if let Some(o) = self.java_offer.take().filter(|o| o.take && !o.path.trim().is_empty()) {
                        self.asks.push(Ask::TakeOverJava(o.path.trim().to_string()));
                    } else if self.start == StartStep::Welcome {
                        self.after_welcome();
                    }
                }
            }
        }
        if let Some(n) = &self.release_notes {
            match n.show(ui.ctx(), &self.palette, &app.zone, env!("CARGO_PKG_VERSION")) {
                crate::welcome::Out::Keep => {}
                crate::welcome::Out::Close => {
                    self.release_notes = None;
                    if self.start == StartStep::Notes {
                        self.after_notes();
                    }
                }
                crate::welcome::Out::ShowAll => {
                    self.release_notes = None;
                    self.asks.push(Ask::ReleaseNotes);
                }
                crate::welcome::Out::Open(url) => self.asks.push(Ask::OpenUrl(url)),
            }
        }
        self.question(ui.ctx());
        self.dupe_popup(ui.ctx(), app);
        self.grab_card(ui, app);
        // the Newcomer's Guide over all of it
        let seen =
            crate::guide::Seen { app, sniffing: self.shell.sniffing, tab: &self.shell.selected, menu_open: self.shell.info_open, now };
        let mut out = self.guide.show(ui.ctx(), &self.palette, &seen, &mut self.asks);
        self.flash_tab(ui, app, now);
        let tour = self.tour.show(ui.ctx(), &self.palette, &self.props, &mut self.asks);
        // the tour's test alert goes with the tour
        if self.dupe_alert.as_ref().is_some_and(|a| a.test) && !self.tour.running() {
            self.dupe_alert = None;
        }
        out.open.extend(tour.open);
        for spec in &out.open {
            match spec.strip_prefix("tab:") {
                Some(tab) => self.shell.selected = tab.to_string(),
                None => self.open_tour(spec),
            }
        }
        if let Some(open) = out.menu {
            self.shell.info_open = open;
            self.shell.guide_menu_open = open;
        }
        self.battles.example = out.example_run;
        self.preview_since = match (out.preview_dungeon, self.preview_since) {
            (true, Some(t)) => Some(t),
            (true, None) => Some(now - 72_000), // in it for 1:12
            (false, _) => None,
        };
        if let Some(later) = ui.ctx().data_mut(|d| d.remove_temp::<Vec<Ask>>(egui::Id::unique("lg-asks"))) {
            self.asks.extend(later);
        }
        // the steps whose time has come, in order; the others wait
        let time = ui.input(|i| i.time);
        // (the context is not asked anything while its data is held: that would wait on itself)
        let (due, next): (Vec<Step>, Option<f64>) = ui.ctx().data_mut(|d| {
            let steps = d.get_temp_mut_or_default::<Vec<(f64, Step)>>(egui::Id::unique("lg-steps"));
            let (now, later): (Vec<_>, Vec<_>) = steps.drain(..).partition(|(at, _)| *at <= time);
            *steps = later;
            let next = steps.iter().map(|(at, _)| *at).reduce(f64::min);
            (now.into_iter().map(|(_, s)| s).collect(), next)
        });
        if let Some(next) = next {
            ui.ctx().request_repaint_after_secs((next - time) as f32);
        }
        for step in due {
            match step {
                Step::Ask(a) => self.asks.push(a),
                Step::Open(spec) => {
                    self.open(&spec);
                    ui.ctx().request_repaint();
                }
            }
        }
        if let Some(spec) = ui.ctx().data_mut(|d| d.remove_temp::<String>(egui::Id::unique("lg-open"))) {
            match spec.split_once(":run:").filter(|(t, _)| *t == "Battles") {
                Some((_, start)) => {
                    self.shell.selected = "Battles".into();
                    self.battles.page = 1;
                    self.battles.dps.show_run(&app.dps_history, start.parse().ok());
                }
                None => self.open(&spec),
            }
            ui.ctx().request_repaint();
        }
        // anything clickable under the pointer shows the hand, wherever a view did not choose a cursor itself
        crate::widgets::pointing_hand(ui.ctx());
    }
}

/// A period's box in the focus row: "Dungeons (2 weeks ago)" (by its end; "current" for one still running), and
/// under it "03.11. - 21.11." ("since 03.11." for one still running; a day's year, short, only when it is not this
/// year's).
fn period_words(app: &lg_app::App, period: crate::focus::Period, now: i64) -> (String, String) {
    let title =
        if period.to == 0 { "Dungeons (current)".to_string() } else { format!("Dungeons ({} ago)", crate::playbag::ago(period.to, now)) };
    let this_year = app.zone.local_date_time(now).chars().take(4).collect::<String>();
    let day = |ms: i64| {
        let d = app.zone.local_date_time(ms);
        match (d.get(0..4), d.get(5..7), d.get(8..10)) {
            (Some(y), Some(m), Some(dd)) if y == this_year => format!("{dd}.{m}."),
            (Some(y), Some(m), Some(dd)) => format!("{dd}.{m}.{}", &y[2..]),
            _ => d,
        }
    };
    let sub = if period.to == 0 { format!("since {}", day(period.from)) } else { format!("{} - {}", day(period.from), day(period.to)) };
    (title, sub)
}
