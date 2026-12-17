//! The Profile tab (Java: `ProfileView`): pages Overview, Quests, Dungeon Stats; the overview's cards about you, the
//! last 24 hours, recent drops and runs.

use crate::icons::Icons;
use crate::theme::{Palette, fixed};
use crate::widgets::{self, caption, heading, label, muted, row, soft, text};
use egui::{Color32, Rect, Sense, Ui, pos2, vec2};
use lg_app::App;
use lg_app::characters::{Char, Characters, DAY_MS};

const RECENT: usize = 5;
const AMULET: i32 = 23624; // Amulet of Restoration
const AMULET_DAYS: i64 = 3;

const GREETINGS: [&str; 18] = [
    "Hello",
    "Hi",
    "Hey",
    "Howdy",
    "Aye",
    "Ahoy",
    "Yo",
    "Greetings",
    "Welcome back",
    "Good to see you",
    "Hail",
    "Salutations",
    "Well met",
    "Heyo",
    "Oi",
    "Ello",
    "Look who's back",
    "Ready to gobble",
];

/// What the view needs besides its own state.
pub struct Ctx<'a> {
    pub app: &'a App,
    pub p: &'a Palette,
    pub icons: &'a mut Icons,
    pub now: i64,
    /// The game's enchantments, for the suggested loadout.
    pub en: &'a lg_app::loadout::Enchantments,
    /// The suggested loadout's settings (what you aim for, the scope...).
    pub loadout: &'a mut lg_app::loadout::Settings,
    /// The app's settings file (`realmShark.properties`).
    pub props: &'a lg_app::properties::Properties,
    /// What the views ask for this frame: settings to save, things to do to the records.
    pub asks: &'a mut Vec<crate::window::Ask>,
}

impl Ctx<'_> {
    /// A setting to save (Java `PropertiesManager.setProperties`).
    pub fn set(&mut self, key: &str, value: &str) {
        self.asks.push(crate::window::Ask::Set(key.to_string(), value.to_string()));
    }
}

pub struct Profile {
    pub page: usize,
    pub(crate) quests: crate::quests::QuestsView,
    pub(crate) fame: crate::fame_bonuses::FameBonusesView,
    greeting: &'static str,
    /// The frame it was last drawn in, the account then and when the guild card was last asked for (Java loads it
    /// when shown, after logging in or out, every minute and after your uploads).
    last_pass: u64,
    last_account: String,
    guild_asked: i64,
}

impl Default for Profile {
    fn default() -> Self {
        let pick = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.subsec_nanos()) as usize;
        Profile {
            page: 0,
            quests: Default::default(),
            fame: Default::default(),
            greeting: GREETINGS[pick % GREETINGS.len()],
            last_pass: 0,
            last_account: String::new(),
            guild_asked: 0,
        }
    }
}

/// A drop of a collectible item (Java `DropRow`).
struct Drop {
    item: i32,
    bag: String,
    r#where: String,
    time: i64,
}

/// Java `CharactersView.ago`.
pub fn ago(now: i64, t: i64) -> String {
    let m = ((now - t) / 60_000).max(0);
    if m < 60 {
        format!("{m} min ago")
    } else if m < 60 * 24 {
        format!("{} h ago", m / 60)
    } else {
        format!("{} d ago", m / 60 / 24)
    }
}

/// Java's `NumberFormat.getIntegerInstance()` (English grouping).
pub fn num(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

pub(crate) fn duration(ms: i64) -> String {
    let m = ms / 60_000;
    if m < 60 { format!("{m}m") } else { format!("{}h {}m", m / 60, m % 60) }
}

pub(crate) fn clock(ms: i64) -> String {
    let s = ms / 1000;
    format!("{}:{:02}", s / 60, s % 60)
}

fn short_dps(v: f64) -> String {
    if v <= 0.0 {
        "-".into()
    } else if v >= 1000.0 {
        format!("{:.1}k", v / 1000.0)
    } else {
        num(v.round() as i64)
    }
}

fn base_bag(bag: &str) -> &str {
    bag.strip_prefix("Boosted ").unwrap_or(bag)
}

/// The bag's object id from its stored name ("White", "Boosted Orange").
pub(crate) fn bag_id(bag: &str) -> Option<i32> {
    if bag.is_empty() {
        return None;
    }
    let name = match bag.strip_prefix("Boosted ") {
        Some(b) => format!("B.{b}"),
        None => bag.to_string(),
    };
    lg_gamedata::LOOT_BAGS.iter().find(|(_, n)| *n == name).map(|(id, _)| *id)
}

/// Every recorded drop, newest first (Java `allDrops`).
fn all_drops(app: &App) -> Vec<Drop> {
    let mut out = Vec::new();
    for (item, e) in app.collection.all() {
        for f in e.history.iter().flatten() {
            if f.source == lg_app::collection::DROP
                && let Some(t) = app.zone.parse_local(&f.time)
            {
                out.push(Drop { item, bag: f.bag.clone(), r#where: f.r#where.clone(), time: t });
            }
        }
    }
    out.sort_by_key(|d| std::cmp::Reverse(d.time));
    out
}

/// The page buttons above the tab's pages (Java `Segmented` in `SubTabs`); the last one greyed out.
pub fn pages(ui: &mut Ui, p: &Palette, names: &[&str], selected: &mut usize, disabled: &[usize]) {
    let top = ui.cursor().min;
    if let Some(i) = widgets::segmented(ui, p, pos2(top.x + 7.0, top.y), 36.0, names, *selected, false, disabled) {
        *selected = i;
    }
    ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::hover());
}

impl Profile {
    pub fn show(&mut self, ui: &mut Ui, c: &mut Ctx, rarity: &crate::detail::Rarity) {
        let p = *c.p;
        let pass = ui.ctx().cumulative_pass_nr();
        let account = c.app.server.account();
        let shown = pass > self.last_pass + 1;
        if shown && c.app.server.profile_guild.stale
            || account != self.last_account
            || c.now - self.guild_asked >= 60_000
            || (self.guild_asked == 0)
        {
            self.guild_asked = c.now;
            c.asks.push(crate::window::Ask::Server(crate::window::ServerAsk::ProfileGuildLoad));
        }
        self.last_pass = pass;
        self.last_account = account;
        let all = ui.max_rect().shrink(8.0);
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(all).layout(egui::Layout::top_down(egui::Align::Min)));
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        // the pages as shown, left to right (`self.page` keeps their own numbers: 0 Overview, 1 Quests, 2 Fame Bonuses,
        // 3 Playbag, 4 Dungeon Stats)
        const ORDER: [usize; 5] = [0, 3, 1, 2, 4];
        const PAGES: [&str; 5] = ["Overview", "Playbag", "Quests", "Fame Bonuses", "Dungeon Stats"];
        let pages_at = ui.cursor().min + vec2(7.0, 0.0);
        let mut shown = ORDER.iter().position(|&k| k == self.page).unwrap_or(0);
        pages(&mut ui, &p, &PAGES, &mut shown, &[4]);
        self.page = ORDER[shown];
        // the tours point at the Overview, Fame Bonuses and Playbag buttons
        let tabs = widgets::segment_rects(ui.painter(), pages_at, 36.0, &PAGES, false);
        crate::guide::mark(&ui, "profile.page.overview", tabs[0]);
        crate::guide::mark(&ui, "profile.page.fame", tabs[3]);
        crate::guide::mark(&ui, "profile.page.playbag", tabs[1]);
        ui.add_space(8.0);
        let rest = ui.available_rect_before_wrap();
        // slid by where the pages stand, not their numbers
        let (mut ui, _) = widgets::section_slide(&mut ui, &p, shown, true, rest);
        match self.page {
            0 => {
                egui::ScrollArea::vertical().id_salt("profile-overview").show(&mut ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    let inner = ui.available_rect_before_wrap();
                    // Java's scroll bar takes 12 px at the right
                    let body =
                        egui::Rect::from_min_max(pos2(inner.left() + 20.0, inner.top() + 16.0), pos2(inner.right() - 32.0, inner.bottom()));
                    let mut b = ui.new_child(egui::UiBuilder::new().max_rect(body).layout(egui::Layout::top_down(egui::Align::Min)));
                    b.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    self.overview(&mut b, c, rarity);
                    b.add_space(20.0);
                    ui.allocate_exact_size(vec2(inner.width(), b.min_rect().height() + 16.0), Sense::hover());
                });
            }
            1 => {
                let body = ui.available_rect_before_wrap();
                self.quests.show(&mut ui, c, body);
            }
            2 => {
                let body = ui.available_rect_before_wrap();
                self.fame.show(&mut ui, c, body);
            }
            3 => {
                egui::ScrollArea::vertical().id_salt("profile-playbag").show(&mut ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    let inner = ui.available_rect_before_wrap();
                    let body =
                        egui::Rect::from_min_max(pos2(inner.left() + 20.0, inner.top() + 16.0), pos2(inner.right() - 32.0, inner.bottom()));
                    let mut b = ui.new_child(egui::UiBuilder::new().max_rect(body).layout(egui::Layout::top_down(egui::Align::Min)));
                    b.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    crate::playbag::page(&mut b, &p, c.app, c.props, c.icons);
                    b.add_space(20.0);
                    ui.allocate_exact_size(vec2(inner.width(), b.min_rect().height() + 16.0), Sense::hover());
                });
            }
            _ => {
                muted(&mut ui, "Coming soon.");
            }
        }
    }

    fn overview(&self, ui: &mut Ui, c: &mut Ctx, rarity: &crate::detail::Rarity) {
        let p = *c.p;
        let app = c.app;
        let now = c.now;
        let props = c.props;
        let since = now - DAY_MS;
        let drops = all_drops(app);
        let runs: Vec<&lg_app::dps_history::Run> = app.dps_history.runs.iter().filter(|r| !r.hidden).collect();
        let greeting = self.greeting;
        row(
            ui,
            &p,
            16.0,
            &mut *c.icons,
            vec![
                Box::new(|ui: &mut Ui, icons: &mut Icons| player_card(ui, &p, app, icons, props, now, greeting)),
                Box::new(|ui: &mut Ui, icons: &mut Icons| crate::profile_guild::guild_card(ui, &p, app, icons, props, rarity, now)),
            ],
        );
        ui.add_space(20.0);
        // the way to the missions you track
        crate::route::section(ui, &p, app, &mut *c.icons, props, now, &mut *c.asks);
        ui.add_space(20.0);
        heading(ui, &p, "Last 24 hours");
        ui.add_space(8.0);
        today_tiles(ui, &p, app, &runs, &drops, now, since);
        ui.add_space(20.0);
        row(
            ui,
            &p,
            16.0,
            &mut *c.icons,
            vec![
                Box::new(|ui: &mut Ui, icons: &mut Icons| recent_drops(ui, &p, app, icons, &drops, now)),
                Box::new(|ui: &mut Ui, icons: &mut Icons| recent_runs(ui, &p, app, icons, &runs, &drops)),
            ],
        );
        ui.add_space(20.0);
        row(
            ui,
            &p,
            16.0,
            &mut (),
            vec![
                Box::new(|ui: &mut Ui, _: &mut ()| top_dungeons(ui, &p, app)),
                Box::new(|ui: &mut Ui, _: &mut ()| exaltation(ui, &p, app, crate::focus::focused_char(app, props).map(|c| c.class_type))),
                Box::new(|ui: &mut Ui, _: &mut ()| {
                    heading(ui, &p, "Daily quests");
                    ui.add_space(6.0);
                    muted(ui, "Coming soon from the Loot Gobbler server.");
                }),
            ],
        );
    }
}

fn player_card(ui: &mut Ui, p: &Palette, app: &App, icons: &mut Icons, props: &lg_app::properties::Properties, now: i64, greeting: &str) {
    let chars = &app.characters;
    let name = chars.player_name.clone();
    // the greeting (soft) before the name (gold), one line in the head font at 56, smaller (to 28) if it does not fit
    let first = format!("{greeting},");
    let second = format!(" {}", name.as_deref().unwrap_or("stranger"));
    let room = ui.available_width();
    let painter = ui.painter().clone();
    let natural = crate::jtext::width(&painter, &format!("{first}{second}"), &widgets::head_px(56.0));
    let size = if natural <= room { 56.0 } else { (56.0 * room / natural).floor().max(28.0) };
    let f = widgets::head_px(size);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        label(ui, &first, &f, p.ink_soft);
        label(ui, &second, &f, p.gold);
    });
    if name.is_none() {
        muted(ui, "Start the sniffer and enter the game once to show your name.");
    }
    ui.add_space(14.0);

    let most = chars.most_played(now);
    let amulet = lg_app::amulet_saves::AmuletSaves::worn_recently(chars, app.world.data(), now) || amulet_saves(app, now) > 0;
    let top = ui.cursor().min;
    let full = ui.available_width();
    // the most played character at the left
    let mut left = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(egui::Rect::from_min_size(top, vec2(full, f32::INFINITY)))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    left.spacing_mut().item_spacing = vec2(0.0, 0.0);
    caption(&mut left, p, "MOST PLAYED CHARACTER");
    left.add_space(6.0);
    match most {
        None => {
            muted(&mut left, "Log in once so your character list is loaded.");
        }
        Some(m) => character_block(&mut left, p, app, icons, m, now),
    }
    let mut height = left.min_rect().height();
    if let Some(m) = most {
        let x = left.min_rect().right() + 32.0;
        let r = egui::Rect::from_min_size(pos2(x, top.y), vec2((top.x + full - x).max(0.0), f32::INFINITY));
        let mut col = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::top_down(egui::Align::Min)));
        col.spacing_mut().item_spacing = vec2(0.0, 0.0);
        if recent_exalts(&mut col, p, app, icons, m, now) {
            height = height.max(col.min_rect().height());
        }
    }
    // the maybe-showables at the right: the Amulet of Restoration
    if amulet {
        let n = amulet_saves(app, now);
        let w = 160.0;
        let r = egui::Rect::from_min_size(pos2(top.x + full - w, top.y), vec2(w, f32::INFINITY));
        let mut col = ui.new_child(egui::UiBuilder::new().max_rect(r).layout(egui::Layout::top_down(egui::Align::Center)));
        col.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let tex = icons.object(ui.ctx(), app.world.data(), AMULET, 56);
        widgets::icon(&mut col, tex.as_ref(), 56.0);
        col.add_space(4.0);
        let line1 = format!("saved you {n} time{}", if n == 1 { "" } else { "s" });
        label(&mut col, &line1, &text(18.0), p.ink_soft);
        label(&mut col, &format!("in the last {AMULET_DAYS} days"), &text(18.0), p.ink_soft);
        widgets::tip(
            ui,
            col.min_rect(),
            "amulet-saves",
            &format!("Your Amulet of Restoration kept you alive {n} time{} in the last {AMULET_DAYS} days", if n == 1 { "" } else { "s" }),
        );
        height = height.max(col.min_rect().height());
    }
    ui.allocate_exact_size(vec2(full, height), Sense::hover());

    if let Some(m) = most {
        ui.add_space(16.0);
        fame_gain(ui, p, app, icons, chars, m, now);
    }
    // suggestions of what to do next, two by two (their content comes later)
    ui.add_space(16.0);
    caption(ui, p, "WHAT YOU CAN DO");
    ui.add_space(6.0);
    let (gap, h) = (10.0, 64.0);
    let w = ((ui.available_width() - gap) / 2.0).floor();
    let top = ui.cursor().min;
    for k in 0..SUGGESTIONS {
        let (col, rw) = ((k % 2) as f32, (k / 2) as f32);
        let r = egui::Rect::from_min_size(pos2(top.x + col * (w + gap), top.y + rw * (h + gap)), vec2(w, h));
        match k {
            0 => optimization_box(ui, p, r),
            1 => fame_box(ui, p, app, props, icons, r),
            _ => suggestion(ui.painter(), p, r),
        }
    }
    let rows = SUGGESTIONS.div_ceil(2) as f32;
    ui.allocate_exact_size(vec2(2.0 * w + gap, rows * (h + gap) - gap), Sense::hover());
    // statistics worth knowing, two by two as the suggestions
    ui.add_space(16.0);
    caption(ui, p, "NICE TO KNOW");
    ui.add_space(6.0);
    nice_to_know(ui, p, app, now, w, gap);
    // the Newcomer's Guide frames all of the card
    let m = ui.max_rect();
    crate::guide::mark(
        ui,
        "profile.overview",
        egui::Rect::from_min_max(pos2(m.left() - 18.0, m.top() - 14.0), pos2(m.right() + 18.0, ui.min_rect().bottom() + 14.0)),
    );
}

const EXALT_DAYS: i64 = 7;
const EXALT_CLASSES: usize = 8;
/// Potion sprites by stat (Java `ClassesView.STAT_POTION`), and the stats in the order shown (life first).
const STAT_POTION: [i32; 8] = [0xae9, 0xaea, 0xa1f, 0xa20, 0xa21, 0xa4c, 0xa34, 0xa35];
const EXALT_POTION: [usize; 8] = [5, 4, 6, 7, 3, 2, 1, 0];
const ORDER: [usize; 8] = [7, 6, 5, 4, 1, 0, 2, 3]; // life, mana, att, def, spd, dex, vit, wis

/// The exaltation progress classes got in the last days (Java `recentExalts`): your most played class first, then
/// the most progress; a class sprite and per stat "Nx" with its potion. False when no class got any.
fn recent_exalts(ui: &mut Ui, p: &Palette, app: &App, icons: &mut Icons, most: &Char, now: i64) -> bool {
    let since = now - EXALT_DAYS * DAY_MS;
    let cap = *lg_app::exalt_store::THRESHOLDS.last().expect("thresholds");
    let data = app.world.data();
    let mut gained: Vec<(i32, [i32; 8])> = Vec::new();
    for cls in &data.classes {
        let Some(progress) = app.exalts.progress(cls.id) else { continue };
        let mut got = [0; 8];
        for (stat, g) in got.iter_mut().enumerate().take(progress.len().min(8)) {
            let then = app.exalts.progress_at(&app.dungeon_visits, cls.id, stat as i32, since);
            *g = (progress[stat].min(cap) - then.min(cap)).max(0);
        }
        if got.iter().sum::<i32>() > 0 {
            gained.push((cls.id, got));
        }
    }
    if gained.is_empty() {
        return false;
    }
    gained.sort_by_key(|(id, got)| (*id != most.class_type, -got.iter().sum::<i32>()));
    let start = ui.cursor().min;
    let head = caption(ui, p, &format!("EXALTATIONS ({EXALT_DAYS} DAYS)"));
    if ui
        .interact(head.rect, ui.scope_id().with("open-classes"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Open the Classes page")
        .clicked()
    {
        crate::window::open_later(ui.ctx(), "Characters:classes");
    }
    ui.add_space(4.0);
    // Java `DpsLoggerView.EXALT_STATS`
    const STAT_NAMES: [&str; 8] = ["DEX", "SPD", "VIT", "WIS", "DEF", "ATT", "MP", "HP"];
    for (k, (id, got)) in gained.iter().take(EXALT_CLASSES).enumerate() {
        // the characters a little apart from each other
        if k > 0 {
            ui.add_space(8.0);
        }
        let row = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let tex = icons.object(ui.ctx(), data, *id, 32);
            widgets::icon(ui, tex.as_ref(), 32.0);
            ui.add_space(10.0);
            let mut shown = 0;
            for stat in ORDER {
                if got[stat] <= 0 {
                    continue;
                }
                if shown > 0 {
                    ui.add_space(12.0);
                }
                label(ui, &format!("{}x", got[stat]), &text(18.0), p.ink);
                ui.add_space(3.0);
                let tex = icons.object(ui.ctx(), data, STAT_POTION[EXALT_POTION[stat]], 20);
                widgets::icon(ui, tex.as_ref(), 20.0);
                shown += 1;
            }
        });
        // click: the class in Classes, its progress on hover
        let name = data.classes.iter().find(|k| k.id == *id).map_or(String::new(), |k| k.name.clone());
        let mut tip = format!("{name}  ·  exaltation progress in the last {EXALT_DAYS} days:");
        for stat in ORDER {
            if got[stat] > 0 {
                tip += &format!("\n{} +{}", STAT_NAMES[stat], got[stat]);
            }
        }
        tip += "\nclick to open it in Classes";
        if ui
            .interact(row.response.rect, ui.scope_id().with(("open-class", *id)), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(tip)
            .clicked()
        {
            crate::window::open_later(ui.ctx(), format!("Characters:class:{id}"));
        }
    }
    let _ = start;
    true
}

fn amulet_saves(app: &App, now: i64) -> usize {
    app.amulet_saves.count_since(now - AMULET_DAYS * DAY_MS)
}

/// The character's skin, class, stats maxed and fame (Java `characterBlock`).
fn character_block(ui: &mut Ui, p: &Palette, app: &App, icons: &mut Icons, c: &Char, now: i64) {
    let block = ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let id = if c.skin > 0 { c.skin } else { c.class_type };
        let tex = icons.skin(ui.ctx(), app.world.data(), id, c.tex1, c.tex2, 96);
        widgets::icon(ui, tex.as_ref(), 96.0);
        ui.add_space(18.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            label(ui, &format!("{}   {}/8", c.class_name, c.stats_maxed), &text(30.0), p.ink);
            let progress = if c.level < 20 { format!("Level {}", c.level) } else { format!("{} Fame", num(c.fame)) };
            label(ui, &progress, &text(22.0), p.gold);
            if Characters::gained_today(c, now) == 0 {
                let t = if c.last_played == 0 { "Not played yet".to_string() } else { format!("Last played {}", ago(now, c.last_played)) };
                muted(ui, &t);
            }
        });
    });
    crate::guide::mark(ui, "profile.character", block.response.rect);
    // click: the character in the Characters tab
    if ui
        .interact(block.response.rect, ui.scope_id().with(("open-char", c.char_id)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Open in Characters")
        .clicked()
    {
        crate::window::open_later(ui.ctx(), format!("Characters:{}", c.char_id));
    }
}

/// The fame all characters gained in the last 24 hours, at the right, its chart with the dungeons played in it, and
/// which characters it is made of (Java `fameGain`).
fn fame_gain(ui: &mut Ui, p: &Palette, app: &App, icons: &mut Icons, chars: &Characters, most: &Char, now: i64) {
    let mut gainers: Vec<&Char> = chars.all().filter(|o| Characters::gained_today(o, now) > 0).collect();
    gainers.sort_by_key(|o| -Characters::gained_today(o, now));
    let gain: i64 = gainers.iter().map(|o| Characters::gained_today(o, now)).sum();
    let color = if gain > 0 { fixed::GREEN } else { fixed::MUTED };
    widgets::label_right(ui, &format!("+{} fame", num(gain)), &text(20.0), color, 24.0)
        .on_hover_text("Fame gained by all your characters in the last 24 hours");
    let hour: i64 = gainers.iter().flat_map(|o| Characters::sessions(o, now - 3_600_000)).map(|s| s.gained).sum();
    if hour > 0 {
        widgets::label_right(ui, &format!("+{} last hour", num(hour)), &text(18.0), p.gold, 24.0)
            .on_hover_text("Fame gained in the last hour");
    }
    let since = now - DAY_MS;
    let points = crate::characters::combined_gain(if gainers.is_empty() { std::slice::from_ref(&most) } else { &gainers }, since);
    if points.len() > 1 {
        ui.add_space(6.0);
        fame_graph(ui, p, app, icons, &points, now);
    }
    if !gainers.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
            for (i, o) in gainers.iter().enumerate() {
                let t = format!("{}{} +{}", if i == 0 { "" } else { "     " }, o.class_name, num(Characters::gained_today(o, now)));
                let l = label(ui, &t, &widgets::small(), if i == 0 { p.gold } else { fixed::MUTED });
                if ui
                    .interact(l.rect, ui.scope_id().with(("gainer", o.char_id)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(format!("Open this {} in Characters", o.class_name))
                    .clicked()
                {
                    crate::window::open_later(ui.ctx(), format!("Characters:{}", o.char_id));
                }
            }
        });
    }
}

/// Fame over the last 24 hours as a thin step line on a base line (Java `ProfileView.FameGraph`): stretches of an
/// hour or more without a change cut out to a narrow break, and every dungeon above the line where you left it, the
/// same dungeon several times in a row as one portal with "3x" before it (click: that dungeon under Battles).
fn fame_graph(ui: &mut Ui, p: &Palette, app: &App, icons: &mut Icons, points: &[(i64, i64)], now: i64) {
    use crate::charts::{Timeline, changes, fame_in, gap};
    // GAP: the room between a portal and the line below it; AXIS: room for the break times
    const BREAK: f32 = 26.0;
    const ICON: f32 = 24.0;
    const GAP: f32 = 7.0;
    const TOP: f32 = ICON + 16.0 + GAP + 4.0;
    const AXIS: f32 = 15.0;
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0 + TOP + AXIS), Sense::click());
    let painter = ui.painter().clone();
    let Some(&(from, _)) = points.first() else { return };
    let tl = Timeline::new(&changes(points), from, now, BREAK);
    let (left, right) = (r.left() + 2.0, r.right() - 2.0);
    let h = r.height() - 4.0 - AXIS;
    let hi = points.iter().map(|q| q.1).max().unwrap_or(1).max(1);
    let y_of = |v: i64| r.top() + h - v.max(0) as f32 * (h - 4.0 - TOP) / hi as f32 - 2.0;
    let breaks = tl.breaks(left, right);
    // the lines leave the cut-out stretches empty: drawn piece by piece between them
    let mut pieces = Vec::new();
    let mut x0 = r.left();
    for &(_, _, cx) in &breaks {
        pieces.push((x0, cx.round() - BREAK / 2.0 + 3.0));
        x0 = cx.round() + BREAK / 2.0 - 3.0;
    }
    pieces.push((x0, r.right()));
    let gold = p.gold;
    let mut line = Vec::new();
    for (i, &(t, v)) in points.iter().enumerate() {
        let x = tl.x(t, left, right).round();
        if let Some(&last) = line.last() {
            let last: egui::Pos2 = last;
            line.push(pos2(x, last.y));
        }
        line.push(pos2(x, y_of(v)));
        if i + 1 == points.len() {
            // fame stays until now
            line.push(pos2(tl.x(now, left, right).round(), y_of(v)));
        }
    }
    for &(a, b) in &pieces {
        let clipped = painter.with_clip_rect(Rect::from_min_max(pos2(a, r.top()), pos2(b, r.bottom())));
        clipped.rect_filled(Rect::from_min_max(pos2(r.left(), r.top() + h + 2.0), pos2(r.right(), r.top() + h + 4.0)), 0.0, p.line);
    }
    // the fame line runs on through the cut-outs: one line
    painter.add(egui::Shape::line(line.clone(), egui::Stroke::new(2.5, gold)));
    // the line's highest point (smallest y) in every pixel column, so the dungeons sit evenly above it
    let w = r.width().max(1.0) as usize;
    let mut line_top = vec![f32::INFINITY; w];
    for s in line.windows(2) {
        let (a, b) = (s[0], s[1]);
        let (c0, c1) = (((a.x.min(b.x) - r.left()).max(0.0)) as usize, ((a.x.max(b.x) - r.left()).max(0.0)) as usize);
        for c in line_top.iter_mut().take(c1.min(w - 1) + 1).skip(c0) {
            *c = c.min(a.y.min(b.y));
        }
    }
    // the cut-out stretches: two slashes on the base line and how long it was below
    let small = text(12.0);
    let mut tip: Option<String> = None;
    let hover = resp.hover_pos();
    // the mouse anywhere on this page (an open stack's panel reaches out above the graph)
    let free = ui.ctx().pointer_hover_pos().filter(|q| ui.ctx().layer_id_at(*q) == Some(ui.layer_id()) && ui.clip_rect().contains(*q));
    let click_out = !resp.hovered() && free.is_some() && ui.input(|i| i.pointer.primary_clicked());
    for &(a, b, cx) in &breaks {
        let cx = cx.round();
        let base = r.top() + h;
        for dx in [-3.0, 2.0] {
            painter.line_segment([pos2(cx + dx - 2.0, base + 5.0), pos2(cx + dx + 2.0, base - 3.0)], egui::Stroke::new(1.3, fixed::MUTED));
        }
        let t = gap(b - a);
        let tw = crate::jtext::width(&painter, &t, &small);
        let tx = (cx - tw / 2.0).min(r.right() - tw).max(r.left());
        crate::jtext::draw(&painter, pos2(tx, base + 7.0), egui::Align2::LEFT_TOP, &t, &small, fixed::MUTED);
        if hover.is_some_and(|q| (q.x - cx).abs() <= BREAK / 2.0) {
            tip = Some(format!("No fame for {} (left out)", gap(b - a)));
        }
    }
    // the dungeons, the same one several times in a row as one group
    let mut visits: Vec<&lg_app::dungeon_visits::Visit> =
        app.dungeon_visits.visits.iter().chain(app.dungeon_visits.current.iter()).collect();
    visits.sort_by_key(|v| v.start);
    let end_of = |v: &lg_app::dungeon_visits::Visit| if v.duration_ms > 0 { v.start + v.duration_ms } else { now };
    let mut groups: Vec<Vec<&lg_app::dungeon_visits::Visit>> = Vec::new();
    for v in visits {
        if v.hidden || end_of(v) < tl.from || v.start > now {
            continue;
        }
        match groups.last_mut() {
            Some(g) if g[0].dungeon == v.dungeon => g.push(v),
            _ => groups.push(vec![v]),
        }
    }
    let count_f = text(16.0);
    let data = app.world.data();
    // every group: its portal where you left (inside the graph), what it gave, who of your guild was with you
    let mut members: Vec<Member> = Vec::new();
    let runs: Vec<Vec<&lg_app::dungeon_visits::Visit>> = groups.iter().flat_map(|g| g.iter().map(|v| vec![*v])).collect();
    for group in &runs {
        let (first, last) = (group[0], group[group.len() - 1]);
        let Some(icon) = data.dungeons.portal_by_name.get(&first.dungeon).and_then(|id| icons.fitted(ui.ctx(), data, *id, 64, ICON as u32))
        else {
            continue;
        };
        let end = end_of(last).min(tl.to);
        let gained: i64 = group.iter().filter_map(|v| fame_in(points, v.start, end_of(v))).sum();
        let x = tl.x(end, left, right).round().clamp(left + ICON / 2.0, right - ICON / 2.0);
        // the guildmates' characters (of all the group's runs), in their look then
        let mut mates: Vec<(String, i32, i32, i32, i32)> = Vec::new();
        for v in group {
            let current = app.dungeon_visits.current.as_ref().is_some_and(|c| c.start == v.start);
            let run = if current { app.dps_history.live.as_ref() } else { lg_app::dungeon_visits::run_of(v, &app.dps_history) };
            let fought = app.server.mates.fought(run, &v.dungeon);
            if fought.is_empty() {
                continue;
            }
            let key = format!("{}/{}", v.dungeon, v.start);
            if !current && !app.server.mates.looks.contains_key(&key) {
                crate::window::ask_later(
                    ui.ctx(),
                    crate::window::Ask::Server(crate::window::ServerAsk::RunLooks(v.dungeon.clone(), v.start, v.duration_ms)),
                );
            }
            for m in app.server.mates.with(&key, &fought, &data.items.transform_skins) {
                if !mates.iter().any(|x| x.0.eq_ignore_ascii_case(&m.0)) {
                    mates.push(m);
                }
            }
        }
        let mut mate_icons = Vec::new();
        let mut with = Vec::new();
        for (name, class, skin, t1, t2) in &mates {
            mate_icons.push(icons.skin(ui.ctx(), data, if *skin > 0 { *skin } else { *class }, *t1, *t2, MATE as u32));
            let cls = data.classes.iter().find(|k| k.id == *class).map_or(String::new(), |k| format!(" ({})", k.name));
            with.push(format!("{name}{cls}"));
        }
        let tip = format!(
            "{}{}:  +{} fame{}  ·  {}",
            if group.len() > 1 { format!("{}x ", group.len()) } else { String::new() },
            first.dungeon,
            num(gained),
            if with.is_empty() { String::new() } else { format!("  ·  with {}", with.join(", ")) },
            if group.len() > 1 { "click to open the last one in Battles" } else { "click to open it in Battles" }
        );
        members.push(Member {
            start: first.start,
            open: last.start,
            n: group.len(),
            x,
            icon,
            mates: mate_icons,
            tip,
            dungeon: first.dungeon.clone(),
        });
    }
    // the portals spread over the graph, each near where you left; the same dungeon run again right after, or ones at
    // about the same time, make a stack (its latest on top, the others peeking out), which folds open upwards on
    // hover; a portal under the mouse grows (as in a dock)
    const SP: f32 = ICON + 6.0;
    let mut stacks: Vec<std::ops::Range<usize>> = Vec::new();
    for i in 0..members.len() {
        match stacks.last_mut() {
            Some(s) if members[i].dungeon == members[s.end - 1].dungeon || members[i].x - members[s.end - 1].x < ICON * 0.6 => {
                s.end = i + 1
            }
            _ => stacks.push(i..i + 1),
        }
    }
    // more than fit side by side: the two closest in time become one stack, until they fit
    let room = ((right - left) / SP).floor().max(1.0) as usize;
    while stacks.len() > room {
        let apart = |k: usize| members[stacks[k + 1].start].x - members[stacks[k].end - 1].x;
        let Some(k) = (0..stacks.len() - 1).min_by(|a, b| apart(*a).total_cmp(&apart(*b))) else { break };
        let next = stacks.remove(k + 1);
        stacks[k].end = next.end;
    }
    // where each stands: at its time, pushed right past the one before, then back left from the graph's end
    let mut px: Vec<f32> = stacks.iter().map(|s| members[s.end - 1].x).collect();
    let (lo, hi) = (left + ICON / 2.0, right - ICON / 2.0);
    for k in 0..px.len() {
        let min = if k == 0 { lo } else { px[k - 1] + SP };
        px[k] = px[k].max(min);
    }
    for k in (0..px.len()).rev() {
        let max = if k + 1 == px.len() { hi } else { px[k + 1] - SP };
        px[k] = px[k].min(max);
    }
    let rest_y = |x: f32| {
        let (x0, x1) = (x - ICON / 2.0 - 6.0, x + ICON / 2.0);
        let (c0, c1) = (((x0 - r.left()).max(0.0) as usize).min(w - 1), ((x1 - r.left()).max(0.0) as usize).min(w - 1));
        let mut under = line_top[c0..=c1].iter().copied().fold(f32::INFINITY, f32::min);
        if !under.is_finite() {
            under = r.top() + h;
        }
        (under - ICON - GAP).max(r.top() + 18.0)
    };
    // an open stack's panel, right above it: its runs side by side, in up to three rows, as wide as the graph allows
    // (room for the guildmates above a portal when any has them); and each run's cell in it, oldest first
    let cell_w = ICON + 10.0;
    let cell_h_of =
        |s: &std::ops::Range<usize>| ICON + 8.0 + if members[s.clone()].iter().any(|m| !m.mates.is_empty()) { MATE + 1.0 } else { 0.0 };
    let panel_of = |s: &std::ops::Range<usize>, x: f32, y: f32| {
        let n = s.len();
        let fit = (((r.width() - 16.0) / cell_w).floor() as usize).max(1);
        let cols = n.min(fit).max(n.div_ceil(3)).min(fit);
        let rows = n.div_ceil(cols);
        let (pw, ph) = (cols as f32 * cell_w + 12.0, rows as f32 * cell_h_of(s) + 10.0);
        let cx = x.clamp(r.left() + pw / 2.0, r.right() - pw / 2.0);
        // its bottom a little over the stack (over the older ones peeking out)
        let bottom = y - 10.0;
        (Rect::from_min_max(pos2(cx - pw / 2.0, bottom - ph), pos2(cx + pw / 2.0, bottom)), cols)
    };
    let cell_of = |s: &std::ops::Range<usize>, panel: Rect, cols: usize, k: usize| {
        let ch = cell_h_of(s);
        let (c, row) = ((k % cols) as f32, (k / cols) as f32);
        // the last row centred when not full
        let in_row = if (k / cols + 1) * cols > s.len() { s.len() - (k / cols) * cols } else { cols };
        let row_w = in_row as f32 * cell_w;
        let left = panel.center().x - row_w / 2.0;
        pos2(left + c * cell_w + cell_w / 2.0, panel.top() + 5.0 + row * ch + ch - 4.0 - ICON)
    };
    let dock_id = ui.scope_id().with("fame-dock");
    let was_open: Option<i64> = ui.data(|d| d.get_temp(dock_id)).flatten();
    let mut open: Option<i64> = None;
    for (s, &x) in stacks.iter().zip(&px).filter(|(s, _)| s.len() > 1) {
        let y = rest_y(x);
        let key = members[s.start].start;
        let rest = Rect::from_min_max(pos2(x - ICON / 2.0 - 6.0, y - 8.0), pos2(x + ICON / 2.0, y + ICON));
        // kept open only over the panel, the stack, or the strip between the two (not the empty corners of their
        // bounding box: it closes as soon as the mouse is off them)
        let panel = panel_of(s, x, y).0;
        let bridge = Rect::from_min_max(pos2(rest.left(), panel.bottom() - 2.0), pos2(rest.right(), rest.top() + 2.0));
        let keep = was_open == Some(key) && free.is_some_and(|q| panel.expand(2.0).contains(q) || rest.contains(q) || bridge.contains(q));
        if keep || hover.is_some_and(|q| rest.contains(q)) {
            open = Some(key);
        }
    }
    ui.data_mut(|d| d.insert_temp(dock_id, open));
    let mut clicked: Option<i64> = None;
    let mut opening = Vec::new();
    for (s, &x) in stacks.iter().zip(&px) {
        let key = members[s.start].start;
        // opening and closing alike: it fades and folds back towards the stack, which stays on the line
        let t = ui.ctx().animate_bool_with_time(dock_id.with(key), open == Some(key), 0.2);
        if t > 0.0 && s.len() > 1 {
            opening.push((s.clone(), x, t));
        }
        let y = rest_y(x);
        // the mouse near it, in its row (and no stack open): it grows, the nearer the more
        let near = hover.filter(|q| (open.is_none() || open == Some(key)) && q.y > y - ICON && q.y < y + ICON + 6.0);
        let goal = near.map_or(1.0, |q| 1.0 + 0.3 * (-((q.x - x) / SP).powi(2)).exp());
        let mag = ui.ctx().animate_value_with_time(dock_id.with(("mag", key)), goal, 0.08);
        let size = ICON * mag;
        // the stack: the older ones peeking out behind the latest
        let top = &members[s.end - 1];
        let behind = (s.len() - 1).min(2);
        for j in (1..=behind).rev() {
            let m = &members[s.end - 1 - j];
            let at = Rect::from_min_size(pos2(x - size / 2.0 - 3.0 * j as f32, y + ICON - size - 3.0 * j as f32), vec2(size, size));
            painter.image(m.icon.id(), at, uv(), Color32::from_gray(140));
        }
        let at = Rect::from_min_size(pos2(x - size / 2.0, y + ICON - size), vec2(size, size));
        let hit = portal(&painter, top, at, &count_f, gold);
        if s.len() == 1 && hover.is_some_and(|q| hit.contains(q)) {
            tip = Some(top.tip.clone());
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            if resp.clicked() {
                clicked = Some(top.open);
            }
        }
    }
    if hover.is_some() || open.is_some() {
        // the growing follows the mouse
        ui.ctx().request_repaint();
    }
    // the open (or opening, or closing) stacks over the rest: folded open in a panel above, the one under the mouse a
    // little bigger
    for (s, x, t) in opening {
        let y = rest_y(x);
        let (panel, cols) = panel_of(&s, x, y);
        // eased, fading with it
        let e = 1.0 - (1.0 - t) * (1.0 - t);
        let mut faded = painter.clone();
        faded.set_opacity(t);
        let ground = Color32::from_rgb(p.header.r(), p.header.g(), p.header.b());
        let grown = Rect::from_center_size(
            panel.center() + (pos2(x, y) - panel.center()) * (1.0 - e) * 0.6,
            vec2(panel.width() * (0.5 + 0.5 * e), panel.height() * (0.5 + 0.5 * e)),
        );
        faded.rect(grown, 6.0, ground, egui::Stroke::new(1.0, p.gold.gamma_multiply(0.6)), egui::StrokeKind::Inside);
        let ch = cell_h_of(&s);
        for (k, i) in s.clone().enumerate() {
            let m = &members[i];
            let c = cell_of(&s, panel, cols, k);
            let cell = Rect::from_min_max(pos2(c.x - cell_w / 2.0, c.y + ICON + 4.0 - ch), pos2(c.x + cell_w / 2.0, c.y + ICON + 4.0));
            let under = t > 0.99 && free.is_some_and(|q| cell.contains(q));
            let mag = ui.ctx().animate_value_with_time(dock_id.with(("cell", m.start)), if under { 1.2 } else { 1.0 }, 0.08);
            let size = ICON * (0.6 + 0.4 * e) * mag;
            // from near the stack out to its cell
            let at_x = c.x + (x - c.x) * (1.0 - e) * 0.6;
            let at_y = c.y + (y - c.y) * (1.0 - e) * 0.6;
            let at = Rect::from_min_size(pos2(at_x - size / 2.0, at_y + ICON - size), vec2(size, size));
            portal(&faded, m, at, &count_f, gold);
            if under {
                tip = Some(m.tip.clone());
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                if resp.clicked() || click_out {
                    clicked = Some(m.open);
                }
            }
        }
    }
    if resp.hovered() {
        let _ = resp.on_hover_text(tip.unwrap_or_else(|| "Fame gained over the last 24 hours".into()));
    } else if let Some(t) = tip {
        // over the panel, outside the graph
        resp.show_tooltip_text(t);
    }
    if let Some(start) = clicked {
        crate::window::open_later(ui.ctx(), format!("Battles:visit:{start}"));
    }
}

/// The size of a guildmate's character above a portal.
const MATE: f32 = 16.0;

/// One portal of the fame graph (one dungeon, or the same one several times in a row).
struct Member {
    start: i64,
    /// The visit a click opens: the group's last.
    open: i64,
    n: usize,
    x: f32,
    icon: egui::TextureHandle,
    mates: Vec<Option<egui::TextureHandle>>,
    tip: String,
    dungeon: String,
}

fn uv() -> Rect {
    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))
}

/// A portal in `at`: its count ("3x") in gold in the middle, the guildmates with you side by side right above it.
/// Gives the area it covers.
fn portal(painter: &egui::Painter, m: &Member, at: Rect, count_f: &egui::FontId, gold: Color32) -> Rect {
    painter.image(m.icon.id(), at, uv(), Color32::WHITE);
    if m.n > 1 {
        let count = format!("{}x", m.n);
        let c = at.center();
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
            crate::jtext::draw(painter, c + vec2(dx, dy), egui::Align2::CENTER_CENTER, &count, count_f, Color32::BLACK);
        }
        crate::jtext::draw(painter, c, egui::Align2::CENTER_CENTER, &count, count_f, gold);
    }
    if m.mates.is_empty() {
        return at;
    }
    let mut mx = at.center().x - m.mates.len() as f32 * MATE / 2.0;
    let my = at.top() - MATE - 1.0;
    for t in m.mates.iter().flatten() {
        painter.image(t.id(), Rect::from_min_size(pos2(mx, my), vec2(MATE, MATE)), uv(), Color32::WHITE);
        mx += MATE;
    }
    at.union(Rect::from_min_size(pos2(at.center().x - m.mates.len() as f32 * MATE / 2.0, my), vec2(m.mates.len() as f32 * MATE, MATE)))
}

/// One number with its caption and a line below (Java `tile`).
/// "Nice to know": the span the "(+x)" counts the new ones over.
const FRESH_MS: i64 = 3 * 24 * 3600 * 1000;
/// How many suggestion boxes the overview shows.
const SUGGESTIONS: usize = 4;

/// "Nice to know": the cheaters seen in the last week and the dungeons that looked duped in it, each a bar of the
/// potential ones and the sure ones (cheaters orange and red, dupes lavender and purple); hovered, who and which. A click shows them under Battles.
fn nice_to_know(ui: &mut Ui, p: &Palette, app: &App, now: i64, w: f32, gap: f32) {
    use lg_app::suspects::{Level, WEEK_MS, counts};
    let since = now - WEEK_MS;
    let cheaters = crate::suspects::cheaters(ui.ctx(), app);
    let (pc, sc) = counts(cheaters.values().filter(|s| s.last >= since).map(|s| &s.level));
    // new in the last 3 days: became a potential cheater or a cheater then
    let fresh = now - FRESH_MS;
    let (pc_new, sc_new) = counts(cheaters.values().filter(|s| s.last >= since && s.since >= fresh).map(|s| &s.level));
    let dupes = crate::suspects::dupes(ui.ctx(), app);
    let recent: Vec<&Level> = app.dungeon_visits.visits.iter().filter(|v| v.start >= since).filter_map(|v| dupes.get(&v.start)).collect();
    let (pd, sd) = counts(recent);
    // who and what, for the tooltips: the sure ones first
    let mut who: Vec<(&Level, &str)> = cheaters.values().filter(|s| s.last >= since).map(|s| (&s.level, s.name.as_str())).collect();
    who.sort_by(|a, b| b.0.cmp(a.0).then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase())));
    let who: Vec<String> = who
        .iter()
        .map(|(l, n)| {
            let reported = cheaters.get(&n.to_lowercase()).is_some_and(|s| s.reported);
            format!(
                "{n}{}",
                if reported {
                    "  (reported)"
                } else if **l == Level::Sure {
                    "  (cheater)"
                } else {
                    ""
                }
            )
        })
        .collect();
    let mut where_: Vec<(String, usize, usize)> = Vec::new();
    for v in app.dungeon_visits.visits.iter().filter(|v| v.start >= since) {
        let Some(l) = dupes.get(&v.start) else { continue };
        let i = where_.iter().position(|w| w.0 == v.dungeon).unwrap_or_else(|| {
            where_.push((v.dungeon.clone(), 0, 0));
            where_.len() - 1
        });
        if *l == Level::Sure {
            where_[i].2 += 1;
        } else {
            where_[i].1 += 1;
        }
    }
    where_.sort_by_key(|w| std::cmp::Reverse((w.2, w.1)));
    let where_: Vec<String> = where_
        .iter()
        .map(|(d, pot, sure)| {
            let mut parts = Vec::new();
            if *sure > 0 {
                parts.push(format!("{sure} dupe{}", if *sure == 1 { "" } else { "s" }));
            }
            if *pot > 0 {
                parts.push(format!("{pot} pot. dupe{}", if *pot == 1 { "" } else { "s" }));
            }
            format!("{d}: {}", parts.join(", "))
        })
        .collect();
    let h = 64.0;
    let top = ui.cursor().min;
    let boxes = [
        (
            "Cheaters in the last week",
            pc,
            sc,
            "potential cheater",
            "cheater",
            Some(if sc > 0 { "Battles:cheaters" } else { "Battles:potential" }),
            who,
            Some((pc_new, sc_new)),
        ),
        ("Duped dungeons in the last week", pd, sd, "potential dupe", "dupe", Some("Battles:dupes"), where_, None),
    ];
    for (k, (title, potential, sure, one, other, open, names, fresh_n)) in boxes.into_iter().enumerate() {
        let r = egui::Rect::from_min_size(pos2(top.x + k as f32 * (w + gap), top.y), vec2(w, h));
        crate::guide::mark(ui, if k == 0 { "profile.nice.cheaters" } else { "profile.nice.dupes" }, r);
        let resp = ui.interact(r, ui.scope_id().with(("nice", k)), Sense::click());
        let lit = open.is_some() && resp.hovered();
        let painter = ui.painter();
        painter.rect(r, 0.0, p.header, egui::Stroke::new(1.0, if lit { p.gold_hover } else { p.line }), egui::StrokeKind::Inside);
        crate::jtext::draw(
            painter,
            pos2(r.left() + 14.0, r.top() + 10.0),
            egui::Align2::LEFT_TOP,
            title,
            &text(18.0),
            if lit { p.gold } else { p.ink },
        );
        // the bar: the potential ones, then the sure ones, side by side by their share
        let bar = egui::Rect::from_min_max(pos2(r.left() + 14.0, r.bottom() - 22.0), pos2(r.right() - 14.0, r.bottom() - 10.0));
        painter.rect_filled(bar, 3.0, Color32::from_black_alpha(70));
        let total = potential + sure;
        let (lav, pur) = crate::suspects::colours(if k == 0 { "CHEATER" } else { "DUPE" });
        if total > 0 {
            let split = bar.left() + bar.width() * potential as f32 / total as f32;
            if potential > 0 {
                painter.rect_filled(egui::Rect::from_min_max(bar.min, pos2(split, bar.bottom())), 3.0, lav);
            }
            if sure > 0 {
                painter.rect_filled(egui::Rect::from_min_max(pos2(split, bar.top()), bar.max), 3.0, pur);
            }
        }
        // the counts at the right of the title, each in its colour
        let f = text(16.0);
        let mut x = r.right() - 14.0;
        let (pn, sn) = fresh_n.unwrap_or((0, 0));
        for (n, new, c) in [(sure, sn, pur), (potential, pn, lav)] {
            // the new ones of the last 3 days after the count, softer
            if new > 0 {
                let t = crate::jtext::draw(
                    painter,
                    pos2(x, r.top() + 12.0),
                    egui::Align2::RIGHT_TOP,
                    &format!("(+{new})"),
                    &f,
                    c.gamma_multiply(0.75),
                );
                x = t.left() - 4.0;
            }
            let t = crate::jtext::draw_bold(painter, pos2(x, r.top() + 12.0), egui::Align2::RIGHT_TOP, &n.to_string(), &f, c);
            x = t.left() - 10.0;
        }
        let plural = |n: usize, s: &str| format!("{n} {s}{}", if n == 1 { "" } else { "s" });
        let mut tip = if total == 0 {
            "None seen in the last 7 days".to_string()
        } else {
            format!("{} and {} in the last 7 days", plural(potential, one), plural(sure, other))
        };
        if let Some((pn, sn)) = fresh_n.filter(|(a, b)| a + b > 0) {
            tip += &format!(", {} new in the last 3 days", pn + sn);
        }
        // the names (or dungeons), up to 15
        const NAMES: usize = 15;
        for n in names.iter().take(NAMES) {
            tip += &format!(
                "
  {n}"
            );
        }
        if names.len() > NAMES {
            tip += &format!(
                "
  and {} more",
                names.len() - NAMES
            );
        }
        if open.is_some() {
            tip += "
Click: show them under Battles";
        }
        widgets::tip(ui, r, ("nice-tip", k), &tip);
        if let Some(spec) = open {
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                crate::window::open_later(ui.ctx(), spec.to_string());
            }
        }
    }
    ui.allocate_exact_size(vec2(2.0 * w + gap, h), Sense::hover());
}

/// The first suggestion box: Inventory Optimization (the optimization icon); a click opens Inventory > Items.
fn optimization_box(ui: &Ui, p: &Palette, r: egui::Rect) {
    crate::guide::mark(ui, "profile.optimization", r);
    let resp = ui
        .interact(r, ui.scope_id().with("suggest-optimization"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("What to feed, craft and forge: your items looked through");
    let painter = ui.painter();
    let lit = resp.hovered();
    painter.rect(
        r,
        0.0,
        if lit { p.paper } else { p.header },
        egui::Stroke::new(1.0, if lit { p.gold } else { p.line }),
        egui::StrokeKind::Inside,
    );
    widgets::optimize_icon(painter, egui::pos2(r.left() + 30.0, r.center().y), 34.0, p.gold);
    crate::jtext::draw(
        painter,
        egui::pos2(r.left() + 66.0, r.center().y),
        egui::Align2::LEFT_CENTER,
        "Inventory Optimization",
        &widgets::head_px(24.0),
        if lit { p.gold } else { p.ink },
    );
    if resp.clicked() {
        crate::window::open_later(ui.ctx(), "Inventory:optimize".to_string());
    }
}

/// The fame bonus your character is furthest along on (the share of its dungeons done; ties: the more fame), of those
/// not done yet, and what it brings (its share of the character's fame and the fame on top). None: no character, or
/// every bonus done.
fn best_bonus(app: &App, props: &lg_app::properties::Properties) -> Option<(&'static lg_app::fame_bonus::Set, usize, usize, i64, String)> {
    let ch = crate::fame_bonuses::character(app, props)?;
    let counts = lg_app::fame_bonus::counts(app, ch);
    lg_app::fame_bonus::SETS
        .iter()
        .filter(|s| {
            // only bonuses whose dungeons still to do are all ones the player ever completed (the playbag: any
            // character, since the sniffer first ran)
            let left = lg_app::fame_bonus::left(s, counts.as_ref());
            !left.is_empty() && left.iter().all(|d| app.playbag.completed(d))
        })
        .map(|s| {
            let (pct, flat) = crate::route::parse_bonus(s.bonus);
            let done = lg_app::fame_bonus::progress(s, counts.as_ref()).0;
            (s, done, s.dungeons.len(), (ch.fame as f64 * pct / 100.0).round() as i64 + flat)
        })
        .max_by(|a, b| {
            let share = |x: &(&lg_app::fame_bonus::Set, usize, usize, i64)| x.1 as f64 / x.2.max(1) as f64;
            share(a).total_cmp(&share(b)).then(a.3.cmp(&b.3)).then(b.0.name.cmp(a.0.name))
        })
        .map(|(s, done, of, gain)| (s, done, of, gain, ch.class_name.clone()))
}

/// The second suggestion box: "Gain x Fame" (a fame medal), the best fame bonus to go for; a click opens it on the Fame
/// Bonuses page.
fn fame_box(ui: &Ui, p: &Palette, app: &App, props: &lg_app::properties::Properties, icons: &mut Icons, r: egui::Rect) {
    let Some((set, done, of, gain, class)) = best_bonus(app, props) else {
        suggestion(ui.painter(), p, r);
        return;
    };
    let resp = ui
        .interact(r, ui.scope_id().with("suggest-fame"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!(
            "{}: {done} of {of} dungeons done on your {class}, the closest bonus to finish of those whose dungeons left you have completed before. It gives {} (that share of its fame and the fame on top). Click to see its dungeons.",
            set.name, set.bonus
        ));
    let painter = ui.painter();
    let lit = resp.hovered();
    painter.rect(
        r,
        0.0,
        if lit { p.paper } else { p.header },
        egui::Stroke::new(1.0, if lit { p.gold } else { p.line }),
        egui::StrokeKind::Inside,
    );
    // the game's fame icon
    if let Some(t) = icons.sprite(ui.ctx(), "lofiObj3", crate::playbag::FAME_SPRITE, 32) {
        let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        painter.image(
            t.id(),
            egui::Rect::from_center_size(egui::pos2(r.left() + 30.0, r.center().y), egui::vec2(32.0, 32.0)),
            uv,
            Color32::WHITE,
        );
    }
    crate::jtext::draw(
        painter,
        egui::pos2(r.left() + 66.0, r.center().y),
        egui::Align2::LEFT_CENTER,
        &format!("Gain {} Fame", num(gain)),
        &widgets::head_px(24.0),
        if lit { p.gold } else { p.ink },
    );
    if resp.clicked() {
        crate::window::open_later(ui.ctx(), format!("Profile:fame:{}", set.name));
    }
}

/// A suggestion box in `r`: a quill and "Coming soon" for now.
fn suggestion(painter: &egui::Painter, p: &Palette, r: egui::Rect) {
    painter.rect(r, 0.0, p.header, egui::Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
    quill(painter, egui::pos2(r.left() + 30.0, r.center().y), p.ink_soft, p.gold);
    crate::jtext::draw(
        painter,
        egui::pos2(r.left() + 66.0, r.center().y),
        egui::Align2::LEFT_CENTER,
        "Coming soon",
        &widgets::head_px(24.0),
        p.ink_soft,
    );
}

/// A quill around `c`, slanted: the feather's vane, its shaft and the nib with a drop of ink.
fn quill(painter: &egui::Painter, c: egui::Pos2, feather: egui::Color32, nib: egui::Color32) {
    let (s, co) = (-std::f32::consts::FRAC_PI_4).sin_cos();
    // points along the quill (x down the shaft) turned 45 degrees, tip at the bottom left
    let at = |x: f32, y: f32| egui::pos2(c.x + x * co - y * s, c.y + x * s + y * co);
    let vane: Vec<egui::Pos2> =
        vec![at(-24.0, 0.0), at(-14.0, -7.0), at(0.0, -8.0), at(10.0, -4.0), at(12.0, 0.0), at(10.0, 3.0), at(0.0, 5.0), at(-14.0, 4.0)];
    painter.add(egui::Shape::convex_polygon(vane, feather.gamma_multiply(0.85), egui::Stroke::new(1.0, feather)));
    painter.line_segment([at(-26.0, 0.0), at(20.0, 0.0)], egui::Stroke::new(1.6, feather));
    painter.add(egui::Shape::convex_polygon(vec![at(14.0, -2.5), at(24.0, 0.0), at(14.0, 2.5)], nib, egui::Stroke::NONE));
    painter.circle_filled(at(27.0, 0.0), 1.8, nib);
}

pub(crate) fn tile(ui: &mut Ui, p: &Palette, caption_text: &str, value: &str, sub: &str) {
    caption(ui, p, caption_text);
    label(ui, value, &widgets::head_px(42.0), p.ink);
    soft(ui, p, sub);
}

fn today_tiles(ui: &mut Ui, p: &Palette, app: &App, runs: &[&lg_app::dps_history::Run], drops: &[Drop], now: i64, since: i64) {
    let mut play_ms = 0;
    let mut sessions = 0;
    for c in app.characters.all() {
        for s in Characters::sessions(c, since) {
            play_ms += s.duration_ms();
            sessions += 1;
        }
    }
    let today: Vec<_> = runs.iter().filter(|r| r.start >= since && !r.guild_hall).collect();
    let kinds = today.iter().map(|r| r.dungeon.as_str()).collect::<std::collections::BTreeSet<_>>().len();
    let amulet = app.amulet_saves.relevant(&app.characters, app.world.data(), now);
    let bag = |color: &str| -> (String, String) {
        let mut bags: Vec<(String, String)> = Vec::new(); // key, where (in first-seen order)
        for d in drops {
            if d.time >= since && base_bag(&d.bag) == color {
                let key = format!("{}|{}", d.time / 1000, d.r#where);
                if !bags.iter().any(|(k, _)| *k == key) {
                    bags.push((key, d.r#where.clone()));
                }
            }
        }
        let mut by_place: Vec<(String, i64)> = Vec::new();
        for (_, w) in &bags {
            match by_place.iter_mut().find(|(n, _)| n == w) {
                Some(e) => e.1 += 1,
                None => by_place.push((w.clone(), 1)),
            }
        }
        let best = by_place.iter().max_by_key(|e| e.1).map(|e| e.0.clone());
        (num(bags.len() as i64), best.map_or("none yet".into(), |b| format!("most in {b}")))
    };
    let (white, white_sub) = bag("White");
    let (orange, orange_sub) = bag("Orange");
    let dungeons_sub = if kinds == 0 { "none yet".to_string() } else { format!("{kinds} different") };
    let play_sub =
        if sessions == 0 { "not played".to_string() } else { format!("{sessions} session{}", if sessions == 1 { "" } else { "s" }) };
    let mut tiles: Vec<widgets::Card<'_, ()>> = vec![
        Box::new(|ui: &mut Ui, _: &mut ()| tile(ui, p, "DUNGEONS", &num(today.len() as i64), &dungeons_sub)),
        Box::new(|ui: &mut Ui, _: &mut ()| tile(ui, p, "WHITE BAGS", &white, &white_sub)),
        Box::new(|ui: &mut Ui, _: &mut ()| tile(ui, p, "ORANGE BAGS", &orange, &orange_sub)),
        Box::new(|ui: &mut Ui, _: &mut ()| tile(ui, p, "PLAYTIME", &duration(play_ms), &play_sub)),
    ];
    if amulet {
        let all = app.amulet_saves.count();
        let today_n = app.amulet_saves.count_since(since);
        let sub = if today_n == 0 { "none today".to_string() } else { format!("{today_n} today") };
        tiles.push(Box::new(move |ui: &mut Ui, _: &mut ()| tile(ui, p, "AMULET SAVES", &num(all as i64), &sub)));
    }
    row(ui, p, 12.0, &mut (), tiles);
}

fn recent_drops(ui: &mut Ui, p: &Palette, app: &App, icons: &mut Icons, drops: &[Drop], now: i64) {
    heading(ui, p, "Recent drops");
    ui.add_space(6.0);
    if drops.is_empty() {
        muted(ui, "Drops of collectible items show up here.");
    }
    let data = app.world.data();
    for d in drops.iter().take(RECENT) {
        ui.add_space(6.0);
        let top = ui.cursor().min;
        let w = ui.available_width();
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let tex = icons.object(ui.ctx(), data, d.item, 40);
            let (r, _) = ui.allocate_exact_size(vec2(44.0, 44.0), Sense::hover());
            if let Some(t) = tex {
                ui.painter().image(
                    t.id(),
                    egui::Rect::from_center_size(r.center(), vec2(40.0, 40.0)),
                    egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            ui.add_space(12.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let name = data.items.item(d.item).map_or(format!("Item {}", d.item), |i| i.name.clone());
                label(ui, &name, &text(18.0), p.ink);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    if let Some(b) = bag_id(&d.bag) {
                        let tex = icons.object(ui.ctx(), data, b, 18);
                        widgets::icon(ui, tex.as_ref(), 18.0);
                        ui.add_space(4.0);
                    }
                    let bag = if d.bag.is_empty() { "Drop".to_string() } else { format!("{} bag", d.bag) };
                    let place = if d.r#where.is_empty() { String::new() } else { format!("  ·  {}", d.r#where) };
                    muted(ui, &format!("{bag}{place}"));
                });
            });
        });
        // how long ago, at the right, vertically centred on the line
        let h = 44.0;
        let font = text(18.0);
        let t = ago(now, d.time);
        crate::jtext::draw(ui.painter(), pos2(top.x + w, top.y + h / 2.0), egui::Align2::RIGHT_CENTER, &t, &font, p.ink_soft);
        // click: the item in Inventory
        let rr = egui::Rect::from_min_size(top, vec2(w, h));
        if ui
            .interact(rr, ui.scope_id().with(("open-item", d.item, d.time)), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            crate::window::open_later(ui.ctx(), format!("Inventory:item:{}", d.item));
        }
        ui.add_space(6.0);
    }
}

fn recent_runs(ui: &mut Ui, p: &Palette, app: &App, icons: &mut Icons, runs: &[&lg_app::dps_history::Run], drops: &[Drop]) {
    heading(ui, p, "Recent runs");
    ui.add_space(6.0);
    if runs.is_empty() {
        muted(ui, "Dungeons you clear show up here.");
        return;
    }
    let data = app.world.data();
    let painter = ui.painter().clone();
    let f = text(18.0);
    let small = widgets::small();
    // the cells' texts first, to size the columns (GridBag: the dungeon column takes what is left)
    struct Cell {
        text: String,
        color: Color32,
    }
    let shown: Vec<&&lg_app::dps_history::Run> = runs.iter().take(RECENT).collect();
    let mut cells: Vec<[Cell; 3]> = Vec::new();
    for r in &shown {
        let peak = r
            .bosses
            .iter()
            .filter_map(|b| b.players.iter().find(|x| x.me).map(|me| f64::from(me.damage) / (b.fight_ms as f64 / 1000.0).max(1.0)))
            .fold(0.0, f64::max);
        let rank = if r.guild_hall {
            Cell { text: format!("{} loadout{}", r.bosses.len(), if r.bosses.len() == 1 { "" } else { "s" }), color: p.ink_soft }
        } else {
            let boss = r.main_boss();
            match boss.and_then(|b| b.players.iter().position(|x| x.me).map(|i| (i + 1, b.players.len()))) {
                None => Cell { text: "-".into(), color: fixed::MUTED },
                Some((rank, of)) => Cell {
                    text: format!("#{rank} of {of}"),
                    color: if rank == 1 {
                        fixed::GREEN
                    } else if rank <= 3 {
                        p.gold
                    } else {
                        p.ink_soft
                    },
                },
            }
        };
        cells.push([Cell { text: clock(r.duration_ms), color: p.ink_soft }, Cell { text: short_dps(peak), color: p.ink }, rank]);
    }
    let heads = ["TIME", "BOSS DPS", "RANK"];
    let mut widths = [0.0f32; 3];
    for (i, h) in heads.iter().enumerate() {
        widths[i] = crate::jtext::width(&painter, h, &small);
        for row in &cells {
            widths[i] = widths[i].max(crate::jtext::width(&painter, &row[i].text, &f));
        }
    }
    // the loot column: a bag icon per bag that dropped during the run
    let loot: Vec<Vec<i32>> = shown
        .iter()
        .map(|r| {
            let end = r.start + r.duration_ms + 5_000;
            let mut seen = Vec::new();
            let mut out = Vec::new();
            for d in drops {
                if d.time < r.start || d.time > end {
                    continue;
                }
                let key = format!("{}|{}", d.time / 1000, d.bag);
                if !seen.contains(&key) {
                    seen.push(key);
                    if let Some(b) = bag_id(&d.bag) {
                        out.push(b);
                    }
                }
            }
            out
        })
        .collect();
    let loot_w = loot
        .iter()
        .map(|l| if l.is_empty() { crate::jtext::width(&painter, "-", &f) } else { l.len() as f32 * 24.0 })
        .fold(crate::jtext::width(&painter, "LOOT", &small), f32::max);
    let total = ui.available_width();
    let fixed_w: f32 = widths.iter().map(|w| w + 14.0).sum::<f32>() + loot_w + 14.0;
    let first_w = (total - fixed_w).max(100.0);
    let xs = [0.0, first_w + 14.0, first_w + 14.0 + widths[0] + 14.0, first_w + 14.0 + widths[0] + 14.0 + widths[1] + 14.0];
    let loot_x = xs[3] + widths[2] + 14.0;
    let left = ui.cursor().min.x;
    // header
    let (r, _) = ui.allocate_exact_size(vec2(total, crate::jtext::height(&painter, &small) + 8.0), Sense::hover());
    let y = r.top() + 4.0;
    crate::jtext::draw(&painter, pos2(left, y), egui::Align2::LEFT_TOP, "DUNGEON", &small, p.ink_muted);
    for (i, h) in heads.iter().enumerate() {
        crate::jtext::draw(&painter, pos2(left + xs[i + 1], y), egui::Align2::LEFT_TOP, h, &small, p.ink_muted);
    }
    crate::jtext::draw(&painter, pos2(left + loot_x, y), egui::Align2::LEFT_TOP, "LOOT", &small, p.ink_muted);
    for (k, r) in shown.iter().enumerate() {
        let h = 34.0f32.max(crate::jtext::height(&painter, &f));
        let (row_r, row) = ui.allocate_exact_size(vec2(total, h + 8.0), Sense::click());
        // click: the run in Battles
        if row.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Open this run in Battles").clicked() {
            crate::window::open_later(ui.ctx(), format!("Battles:run:{}", r.start));
        }
        let cy = row_r.center().y;
        // the dungeon's portal, then its name
        let icon_id = if r.guild_hall { 480 } else { data.dungeons.portal_by_name.get(&r.dungeon).copied().unwrap_or(-1) };
        // cut to its pixels and grown as the others (a small sprite too)
        icons.draw_portal(
            ui.ctx(),
            &painter,
            data,
            icon_id,
            egui::Rect::from_min_size(pos2(left, cy - 17.0), vec2(34.0, 34.0)),
            Color32::WHITE,
        );
        crate::jtext::draw(&painter, pos2(left + 42.0, cy), egui::Align2::LEFT_CENTER, &r.dungeon, &f, p.ink);
        for (i, c) in cells[k].iter().enumerate() {
            crate::jtext::draw(&painter, pos2(left + xs[i + 1], cy), egui::Align2::LEFT_CENTER, &c.text, &f, c.color);
        }
        if loot[k].is_empty() {
            crate::jtext::draw(&painter, pos2(left + loot_x, cy), egui::Align2::LEFT_CENTER, "-", &f, fixed::MUTED);
        } else {
            for (j, b) in loot[k].iter().enumerate() {
                if let Some(t) = icons.object(ui.ctx(), data, *b, 22) {
                    painter.image(
                        t.id(),
                        egui::Rect::from_min_size(pos2(left + loot_x + j as f32 * 24.0, cy - 11.0), vec2(22.0, 22.0)),
                        egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
            }
        }
    }
}

/// The dungeons you entered most (Java `DungeonStatsPanel.topDungeons`), each with a bar against the first.
fn top_dungeons(ui: &mut Ui, p: &Palette, app: &App) {
    heading(ui, p, "Top dungeons");
    ui.add_space(6.0);
    // (all PCs' counts together)
    let all = app.world.dungeon_stats.combined();
    let mut rows: Vec<(&str, i32)> = all.iter().filter(|(_, i)| i.entered > 0).map(|(n, i)| (n.as_str(), i.entered)).collect();
    rows.sort_by_key(|r| std::cmp::Reverse(r.1));
    rows.truncate(RECENT);
    if rows.is_empty() {
        muted(ui, "Run some dungeons to see them here.");
    }
    let max = rows.first().map_or(1, |r| r.1.max(1));
    let f = text(18.0);
    for (name, n) in rows {
        let w = ui.available_width();
        let (r, _) = ui.allocate_exact_size(vec2(w, crate::jtext::height(ui.painter(), &f)), Sense::hover());
        crate::jtext::draw(ui.painter(), r.min, egui::Align2::LEFT_TOP, name, &f, p.ink);
        crate::jtext::draw(ui.painter(), pos2(r.right(), r.top()), egui::Align2::RIGHT_TOP, &num(i64::from(n)), &f, p.ink_soft);
        ui.add_space(2.0);
        let (bar, _) = ui.allocate_exact_size(vec2(w, 10.0), Sense::hover());
        ui.painter().rect_filled(bar, 0.0, p.header);
        let share = f64::from(n) / f64::from(max);
        ui.painter().rect_filled(egui::Rect::from_min_size(bar.min, vec2((f64::from(w) * share).round() as f32, 10.0)), 0.0, p.gold);
        ui.add_space(8.0);
    }
}

/// Classes fully exalted, a cell per class, the class closest to it (Java `exaltation`); with a character in focus
/// its class instead, outlined in the strip, with each stat's exaltations.
fn exaltation(ui: &mut Ui, p: &Palette, app: &App, focus: Option<i32>) {
    heading(ui, p, "Exaltation");
    ui.add_space(6.0);
    if app.exalts.progress.is_empty() {
        muted(ui, "Visit the nexus once so your exaltations are loaded.");
        return;
    }
    let max = 8 * lg_app::exalt_store::THRESHOLDS.len() as i32;
    let classes = &app.world.data().classes;
    let totals: Vec<i32> = classes.iter().map(|c| lg_app::exalt_store::total(app.exalts.progress(c.id).map(|v| v.as_slice()))).collect();
    let full = totals.iter().filter(|t| **t == max).count();
    let mut closest: Option<usize> = None;
    for (i, t) in totals.iter().enumerate() {
        if *t != max && closest.is_none_or(|c| *t > totals[c]) {
            closest = Some(i);
        }
    }
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        ui.add_space(8.0);
        let big = widgets::head_px(42.0);
        let r = label(ui, &full.to_string(), &big, p.ink).rect;
        ui.add_space(8.0);
        // FlowLayout centres the smaller text on the line
        let small = text(24.0);
        let t = format!("/ {} classes maxed", classes.len());
        let h = crate::jtext::height(ui.painter(), &small);
        let (s, _) = ui.allocate_exact_size(vec2(crate::jtext::width(ui.painter(), &t, &small), r.height()), Sense::hover());
        crate::jtext::draw(ui.painter(), pos2(s.left(), s.center().y - h / 2.0), egui::Align2::LEFT_TOP, &t, &small, p.ink_soft);
    });
    ui.add_space(6.0);
    let w = ui.available_width();
    let (strip, _) = ui.allocate_exact_size(vec2(w, 18.0), Sense::hover());
    let n = totals.len() as f32;
    let focused = focus.and_then(|id| classes.iter().position(|k| k.id == id));
    if n > 0.0 {
        let cell = (w - 3.0 * (n - 1.0)) / n;
        for (i, t) in totals.iter().enumerate() {
            let c = if *t == max {
                p.gold
            } else if *t > 0 {
                p.gold_dark
            } else {
                p.header
            };
            let x = (i as f32 * (cell + 3.0)).round();
            let cr = egui::Rect::from_min_size(pos2(strip.left() + x, strip.top()), vec2(cell.round(), 18.0));
            ui.painter().rect_filled(cr, 0.0, c);
            if focused == Some(i) {
                ui.painter().rect_stroke(cr.expand(2.0), 0.0, egui::Stroke::new(2.0, p.ink), egui::StrokeKind::Outside);
            }
        }
    }
    ui.add_space(10.0);
    if let Some(i) = focused {
        let k = &classes[i];
        let left = max - totals[i];
        let line = if left == 0 {
            format!("{}: fully exalted!", k.name)
        } else {
            format!("{}: {} of {max} exaltations, {left} left", k.name, totals[i])
        };
        soft(ui, p, &line);
        ui.add_space(6.0);
        // each stat's exaltations (0..5), in the game's order of the stats
        const STATS: [(&str, usize); 8] = [("HP", 7), ("MP", 6), ("ATT", 5), ("DEF", 4), ("SPD", 1), ("DEX", 0), ("VIT", 2), ("WIS", 3)];
        let progress = app.exalts.progress(k.id);
        let w = ui.available_width();
        let (row, _) = ui.allocate_exact_size(vec2(w, 44.0), Sense::hover());
        let cw = (w - 4.0 * 7.0) / 8.0;
        let painter = ui.painter();
        for (j, (name, at)) in STATS.iter().enumerate() {
            let lv = progress.and_then(|v| v.get(*at)).map_or(0, |v| lg_app::exalt_store::level(*v));
            let cr = egui::Rect::from_min_size(pos2(row.left() + j as f32 * (cw + 4.0), row.top()), vec2(cw, 44.0));
            painter.rect(
                cr,
                0.0,
                if lv == 5 { p.gold } else { p.header },
                egui::Stroke::new(1.0, egui::Color32::BLACK),
                egui::StrokeKind::Inside,
            );
            let ink = if lv == 5 { p.on_accent } else { p.ink };
            crate::jtext::draw(painter, pos2(cr.center().x, cr.top() + 3.0), egui::Align2::CENTER_TOP, name, &text(16.0), ink);
            crate::jtext::draw(
                painter,
                pos2(cr.center().x, cr.bottom() - 3.0),
                egui::Align2::CENTER_BOTTOM,
                &format!("{lv}/5"),
                &text(20.0),
                ink,
            );
        }
        return;
    }
    match closest {
        Some(i) => {
            let left = max - totals[i];
            let name = classes[i].name.clone();
            soft(ui, p, &format!("Closest next: {name}, {left} exaltation{} left", if left == 1 { "" } else { "s" }));
        }
        None => {
            soft(ui, p, "Every class is fully exalted!");
        }
    }
}
