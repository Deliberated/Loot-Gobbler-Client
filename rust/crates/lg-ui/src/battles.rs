//! The Battles tab (Java: `DpsLoggerView`): pages Dungeons, DPS, Overlay. Dungeons: every dungeon you entered, per
//! day with what the day added up to, a tile each (your rank, how long, the exaltation progress made there, the
//! difficulty); the one clicked on the right.

use crate::detail::{Rarity, enchant_badge, uv};
use crate::jtext;
use crate::profile::{Ctx, num};
use crate::theme::{Palette, fixed, mix};
use crate::widgets::{self, small, text};
use crate::window::Ask;
use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use lg_app::dungeon_visits::{self, Exalt, Visit};
use std::collections::HashMap;

const TILE_MIN_WIDTH: f32 = 400.0;
const GAP: f32 = 8.0;
const ICON: f32 = 64.0;
const POTION: f32 = 22.0;
/// The amulet and the other items that saved you, on a dungeon tile.
const SAVER: f32 = 34.0;
/// The loot bags on a dungeon tile, a little smaller than the potions.
const BAG: f32 = 19.0;
const AMULET: i32 = 23624;
const GRAVESTONE: i32 = 1282;

/// The gravestone shown where you died (the app's own picture, as on the Characters tab).
pub(crate) fn grave_icon(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let id = egui::Id::unique("battles-gravestone");
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    let t = crate::characters::png_texture(ctx, "gravestone", include_bytes!("../../../assets/icons/gravestone.png"))?;
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}
const EXALT_DUNGEON: f64 = 7.0;
const STAT_POTION: [i32; 8] = [0xae9, 0xaea, 0xa1f, 0xa20, 0xa21, 0xa4c, 0xa34, 0xa35];
/// The potion of each stat in the exaltation data's order (dex, spd, vit, wis, def, att, mana, life).
const EXALT_POTION: [usize; 8] = [5, 4, 6, 7, 3, 2, 1, 0];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const RARITY: [&str; 5] = ["Common", "Uncommon", "Rare", "Legendary", "Divine"];

#[derive(Default)]
pub struct BattlesView {
    pub page: usize,
    /// The visit shown on the right (its start), -1: the newest.
    pub selected: i64,
    /// Scroll the list to the selected visit once (it was opened from elsewhere, like the Profile's portals).
    pub reveal: bool,
    /// The visit opened from elsewhere, pulsing like an item opened in the Inventory: its start, when it began, and
    /// the frames left to scroll it to the middle (a few, while the list settles).
    pub pulse: Option<(i64, f64, u8, bool)>,
    /// The visit opened from elsewhere, kept in the list while shown even where a filter leaves it out.
    pub kept: Option<i64>,
    pub collapsed: Vec<String>,
    pub dps: crate::dps::DpsView,
    /// The Newcomer's Guide: an example dungeon (Pirate Cave) while none is logged, shown only, never stored.
    pub example: bool,
    pub example_visit: Option<Visit>,
    /// "Show dupes": the visits that don't look duped greyed out.
    pub show_dupes: bool,
    /// "Show": only the dungeons with any of these picked ([`SHOW`]: procs, exaltations, loot, teammates, died in).
    pub show_only: [bool; 5],
    /// "Difficulty": only the dungeons of a difficulty (or up to / from it).
    pub difficulty: crate::difficulty_filter::DifficultyFilter,
    /// How many dungeons the list holds beyond the first [`FIRST_SHOWN`]: 100 more each time it is scrolled to its
    /// end, for as long as the app runs (a new start shows the first ones again).
    pub more_shown: usize,
}

/// The dungeons listed at first; scrolled to the end, [`MORE_SHOWN`] more each time.
const FIRST_SHOWN: usize = 500;
const MORE_SHOWN: usize = 100;

/// The "Show" picks above the dungeons, and what each means.
const SHOW: [(&str, &str); 5] = [
    ("PROCS", "Dungeons where the Protective Matrix, your amulet or the Heart of the Eternal Pyre saved you"),
    ("EXALTATIONS", "Dungeons with exaltation progress"),
    ("LOOT", "Dungeons you got loot in"),
    ("TEAMMATES", "Dungeons with guildmates who fought along"),
    ("DIED IN", "Dungeons you died in"),
];

/// What a day adds up to (Java `DaySum`).
#[derive(Default, Clone)]
struct DaySum {
    white: i64,
    orange: i64,
    exalts: i64,
    completed: i64,
    exalt_dungeons: i64,
    best_item: i32,
    best_enchants: i32,
    fame: i64,
}

/// Java `DpsPanel.duration`: 4:28, and 1:02:05 past an hour.
pub fn duration(ms: i64) -> String {
    let s = ms / 1000;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// The local day of a time, "yyyy-mm-dd".
/// How long the pulse lasts: a dungeon opened from elsewhere glows up three times, a clicked one once, shortly.
fn pulse_s(again: bool) -> f64 {
    if again { crate::inventory::PULSE_S } else { crate::inventory::CLICK_PULSE_S }
}

fn day_of(zone: &lg_app::localtime::Zone, t: i64) -> String {
    zone.local_date_time(t)[..10].to_string()
}

/// "14 Nov 2026".
fn day_label(d: &str) -> String {
    format!("{} {} {}", d[8..10].trim_start_matches('0'), MONTHS[d[5..7].parse::<usize>().unwrap_or(1) - 1], &d[..4])
}

/// Java `merged`: a visit's exaltation progress, one entry per class and stat.
fn merged(v: &Visit) -> Vec<Exalt> {
    let mut out: Vec<Exalt> = Vec::new();
    for e in &v.exalts {
        match out.iter_mut().find(|m| m.class_type == e.class_type && m.stat == e.stat) {
            Some(m) => {
                m.before = m.before.min(e.before);
                m.after = m.after.max(e.after);
            }
            None => out.push(*e),
        }
    }
    out
}

/// The settings bar on top of a Battles page (for now one switch): whether it was flipped, and the room below it.
pub(crate) fn toggle_strip(ui: &Ui, p: &Palette, body: Rect, label: &str, on: bool, id: &str, tip: &str) -> (bool, Rect) {
    stops_strip(ui, p, body, label, 2, usize::from(on), id, tip)
}

/// [`toggle_strip`] with more stops than two (a click goes to the next).
#[allow(clippy::too_many_arguments)]
pub(crate) fn stops_strip(ui: &Ui, p: &Palette, body: Rect, label: &str, stops: usize, stop: usize, id: &str, tip: &str) -> (bool, Rect) {
    let strip = Rect::from_min_size(body.min, vec2(body.width(), 50.0));
    ui.painter().rect(strip, 0.0, p.paper, Stroke::new(1.0, p.line), StrokeKind::Inside);
    let tip: Vec<widgets::TipLine> = vec![vec![(tip.to_string(), None, false)]];
    let (_, flipped) = crate::suggested::switch_row(
        ui,
        p,
        pos2(strip.left() + 14.0, strip.center().y - 15.0),
        if stops == 2 { 230.0 } else { 420.0 },
        label,
        stops,
        stop,
        id,
        &tip,
    );
    (flipped, Rect::from_min_max(pos2(body.left(), strip.bottom() + 8.0), body.max))
}

impl BattlesView {
    pub fn show(&mut self, ui: &mut Ui, c: &mut Ctx, rarity: &Rarity) {
        let p = *c.p;
        let all = ui.max_rect().shrink(8.0);
        if let Some(i) =
            widgets::segmented(ui, &p, pos2(all.left() + 7.0, all.top()), 36.0, &["Dungeons", "DPS", "Overlay"], self.page, false, &[])
        {
            self.page = i;
        }
        if self.page == 1 {
            self.dps.live_button(ui, &p, &c.app.dps_history, pos2(all.right() - 8.0, all.top()));
        }
        let body = Rect::from_min_max(pos2(all.left(), all.top() + 36.0 + 8.0), all.max);
        let (mut slid, body) = widgets::section_slide(ui, &p, self.page, true, body);
        let ui = &mut slid;
        if self.page == 1 {
            self.dps.show(ui, c, body);
            return;
        }
        if self.page == 2 {
            crate::overlay_page::show(ui, c, body);
            return;
        }
        self.dungeons(ui, c, rarity, body);
    }

    fn day_sums(&self, app: &lg_app::App, visits: &[&Visit]) -> HashMap<String, DaySum> {
        let zone = &app.zone;
        let cap = *lg_app::exalt_store::THRESHOLDS.last().expect("thresholds");
        let mut out: HashMap<String, DaySum> = HashMap::new();
        for v in visits {
            let d = out.entry(day_of(zone, v.start)).or_default();
            d.fame += dungeon_visits::fame_gained(v, &app.characters).max(0);
            for e in &v.exalts {
                d.exalts += i64::from((e.after.min(cap) - e.before.min(cap)).max(0));
            }
            if dungeon_visits::completed(v, &app.dps_history, app.world.data()) == Some(true) {
                d.completed += 1;
                if app.world.data().difficulty.get(&v.dungeon).is_some_and(|x| *x >= EXALT_DUNGEON) {
                    d.exalt_dungeons += 1;
                }
            }
        }
        // bags per day from the collection's drops (one bag: drops of a kind within 3 s), and the day's rarest item
        let mut drops: Vec<(i64, usize)> = Vec::new();
        let mut best: HashMap<String, (i32, i32, i64)> = HashMap::new();
        for (id, e) in app.collection.all() {
            for f in e.history.iter().flatten() {
                if f.at <= 0 || f.source != lg_app::collection::DROP {
                    continue;
                }
                let enchants = f.enchant_ids.as_ref().map_or(f.enchants, |v| v.len() as i32);
                if enchants >= 0 {
                    let b = best.entry(day_of(zone, f.at)).or_insert((0, -1, 0));
                    if enchants > b.1 || (enchants == b.1 && f.at > b.2) {
                        *b = (id, enchants, f.at);
                    }
                }
                let bag = f.bag.strip_prefix("Boosted ").unwrap_or(&f.bag);
                match bag {
                    "White" => drops.push((f.at, 0)),
                    "Orange" => drops.push((f.at, 1)),
                    _ => {}
                }
            }
        }
        drops.sort_by_key(|d| d.0);
        let mut last = [i64::MIN / 2; 2];
        let mut bags: HashMap<String, [i64; 2]> = HashMap::new();
        for (t, kind) in drops {
            if t - last[kind] > 3000 {
                bags.entry(day_of(zone, t)).or_default()[kind] += 1;
            }
            last[kind] = t;
        }
        for (day, d) in out.iter_mut() {
            if let Some(b) = bags.get(day) {
                d.white = b[0];
                d.orange = b[1];
            }
            match best.get(day) {
                Some(b) => {
                    d.best_item = b.0;
                    d.best_enchants = b.1;
                }
                None => d.best_enchants = -1,
            }
        }
        out
    }

    fn dungeons(&mut self, ui: &mut Ui, c: &mut Ctx, rarity: &Rarity, body: Rect) {
        let p = *c.p;
        let (flipped, body) = toggle_strip(
            ui,
            &p,
            body,
            "Show dupes",
            self.show_dupes,
            "battles-show-dupes",
            "On: the dungeons that don't look duped (the same modifiers as the visit of that dungeon before or after) greyed out",
        );
        if flipped {
            self.show_dupes = !self.show_dupes;
        }
        // "Show": picks after the switch, in the strip above (none picked: every dungeon)
        {
            let strip_cy = body.top() - 8.0 - 25.0;
            let painter = ui.painter().clone();
            let caption =
                jtext::draw(&painter, pos2(body.left() + 14.0 + 230.0 + 40.0, strip_cy), Align2::LEFT_CENTER, "Show", &small(), p.ink);
            let mut x = caption.right() + 14.0;
            // "All": lit while nothing is picked; clicked it drops the picks
            let w = crate::guide::button_w(&painter, "ALL");
            let r = Rect::from_min_size(pos2(x, strip_cy - 15.0), vec2(w, 30.0));
            if crate::guide::button(ui, &p, r, "ALL", !self.show_only.iter().any(|b| *b) && !self.difficulty.active(), true) {
                self.show_only = [false; 5];
                self.difficulty = Default::default();
            }
            widgets::tip(ui, r, "battles-show-all", "Every dungeon");
            x += w + 8.0;
            for (k, (label, tip)) in SHOW.iter().enumerate() {
                let w = crate::guide::button_w(&painter, label);
                let r = Rect::from_min_size(pos2(x, strip_cy - 15.0), vec2(w, 30.0));
                if crate::guide::button(ui, &p, r, label, self.show_only[k], true) {
                    self.show_only[k] = !self.show_only[k];
                }
                widgets::tip(
                    ui,
                    r,
                    ("battles-show", k),
                    &format!(
                        "{tip}
Pick several to see the dungeons with any of them"
                    ),
                );
                x += w + 8.0;
            }
            // "Difficulty" at the strip's right end (after the picks when the window is narrow)
            let dw = crate::difficulty_filter::DifficultyFilter::width(ui);
            let left = (body.right() - 18.0 - dw).max(x + 24.0);
            self.difficulty.show(ui, &p, left, strip_cy);
            crate::guide::mark(ui, "battles.difficulty", Rect::from_min_size(pos2(left - 6.0, strip_cy - 16.0), vec2(dw + 12.0, 32.0)));
        }
        let app = c.app;
        let data = app.world.data();
        let zone = &app.zone;
        // with a character in focus: the dungeons it did as they are, the other characters' darkened (and left out of
        // the days' sums)
        let focus = crate::focus::focused_char(app, c.props).map(|ch| ch.char_id);
        let its = |v: &Visit| focus.is_none_or(|id| v.character(&app.characters) == Some(id));
        let now_its = |v: &Visit| focus.is_none_or(|id| app.characters.playing().is_some_and(|p| p.char_id == id)) || its(v);
        // a period in focus (picked on the Playbag's chart): only the dungeons entered in it, the one you are in only
        // when the period runs until now
        let period = crate::focus::focused_period(c.props);
        let now = app.dungeon_visits.current.as_ref().filter(|v| period.is_none_or(|p| p.holds(v.start)));
        // the account bar's season: only the dungeons run in it
        let season = crate::account::loot_filter(app, c.props).0;
        let season = lg_app::collection::LootFilter { seasonal: None, ..season };
        let mut visits: Vec<&Visit> = app.dungeon_visits.visits.iter().filter(|v| !v.hidden && season.time_ok(v.start)).collect();
        if self.show_only.iter().any(|b| *b) {
            let shows = Shows::new(app, self.show_only);
            visits.retain(|v| shows.any(app, v));
        }
        if self.difficulty.active() {
            visits.retain(|v| self.difficulty.keeps(data.difficulty.get(&v.dungeon).copied()));
        }
        if let Some(p) = period {
            visits.retain(|v| p.holds(v.start));
        }
        // a player in focus (picked on the Playbag's sankey): only the dungeons whose damage tables have them
        let mate_key = crate::focus::focused_mate(c.props).map(|m| m.to_lowercase());
        if let Some(key) = mate_key.clone() {
            let with: std::collections::HashSet<i64> = app
                .dps_history
                .runs
                .iter()
                .filter(|r| r.bosses.iter().flat_map(|b| &b.players).any(|pl| !pl.me && pl.name.to_lowercase() == key))
                .map(|r| r.start)
                .collect();
            visits.retain(|v| with.contains(&v.run_start));
        }
        // a visit opened from elsewhere: in the list even where a filter would leave it out, its day open, and pulsing
        if self.reveal {
            self.kept = Some(self.selected);
        }
        // it stays in the list while it is the one shown
        if self.kept.is_some_and(|k| k != self.selected) {
            self.kept = None;
        }
        if let Some(target) = self.kept.and_then(|k| app.dungeon_visits.visits.iter().find(|v| v.start == k)) {
            if !visits.iter().any(|v| v.start == target.start) {
                let keep: std::collections::HashSet<i64> = visits.iter().map(|v| v.start).chain([target.start]).collect();
                visits = app.dungeon_visits.visits.iter().filter(|v| keep.contains(&v.start)).collect();
            }
            if self.reveal {
                let d = day_of(zone, target.start);
                self.collapsed.retain(|c| *c != d);
                self.pulse = Some((target.start, ui.input(|i| i.time), 4, true));
            }
        }
        // a visit opened from elsewhere further down than the list goes: the list loads that far
        if self.reveal
            && let Some(i) = visits.iter().position(|v| v.start == self.selected)
            && i >= FIRST_SHOWN + self.more_shown
        {
            self.more_shown = (i + 1 - FIRST_SHOWN).div_ceil(MORE_SHOWN) * MORE_SHOWN;
        }
        let limit = FIRST_SHOWN + self.more_shown;
        let more_left = visits.len() > limit;
        visits.truncate(limit);
        let mut load_more = false;
        if !self.example {
            self.example_visit = None;
        } else if self.example_visit.is_none() {
            let mut v = Visit::new("Pirate Cave", c.now - 15 * 60_000);
            v.duration_ms = 3 * 60_000 + 12_000;
            self.example_visit = Some(v);
        }
        if now.is_none()
            && visits.is_empty()
            && let Some(v) = &self.example_visit
        {
            visits = vec![v];
        }
        let mut all: Vec<&Visit> = visits.iter().copied().filter(|v| its(v)).collect();
        if let Some(n) = now.filter(|n| now_its(n)) {
            all.push(n);
        }
        // the days' sums: worked out again at most once a second, or when the dungeons shown change
        let stamp = (all.len(), all.first().map_or(0, |v| v.start), focus.or(period.map(|p| p.id())), c.now / 1000);
        let sums_id = egui::Id::unique("battles-day-sums");
        let sums = match ui.ctx().data(|d| d.get_temp::<(SumsStamp, std::sync::Arc<HashMap<String, DaySum>>)>(sums_id)) {
            Some((s, sums)) if s == stamp => sums,
            _ => {
                let sums = std::sync::Arc::new(self.day_sums(app, &all));
                ui.ctx().data_mut(|d| d.insert_temp(sums_id, (stamp, sums.clone())));
                sums
            }
        };
        // (one opened from elsewhere is shown even where the list's filters leave it out, an older season's)
        let shown = now
            .filter(|n| n.start == self.selected)
            .or_else(|| visits.iter().copied().find(|v| v.start == self.selected))
            .or_else(|| app.dungeon_visits.visits.iter().find(|v| v.start == self.selected && self.selected > 0))
            .or(now)
            .or_else(|| visits.first().copied())
            .map(|v| v.start);
        // the split: the side 420 px, the tiles snapped down to whole columns
        let overhead = 2.0 + 12.0;
        let base = overhead + 20.0 - GAP;
        let (main, _) =
            widgets::side_split(ui, &p, c.props, "dungeonDetail", body, 420.0, 300.0, 200.0, Some((base, TILE_MIN_WIDTH + GAP)));
        let cols = (((main.width() - base + 0.001) / (TILE_MIN_WIDTH + GAP)).floor()).max(1.0);
        let mut picked = None;
        let mut toggled = None;
        let pending = std::cell::RefCell::new(Vec::new());
        let collapsed = self.collapsed.clone();
        self.reveal = false;
        let time_s = ui.input(|i| i.time);
        if let Some((_, start, _, again)) = self.pulse
            && time_s - start > crate::inventory::pulse_length(pulse_s(again), again)
        {
            self.pulse = None;
        }
        let pulse = self.pulse;
        if let Some((_, _, n, _)) = &mut self.pulse {
            *n = n.saturating_sub(1);
        }
        let dupes = crate::suspects::dupes(ui.ctx(), c.app);
        let icons = &mut *c.icons;
        crate::guide::mark(ui, "battles.dungeons", main);
        widgets::section(
            ui,
            &p,
            main,
            "Dungeons",
            fixed::BLUE,
            |ui, head| {
                let painter = ui.painter();
                let bw = jtext::width(painter, "CLEAR ALL", &small()) + 32.0;
                if crate::inventory::button(
                    ui,
                    &p,
                    Rect::from_min_size(pos2(head.right() - bw, head.top()), vec2(bw, head.height())),
                    "Clear all",
                    true,
                    "clear-visits",
                ) {
                    pending.borrow_mut().push(Ask::Confirm {
                        title: "Clear dungeons".into(),
                        text: "Are you sure you want to remove all dungeon visits from the list?\nThe DPS run history stays. This cannot be undone.".into(),
                        yes: "OK".into(),
                        no: "Cancel".into(),
                        then: Box::new(Ask::ClearVisits),
                    });
                }
            },
            |ui, r| {
                egui::ScrollArea::vertical().id_salt("dungeons").show(ui, |ui| {
                    let top = ui.cursor().min;
                    let painter = ui.painter().clone();
                    let x = top.x + 10.0;
                    let w = r.width() - 12.0 - 20.0;
                    let tw = ((w - (cols - 1.0) * GAP) / cols).floor();
                    let mut y = top.y + 4.0;
                    if all.is_empty() {
                        jtext::draw(
                            &painter,
                            pos2(x, y),
                            Align2::LEFT_TOP,
                            "The dungeons you enter appear here.",
                            &text(18.0),
                            fixed::MUTED,
                        );
                    }
                    // newest first, the one in progress on top; a new day starts its own group
                    let mut order: Vec<(&Visit, bool)> = now.map(|n| (n, true)).into_iter().collect();
                    order.extend(visits.iter().map(|v| (*v, false)));
                    let mut day: Option<String> = None;
                    let mut col = 0usize;
                    let mut row_h: f32 = 0.0;
                    let th = tile_height(&painter);
                    let mut pulsed: Option<Rect> = None;
                    for (v, current) in order {
                        let d = day_of(zone, v.start);
                        if day.as_ref() != Some(&d) {
                            if col > 0 {
                                y += row_h + GAP;
                            }
                            col = 0;
                            let first = day.is_none();
                            day = Some(d.clone());
                            let open = !collapsed.contains(&d);
                            y += if first { 4.0 } else { 18.0 };
                            let t = jtext::draw(&painter, pos2(x + 6.0, y + 2.0), Align2::LEFT_TOP, &day_label(&d), &text(18.0), p.gold);
                            // the arrow: down while open, right when collapsed
                            let (ax, ay) = (t.right() + 6.0 + 5.0, t.center().y);
                            let tri = if open {
                                vec![pos2(ax - 5.0, ay - 3.0), pos2(ax + 5.0, ay - 3.0), pos2(ax, ay + 3.0)]
                            } else {
                                vec![pos2(ax - 3.0, ay - 5.0), pos2(ax + 3.0, ay), pos2(ax - 3.0, ay + 5.0)]
                            };
                            painter.add(egui::Shape::convex_polygon(tri, fixed::MUTED, Stroke::NONE));
                            if ui
                                .interact(
                                    Rect::from_min_max(t.min, pos2(ax + 6.0, t.bottom())),
                                    ui.scope_id().with(("day", &d)),
                                    Sense::click(),
                                )
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text(if open { "Collapse this day" } else { "Show this day's summary and dungeons" })
                                .clicked()
                            {
                                toggled = Some(d.clone());
                            }
                            y = t.bottom() + 4.0;
                            painter.rect_filled(Rect::from_min_size(pos2(x + 4.0, y + 1.0), vec2(w - 8.0, 2.0)), 0.0, p.gold);
                            y += 4.0;
                            if open {
                                y += day_summary(ui, &p, icons, data, rarity, &sums.get(&d).cloned().unwrap_or_default(), pos2(x, y));
                                y += 3.0;
                                y += 8.0;
                            }
                            row_h = 0.0;
                        }
                        if collapsed.contains(&d) {
                            continue;
                        }
                        let tr = Rect::from_min_size(pos2(x + col as f32 * (tw + GAP), y), vec2(tw, th));
                        // only the tiles in sight are drawn (hundreds of them took a frame 100 ms and more)
                        if ui.clip_rect().intersects(tr) {
                            if tile(ui, &p, icons, app, v, current, shown == Some(v.start), tr) {
                                picked = Some(v.start);
                            }
                            // the player in focus a potential cheater in it: the tag at the tile's top right
                            if let Some(key) = &mate_key
                                && dungeon_visits::run_of(v, &app.dps_history).is_some_and(|r| crate::suspects::in_run(r, key).1)
                            {
                                let (t, c) = crate::suspects::tag_of(lg_app::suspects::Level::Potential, "CHEATER");
                                let tw = crate::widgets::tag_width(&painter, &t);
                                let tg = crate::widgets::tag(&painter, pos2(tr.right() - 10.0 - tw, tr.top() + 16.0), &t, c);
                                widgets::tip(ui, tg, ("focus-cheater", v.start), "The player in focus was a potential cheater here");
                            }
                            if !(if current { now_its(v) } else { its(v) }) {
                                painter.rect_filled(tr, 0.0, Color32::from_black_alpha(150));
                            }
                            // "Show dupes" on: the visits that don't look duped greyed out
                            if self.show_dupes && !current && !dupes.contains_key(&v.start) {
                                painter.rect_filled(tr, 0.0, Color32::from_black_alpha(150));
                            }
                        }
                        if let Some((at, _, scroll, _)) = pulse
                            && at == v.start
                        {
                            pulsed = Some(tr);
                            if scroll > 0 {
                                ui.scroll_to_rect(tr, Some(egui::Align::Center));
                            }
                            ui.ctx().request_repaint();
                        }
                        row_h = th;
                        col += 1;
                        if col as f32 >= cols {
                            col = 0;
                            y += th + GAP;
                            row_h = 0.0;
                        }
                    }
                    // the dungeon opened from elsewhere: rings growing out of it and fading, as an item opened in the
                    // Inventory (drawn over the tiles round it)
                    if let (Some(tr), Some((_, start, _, again))) = (pulsed, pulse) {
                        for t in crate::inventory::pulse_ts(time_s - start, pulse_s(again), again) {
                            let eased = 1.0 - (1.0 - t) * (1.0 - t);
                            let gold = Color32::from_rgb(0xF5, 0xC5, 0x42).gamma_multiply(1.0 - t);
                            widgets::smooth_stroke(
                                &painter,
                                tr.expand(eased * crate::inventory::PULSE_GROW),
                                0.0,
                                Stroke::new(5.0, gold),
                                egui::StrokeKind::Middle,
                            );
                        }
                    }
                    if col > 0 {
                        y += row_h;
                    }
                    // scrolled near the end with more dungeons kept: the next ones join the list
                    if more_left && ui.clip_rect().bottom() + 300.0 >= y {
                        load_more = true;
                    }
                    ui.allocate_exact_size(vec2(r.width() - 12.0, y + 10.0 - top.y), Sense::hover());
                });
            },
        );
        if load_more {
            self.more_shown += MORE_SHOWN;
            ui.ctx().request_repaint();
        }
        let side = Rect::from_min_max(pos2(main.right() + 8.0, body.top()), body.max);
        let shown_visit = now
            .filter(|n| Some(n.start) == shown)
            .map(|n| (n, true))
            .or_else(|| visits.iter().copied().find(|v| Some(v.start) == shown).map(|v| (v, false)))
            .or_else(|| app.dungeon_visits.visits.iter().find(|v| Some(v.start) == shown).map(|v| (v, false)));
        if let Some((v, current)) = shown_visit {
            crate::guide::mark(ui, "battles.detail", side);
            if let Some((run, boss)) = detail(ui, c, v, current, side) {
                // Java `showRun`: the run under DPS, its latest boss open (the one in progress followed live); or
                // the boss clicked
                self.page = 1;
                match boss {
                    Some(i) => self.dps.show_boss(&c.app.dps_history, run, i),
                    None => self.dps.show_run(&c.app.dps_history, run),
                }
            }
        }
        c.asks.extend(pending.take());
        if let Some(s) = picked {
            // a click: one short pulse, as a clicked item in the Inventory
            self.pulse = Some((s, ui.input(|i| i.time), 0, false));
            self.selected = s;
        }
        if let Some(d) = toggled {
            if let Some(i) = self.collapsed.iter().position(|x| *x == d) {
                self.collapsed.remove(i);
            } else {
                self.collapsed.push(d);
            }
        }
    }
}

/// A day's summary (Java `daySummary`): bags, the rarest item, exaltations, completed, fame, exalt dungeons; gives
/// its height.
fn day_summary(
    ui: &Ui,
    p: &Palette,
    icons: &mut crate::icons::Icons,
    data: &lg_gamedata::GameData,
    rarity: &Rarity,
    s: &DaySum,
    at: egui::Pos2,
) -> f32 {
    let painter = ui.painter();
    let nf = text(20.0);
    let mut x = at.x + 6.0;
    let y = at.y + 8.0;
    let cap_h = jtext::height(painter, &small());
    let top_h = cap_h.max(32.0);
    let mut item = |icon: Option<(Option<egui::TextureHandle>, f32, usize)>, number: &str, caption: &str, color: Color32| {
        let nw = jtext::width(painter, number, &nf);
        let tw = match &icon {
            Some((_, size, _)) => *size,
            None => jtext::width(painter, &caption.to_uppercase(), &small()),
        };
        let w = nw.max(tw);
        let cx = x + w / 2.0;
        match icon {
            Some((t, size, ench)) => {
                if let Some(t) = t {
                    // standing on its number, as low as the captions beside it
                    let ir = Rect::from_min_size(pos2(cx - size / 2.0, y + top_h - size + 2.0), vec2(size, size));
                    painter.image(t.id(), ir, uv(), Color32::WHITE);
                    enchant_badge(painter, rarity, ir.right_bottom() - vec2(1.0, 1.0), ench, 6.0);
                }
            }
            None => {
                jtext::draw(painter, pos2(cx, y + top_h / 2.0), Align2::CENTER_CENTER, &caption.to_uppercase(), &small(), fixed::MUTED);
            }
        }
        jtext::draw(painter, pos2(cx, y + top_h), Align2::CENTER_TOP, number, &nf, color);
        let tip = match caption {
            "Exalt dungeons" => "Completed dungeons of difficulty 7 or more".to_string(),
            "Exaltations" => "Exaltation progress points earned in the day's dungeons".to_string(),
            "Highest Rarity" => {
                let name =
                    data.items.item(s.best_item).filter(|i| !i.name.is_empty()).map_or(format!("Item {}", s.best_item), |i| i.name.clone());
                format!("Highest Rarity: {name} ({number})")
            }
            c => c.to_string(),
        };
        widgets::tip(
            ui,
            Rect::from_min_size(pos2(x, y), vec2(w, top_h + jtext::height(painter, &nf))),
            ("daysum", at.y as i64, caption),
            &tip,
        );
        x += w + 22.0;
    };
    let white = icons.object(ui.ctx(), data, 1292, 26);
    let orange = icons.object(ui.ctx(), data, 1295, 26);
    item(Some((white, 26.0, 0)), &num(s.white), "White bags", p.ink);
    item(Some((orange, 26.0, 0)), &num(s.orange), "Orange bags", p.ink);
    if s.best_enchants >= 0 {
        let t = icons.object(ui.ctx(), data, s.best_item, 32);
        item(Some((t, 32.0, s.best_enchants as usize)), RARITY[s.best_enchants.min(4) as usize], "Highest Rarity", p.ink);
    }
    item(None, &num(s.exalts), "Exaltations", p.ink);
    item(None, &num(s.completed), "Completed", p.ink);
    item(None, &format!("{}{}", if s.fame > 0 { "+" } else { "" }, num(s.fame)), "Fame", p.gold);
    item(None, &num(s.exalt_dungeons), "Exalt dungeons", p.ink);
    8.0 + top_h + jtext::height(painter, &nf) + 2.0
}

fn tile_height(painter: &egui::Painter) -> f32 {
    8.0 + ICON + 6.0 + jtext::height(painter, &text(20.0)) + 8.0
}

/// One visit (Java `tile`); true when clicked.
fn tile(
    ui: &Ui,
    p: &Palette,
    icons: &mut crate::icons::Icons,
    app: &lg_app::App,
    v: &Visit,
    current: bool,
    selected: bool,
    r: Rect,
) -> bool {
    let painter = ui.painter();
    let data = app.world.data();
    // the tile's click first: its parts' tooltips lie over it
    let clicked = ui.interact(r, ui.scope_id().with(("visit", v.start)), Sense::click()).clicked();
    painter.rect_filled(r, 0.0, if selected { mix(p.gold, p.header, 0.3) } else { p.header });
    painter.rect_stroke(
        r,
        0.0,
        Stroke::new(if selected { 2.0 } else { 1.0 }, if selected { p.gold } else { Color32::BLACK }),
        StrokeKind::Inside,
    );
    if v.late {
        painter.circle_filled(r.min + vec2(10.0, 10.0), 6.0, Color32::from_rgb(0x1A, 0x12, 0x0A));
        painter.circle_filled(r.min + vec2(10.0, 10.0), 5.0, Color32::from_rgb(0xF2, 0xC2, 0x30));
    }
    let (x, y) = (r.left() + 8.0, r.top() + 8.0);
    let portal = data.dungeons.portal_by_name.get(&v.dungeon).copied().unwrap_or(-1);
    // where you died, the portal darkened (its pixels only: the tint leaves the transparent ones as they are)
    let tint = if v.died_at >= 0 { Color32::from_gray(85) } else { Color32::WHITE };
    icons.draw_portal(ui.ctx(), painter, data, portal, Rect::from_min_size(pos2(x, y), vec2(ICON, ICON)), tint);
    // the rank and how long, then the potions
    let mx = x + ICON + 10.0;
    let run = dungeon_visits::run_of(v, &app.dps_history);
    let (rank, rank_color) = match run.filter(|r| !r.guild_hall) {
        None => ("no boss".to_string(), fixed::MUTED),
        Some(run) => match run.main_boss().and_then(|b| b.players.iter().position(|x| x.me).map(|i| (i + 1, b.players.len()))) {
            None => ("no boss fought".to_string(), fixed::MUTED),
            Some((place, of)) => (format!("#{place} of {of}"), if place == 1 { fixed::GOLD } else { p.ink_soft }),
        },
    };
    let rr = jtext::draw(painter, pos2(mx, y), Align2::LEFT_TOP, &rank, &text(18.0), rank_color);
    if let Some(b) = run.filter(|r| !r.guild_hall).and_then(|r| r.main_boss()).filter(|b| b.players.iter().any(|x| x.me)) {
        widgets::tip(ui, rr, ("rank", v.start), &format!("Your place by damage on {}", b.name.as_deref().unwrap_or("null")));
    }
    let dur = if current { format!("NOW  ·  {}", duration(v.duration_ms)) } else { duration(v.duration_ms) };
    jtext::draw(
        painter,
        pos2(rr.right() + 12.0, rr.center().y),
        Align2::LEFT_CENTER,
        &dur,
        &text(18.0),
        if current { fixed::GOLD } else { fixed::MUTED },
    );
    let top_y = rr.bottom().max(y + jtext::height(painter, &text(18.0))) + 6.0;
    // the loot bags on top, the exaltation potions always in the row below them (also when there was no loot)
    let drops = visit_drops(app, v, current);
    let by = top_y;
    let py = top_y + BAG + 1.0;
    let mut per_stat: Vec<(i32, i32)> = Vec::new();
    for e in merged(v) {
        let n = (e.after - e.before).max(1);
        match per_stat.iter_mut().find(|s| s.0 == e.stat) {
            Some(s) => s.1 += n,
            None => per_stat.push((e.stat, n)),
        }
    }
    let f = text(18.0);
    // the potions in one row: one of a stat as its picture, more as "3x <picture>"; the amulet after them
    // the amulet in a column of its own (as in the Java app): after the room four potions or two "99x <potion>" take
    let amulet_x = mx + (4.0 * POTION + 3.0 * 6.0).max(2.0 * (jtext::width(painter, "99x", &f) + 3.0 + POTION) + 12.0) + 10.0;
    let limit = if v.amulet_saves.is_empty() && v.proc_item.iter().all(|i| saver_rank(data, *i).is_none()) {
        r.right() - 12.0
    } else {
        amulet_x - 8.0
    };
    let mut px = mx;
    for (k, (stat, count)) in per_stat.iter().enumerate() {
        let label = (*count > 1).then(|| format!("{count}x"));
        let gap = if k == 0 {
            0.0
        } else if label.is_some() {
            10.0
        } else {
            6.0
        };
        let need = gap + label.as_ref().map_or(0.0, |l| jtext::width(painter, l, &f) + 3.0) + POTION;
        if px + need > limit {
            break;
        }
        px += gap;
        if let Some(l) = &label {
            let t = jtext::draw(painter, pos2(px, py + POTION / 2.0), Align2::LEFT_CENTER, l, &f, p.ink);
            px = t.right() + 3.0;
        }
        if let Some(tx) = icons.object(ui.ctx(), data, STAT_POTION[EXALT_POTION[(*stat).clamp(0, 7) as usize]], POTION as u32) {
            painter.image(tx.id(), Rect::from_min_size(pos2(px, py), vec2(POTION, POTION)), uv(), Color32::WHITE);
        }
        px += POTION;
    }
    if !per_stat.is_empty() {
        let tip: String = std::iter::once("Exaltation progress here:".to_string())
            .chain(per_stat.iter().map(|(stat, n)| format!("{} +{n}", EXALT_STATS[(*stat).clamp(0, 7) as usize])))
            .collect::<Vec<_>>()
            .join(
                "
",
            );
        widgets::tip(ui, Rect::from_min_max(pos2(mx, py), pos2(px, py + POTION)), ("potions", v.start), &tip);
    }
    // what saved you: for now the Protective Matrix, the amulet and the Heart of the Eternal Pyre, in that order,
    // each its picture only; bigger, centred between the bag row and the potion row
    let mut savers: Vec<(i32, usize)> = Vec::new();
    if !v.amulet_saves.is_empty() {
        savers.push((AMULET, v.amulet_saves.len()));
    }
    for item in &v.proc_item {
        if saver_rank(data, *item).is_none() {
            continue;
        }
        match savers.iter_mut().find(|s| s.0 == *item) {
            Some(s) => s.1 += 1,
            None => savers.push((*item, 1)),
        }
    }
    savers.sort_by_key(|s| saver_rank(data, s.0));
    let rows_mid = (top_y + py + POTION) / 2.0;
    let mut ax = amulet_x;
    for (k, (item, n)) in savers.iter().enumerate() {
        if k > 0 {
            ax += 8.0;
        }
        let start = ax;
        if ax + SAVER > r.right() - 12.0 {
            break;
        }
        let ar = Rect::from_min_size(pos2(ax, rows_mid - SAVER / 2.0), vec2(SAVER, SAVER));
        if let Some(t) = icons.object(ui.ctx(), data, *item, SAVER as u32) {
            painter.image(t.id(), ar, uv(), Color32::WHITE);
        }
        ax += SAVER;
        let name = if *item == AMULET {
            "Amulet of Restoration".to_string()
        } else {
            data.save_procs.get(item).map_or_else(|| format!("Item {item}"), |s| s.name.clone())
        };
        let tip = format!("Your {name} saved you here{}", if *n > 1 { format!(" {n} times") } else { String::new() });
        widgets::tip(ui, Rect::from_min_max(pos2(start, ar.top()), ar.max), ("saver", v.start, *item), &tip);
    }
    // the loot bags you got there, "2x <bag>" each kind
    if !drops.is_empty() {
        let mut bags: Vec<(&str, usize)> = Vec::new();
        for (_, f) in &drops {
            match bags.iter_mut().find(|b| b.0 == f.bag.as_str()) {
                Some(b) => b.1 += 1,
                None => bags.push((f.bag.as_str(), 1)),
            }
        }
        let mut bx = mx;
        for (k, (bag, n)) in bags.iter().enumerate() {
            let label = (*n > 1).then(|| format!("{n}x"));
            let need = (if k == 0 { 0.0 } else { 6.0 }) + label.as_ref().map_or(0.0, |l| jtext::width(painter, l, &f) + 2.0) + BAG;
            if bx + need > r.right() - 12.0 {
                break;
            }
            if k > 0 {
                bx += 6.0;
            }
            if let Some(l) = &label {
                let t = jtext::draw(painter, pos2(bx, by + BAG / 2.0), Align2::LEFT_CENTER, l, &f, p.ink);
                bx = t.right() + 2.0;
            }
            if let Some(tx) = crate::profile::bag_id(bag).and_then(|b| icons.object(ui.ctx(), data, b, BAG as u32)) {
                painter.image(tx.id(), Rect::from_min_size(pos2(bx, by), vec2(BAG, BAG)), uv(), Color32::WHITE);
            }
            bx += BAG;
        }
        let names: Vec<String> =
            drops.iter().map(|(id, f)| format!("{} ({})", data.items.item(*id).map_or("?", |i| i.name.as_str()), f.bag)).collect();
        widgets::tip(
            ui,
            Rect::from_min_max(pos2(mx, by), pos2(bx, by + BAG)),
            ("loot", v.start),
            &format!(
                "Loot here:
{}",
                names.join(
                    "
"
                )
            ),
        );
    }
    // the name along the bottom; at the right "NOT COMPLETED" and the difficulty with the gravestone
    let nf = text(20.0);
    let ny = r.bottom() - 8.0 - jtext::height(painter, &nf);
    let name = jtext::draw(painter, pos2(x, ny), Align2::LEFT_TOP, &v.dungeon, &nf, if current { fixed::GOLD } else { p.ink });
    // the same dungeon with the same modifiers as the visit of it before or after: a key copied, maybe
    if !current && let Some(level) = crate::suspects::dupes(ui.ctx(), app).get(&v.start) {
        let (t, c) = crate::suspects::tag_of(*level, "DUPE");
        let tr = crate::widgets::tag(painter, pos2(name.right() + 10.0, name.center().y), &t, c);
        let why = if *level == lg_app::suspects::Level::Sure {
            "Three or more visits of this dungeon in a row had the same modifiers: a copied key, likely"
        } else {
            "The visit of this dungeon before or after it had the same modifiers: a copied key, maybe"
        };
        widgets::tip(ui, tr, ("dupe", v.start), why);
    }
    let base = name.top() + (20.0f32 * 1050.0 / 1350.0).ceil();
    let mut rx = r.right() - 10.0;
    if let Some(d) = data.difficulty.get(&v.dungeon) {
        let t = if d.fract() == 0.0 { format!("{}", *d as i64) } else { format!("{d}") };
        let bf = text((15.0f32 * 1.3).floor());
        let digits = (19.0f32 * 0.62).ceil() + 1.0;
        if let Some(g) = icons.plain_cut(ui.ctx(), data, GRAVESTONE, digits as u32) {
            let [gw, gh] = g.size();
            rx -= gw as f32;
            painter.image(g.id(), Rect::from_min_size(pos2(rx, base - gh as f32), vec2(gw as f32, gh as f32)), uv(), Color32::WHITE);
            rx -= 5.0;
        }
        let asc = (bf.size * 1050.0 / 1350.0).ceil();
        let tw = jtext::bold_width(painter, &t, &bf);
        let color = Color32::from_rgb(0xF2, 0xEC, 0xDC);
        jtext::draw_bold(painter, pos2(rx - tw, base - asc), Align2::LEFT_TOP, &t, &bf, color);
        rx -= tw;
        widgets::tip(
            ui,
            Rect::from_min_max(pos2(rx, base - asc), pos2(r.right() - 10.0, base)),
            ("difficulty", v.start),
            "Dungeon difficulty",
        );
    }
    let not_done = !current && v.died_at < 0 && dungeon_visits::completed(v, &app.dps_history, app.world.data()) == Some(false);
    let partial = if not_done { dungeon_visits::shatters_partial(v, &app.dps_history, app.world.data()) } else { None };
    if let Some(names) = &partial {
        let tw = crate::widgets::tag_width(painter, "PARTIAL");
        let br = crate::widgets::tag(painter, pos2(rx - 10.0 - tw, name.center().y), "PARTIAL", crate::widgets::tag_colour::SNIFFED);
        let tip = if names.is_empty() {
            "Left before the Forgotten King was killed".to_string()
        } else {
            format!("Fought {}, but left before the Forgotten King was killed", names.join(" and "))
        };
        widgets::tip(ui, br, ("open", v.start), &tip);
    } else if not_done {
        let tw = crate::widgets::tag_width(painter, "NOT COMPLETED");
        let br = crate::widgets::tag(painter, pos2(rx - 10.0 - tw, name.center().y), "NOT COMPLETED", crate::widgets::tag_colour::DIED);
        widgets::tip(ui, br, ("open", v.start), "You left before its boss was killed");
    }
    // a death: the gravestone on the darkened portal, "DIED" at the bottom right
    if v.died_at >= 0 {
        let killer = v.killed_by.as_deref().unwrap_or("something");
        let tip = format!("Died here after {}, killed by {killer}", duration(i64::from(v.died_at)));
        let gr = Rect::from_min_size(pos2(x + ICON - 40.0, y + ICON - 44.0), vec2(46.0, 46.0));
        if let Some(t) = grave_icon(ui.ctx()) {
            painter.image(t.id(), gr, uv(), Color32::WHITE);
        }
        // at the right, where NOT COMPLETED stands otherwise (a death is never that too)
        let tw = crate::widgets::tag_width(painter, "DIED");
        let br = crate::widgets::tag(painter, pos2(rx - 10.0 - tw, name.center().y), "DIED", crate::widgets::tag_colour::DIED);
        widgets::tip(ui, gr, ("died-grave", v.start), &tip);
        widgets::tip(ui, br, ("died", v.start), &tip);
    }
    // Java `mates`: the guildmates who fought with you, in their look then, rows of two at the top right
    let shown = if current { app.dps_history.live.as_ref() } else { run };
    let fought = app.server.mates.fought(shown, &v.dungeon);
    if !fought.is_empty() {
        let key = format!("{}/{}", v.dungeon, v.start);
        if !current && !app.server.mates.looks.contains_key(&key) {
            crate::window::ask_later(ui.ctx(), Ask::Server(crate::window::ServerAsk::RunLooks(v.dungeon.clone(), v.start, v.duration_ms)));
        }
        let mates = app.server.mates.with(&key, &fought, &data.items.transform_skins);
        let mut tip = "With you:".to_string();
        let (right, top) = (r.right() - 10.0, r.top() + 8.0);
        let mut zone = Rect::NOTHING;
        for (i, (name, class, skin, t1, t2)) in mates.iter().enumerate() {
            let cls = data.classes.iter().find(|k| k.id == *class).map_or(String::new(), |k| format!(" ({})", k.name));
            tip.push_str(&format!("\n{name}{cls}"));
            if i >= 4 {
                continue;
            }
            let row = (i / 2) as f32;
            let in_row = (mates.len().min(4) - (i / 2) * 2).min(2);
            let col_from_right = (in_row - 1 - i % 2) as f32;
            let mr = Rect::from_min_size(pos2(right - 30.0 - col_from_right * 32.0, top + row * 32.0), vec2(30.0, 30.0));
            if let Some(t) = icons.skin(ui.ctx(), data, if *skin > 0 { *skin } else { *class }, *t1, *t2, 30) {
                painter.image(t.id(), mr, uv(), Color32::WHITE);
            }
            zone = zone.union(mr);
        }
        widgets::tip(ui, zone, ("mates", v.start), &tip);
    }
    clicked
}

const EXALT_STATS: [&str; 8] = ["DEX", "SPD", "VIT", "WIS", "DEF", "ATT", "MP", "HP"];

/// Java `whenText`: "14 Nov, 13:01  ·  10:25", "NOW  ·  since ..." for the one in progress.
fn when_text(zone: &lg_app::localtime::Zone, v: &Visit, current: bool, now: i64) -> String {
    let t = zone.local_date_time(v.start);
    let d = &t[..10];
    let label = format!("{} {}, {}", d[8..10].trim_start_matches('0'), MONTHS[d[5..7].parse::<usize>().unwrap_or(1) - 1], &t[11..16]);
    let dur = if v.duration_ms > 0 { v.duration_ms } else { now - v.start };
    format!("{}{label}  \u{00B7}  {}", if current { "NOW  \u{00B7}  since " } else { "" }, duration(dur))
}

/// Java `takenText`: "Dealt 421,756  ·  taken 5,649 in 60 hits  ·  biggest 195 (Marble Colossus)".
fn taken_text(data: &lg_gamedata::GameData, v: &Visit) -> String {
    let dealt: i64 = v.dealt.iter().map(|d| i64::from(*d)).sum();
    let mut dealt_text = if dealt > 0 { format!("Dealt {}  \u{00B7}  ", num(dealt)) } else { String::new() };
    let n = v.hit_damage.len();
    if n == 0 {
        return dealt_text + "No damage taken.";
    }
    let total: i64 = v.hit_damage.iter().map(|d| i64::from(*d)).sum();
    let mut biggest = 0;
    for i in 0..n {
        if v.hit_damage[i] > v.hit_damage[biggest] {
            biggest = i;
        }
    }
    let enemy = v.hit_enemy.get(biggest).copied().unwrap_or(0);
    let who = if enemy != 0 { format!(" ({})", hit_source(data, enemy)) } else { String::new() };
    let saves = v.amulet_saves.len();
    if saves > 0 {
        dealt_text = format!(
            "{}  \u{00B7}  {dealt_text}",
            if saves == 1 { "Amulet saved you once".to_string() } else { format!("Amulet saved you {saves} times") }
        );
    }
    // the other items that saved you, in the order they first did
    let mut others: Vec<(i32, usize)> = Vec::new();
    for item in &v.proc_item {
        match others.iter_mut().find(|o| o.0 == *item) {
            Some(o) => o.1 += 1,
            None => others.push((*item, 1)),
        }
    }
    for (item, n) in others.iter().rev() {
        let name = data.save_procs.get(item).map_or_else(|| format!("Item {item}"), |s| s.name.clone());
        let times = if *n == 1 { "once".to_string() } else { format!("{n} times") };
        dealt_text = format!("{name} saved you {times}  \u{00B7}  {dealt_text}");
    }
    format!("{dealt_text}taken {} in {} hits  \u{00B7}  biggest {}{who}", num(total), num(n as i64), v.hit_damage[biggest])
}

/// Java `DungeonVisits.hitSource`.
pub fn hit_source(data: &lg_gamedata::GameData, enemy: i32) -> String {
    if enemy > 0 {
        return data.object_name(enemy).unwrap_or("").to_string();
    }
    if enemy < 0 {
        return match data.tiles.get(&-enemy).map(|t| t.id_name.trim()).filter(|n| !n.is_empty()) {
            Some(n) => format!("Ground: {n}"),
            None => "Damaging ground".into(),
        };
    }
    "Ground or area effect".into()
}

/// The column on the right (Java `showDetail`): the dungeon, its boss fights, the damage graph, your death, the
/// exaltation progress.
/// Gives the run whose boss damage was asked for (None inside: the one in progress), with the boss clicked.
/// The modifiers' colour in a dungeon's detail.
pub(crate) const MODIFIER_GREEN: Color32 = Color32::from_rgb(0x6F, 0xCF, 0x73);

fn detail(ui: &mut Ui, c: &mut Ctx, v: &Visit, current: bool, side: Rect) -> Option<(Option<i64>, Option<usize>)> {
    let asked = std::cell::RefCell::new(None);
    let c_asks = std::cell::RefCell::new(Vec::new());
    let p = *c.p;
    let app = c.app;
    let zone = &app.zone;
    let data = app.world.data();
    let now = c.now;
    let icons = &mut *c.icons;
    let mut col = ui.new_child(egui::UiBuilder::new().max_rect(side));
    egui::ScrollArea::vertical().id_salt("dungeon-detail").show(&mut col, |ui| {
        let top = ui.cursor().min;
        let w = side.width() - 14.0;
        let mut y = top.y;
        let f = text(18.0);
        let fh = jtext::height(ui.painter(), &f);
        // the dungeon: its portal, name, when, fame
        y += widgets::section_box(
            ui,
            &p,
            pos2(top.x, y),
            w,
            "Dungeon",
            fixed::BLUE,
            |_, _| {},
            |ui, r| {
                let painter = ui.painter().clone();
                let portal = data.dungeons.portal_by_name.get(&v.dungeon).copied().unwrap_or(-1);
                let mut lines: Vec<(String, egui::FontId, Color32)> =
                    vec![(v.dungeon.clone(), text(26.0), p.ink), (when_text(&app.zone, v, current, now), f.clone(), fixed::MUTED)];
                if v.late {
                    lines.push((
                        "Joined late: the sniffer started in the middle of it".into(),
                        f.clone(),
                        Color32::from_rgb(0xF2, 0xC2, 0x30),
                    ));
                }
                let gained = dungeon_visits::fame_gained(v, &app.characters);
                if gained > 0 {
                    lines.push((format!("+{} fame", num(gained)), text(18.0), p.gold));
                }
                if v.lantern_active_ms > 0 {
                    let a = v.lantern_active_ms as f64;
                    lines.push((
                        format!(
                            "Lantern: near it {:.0}% of {} ({})  \u{00B7}  close {:.0}%",
                            100.0 * v.lantern_range_ms as f64 / a,
                            duration(v.lantern_active_ms),
                            duration(v.lantern_range_ms),
                            100.0 * v.lantern_near_ms as f64 / a
                        ),
                        f.clone(),
                        fixed::MUTED,
                    ));
                }
                // its modifiers, as the game names them: green, to the right of the name
                let mods: Vec<String> = v
                    .modifiers
                    .iter()
                    .filter(|m| !m.starts_with('|'))
                    .map(|m| match data.dungeons.modifier_text.get(m) {
                        Some((_, about)) if !about.is_empty() => about.clone(),
                        Some((name, _)) => name.clone(),
                        None => m.clone(),
                    })
                    .collect();
                let mf = text(16.0);
                let mods_h = jtext::height(&painter, &mf) * mods.len() as f32;
                let th: f32 = lines.iter().map(|l| jtext::height(&painter, &l.1)).sum();
                let mut btn_h = 0.0;
                if !current {
                    let bw = jtext::width(&painter, "DELETE", &small()) + 32.0;
                    btn_h = 36.0;
                    let dr = Rect::from_min_size(pos2(r.right() - bw, r.top()), vec2(bw, btn_h));
                    let clicked = crate::inventory::button(ui, &p, dr, "Delete", true, "delete-visit");
                    widgets::tip(ui, dr, ("delete-tip", v.start), "Remove this dungeon from the list");
                    if clicked {
                        c_asks.borrow_mut().push(Ask::Confirm {
                            title: "Delete dungeon".into(),
                            text: format!(
                                "Are you sure you want to delete {} ({}) from the list?\nThis cannot be undone.",
                                v.dungeon,
                                when_text(zone, v, false, now)
                            ),
                            yes: "OK".into(),
                            no: "Cancel".into(),
                            then: Box::new(Ask::HideVisit(v.start)),
                        });
                    }
                }
                let h = th.max(64.0).max(btn_h).max(mods_h);
                let room = Rect::from_min_size(pos2(r.left(), r.top() + ((h - 64.0) / 2.0).floor()), vec2(64.0, 64.0));
                icons.draw_portal(ui.ctx(), &painter, data, portal, room, Color32::WHITE);
                let mut ty = r.top() + ((h - th) / 2.0).floor();
                // the effects right of the widest line (not crowding the lines under the name)
                let widest = lines.iter().map(|(t, font, _)| jtext::width(&painter, t, font)).fold(0.0f32, f32::max);
                for (t, font, color) in &lines {
                    let lr = jtext::draw(&painter, pos2(r.left() + 64.0 + 14.0, ty), Align2::LEFT_TOP, t, font, *color);
                    if std::ptr::eq(t, &lines[0].0) {
                        let mut my = lr.top();
                        for m in &mods {
                            jtext::draw(&painter, pos2(lr.left() + widest + 32.0, my), Align2::LEFT_TOP, m, &mf, MODIFIER_GREEN);
                            my += jtext::height(&painter, &mf);
                        }
                    }
                    if t.starts_with("Lantern:") {
                        widgets::tip(
                            ui,
                            lr,
                            ("lantern", v.start),
                            "While the lantern was there: near = within 3.5 tiles, close = within 1.75 tiles",
                        );
                    }
                    ty += jtext::height(&painter, font);
                }
                h
            },
        );
        // the boss fights: your place and DPS on each
        let run = if current { app.dps_history.live.as_ref() } else { dungeon_visits::run_of(v, &app.dps_history) };
        y += widgets::section_box(
            ui,
            &p,
            pos2(top.x, y),
            w,
            "Boss Fights",
            fixed::GOLD,
            |_, _| {},
            |ui, r| {
                let painter = ui.painter().clone();
                let Some(run) = run else {
                    jtext::draw(
                        &painter,
                        r.min,
                        Align2::LEFT_TOP,
                        if current { "No boss hit yet." } else { "No boss fought." },
                        &f,
                        fixed::MUTED,
                    );
                    return fh;
                };
                let mut ty = r.top();
                let which = if current { None } else { Some(run.start) };
                // as the DPS page shows it: bosses of the same name as one
                let run = &run.merged();
                // the main boss (the one with the most life; a guild hall's last block), else the last you hit
                let main = if run.guild_hall {
                    run.bosses.len().checked_sub(1)
                } else {
                    run.main_boss().map(|m| run.bosses.iter().position(|x| std::ptr::eq(x, m)).unwrap_or(0))
                };
                let with_me = |i: &usize| run.bosses[*i].players.iter().any(|x| x.me);
                let shown =
                    main.filter(with_me).map(|i| (i, true)).or_else(|| (0..run.bosses.len()).rev().find(with_me).map(|i| (i, false)));
                if let Some((bi, is_main)) = shown {
                    let b = &run.bosses[bi];
                    let place = b.players.iter().position(|x| x.me).unwrap_or(0);
                    let block_top = ty;
                    let me = &b.players[place];
                    let dps = f64::from(me.damage) / (b.fight_ms as f64 / 1000.0).max(1.0);
                    let t = format!(
                        "{}:  #{} of {}   \u{00B7}   {} DPS",
                        b.name.as_deref().unwrap_or(""),
                        place + 1,
                        b.players.len(),
                        num(dps.round() as i64)
                    );
                    jtext::draw(&painter, pos2(r.left(), ty), Align2::LEFT_TOP, &t, &f, p.ink);
                    ty += fh + 6.0;
                    // a small table: you and the one above and below (the next two when you are first or last)
                    let n = b.players.len();
                    let from = place.saturating_sub(1).min(n.saturating_sub(3));
                    let rows: Vec<(usize, &lg_app::dps_history::PlayerRow)> = b.players.iter().enumerate().skip(from).take(3).collect();
                    let tw = r.width().min(440.0);
                    let (head_h, row_h, pad) = (24.0, 26.0, 8.0);
                    let table = Rect::from_min_size(pos2(r.left(), ty), vec2(tw, head_h + rows.len() as f32 * row_h + 6.0));
                    painter.rect(table, 4.0, mix(Color32::BLACK, p.header, 0.3), Stroke::new(1.0, p.line), StrokeKind::Inside);
                    let (pct_r, dmg_r) = (table.right() - pad, table.right() - pad - 70.0);
                    let hf = text(15.0);
                    let hy = table.top() + head_h / 2.0;
                    jtext::draw(
                        &painter,
                        pos2(table.left() + pad, hy),
                        Align2::LEFT_CENTER,
                        if is_main { "MAIN BOSS" } else { "LAST BOSS" },
                        &hf,
                        fixed::MUTED,
                    );
                    jtext::draw(&painter, pos2(dmg_r, hy), Align2::RIGHT_CENTER, "DMG", &hf, fixed::MUTED);
                    jtext::draw(&painter, pos2(pct_r, hy), Align2::RIGHT_CENTER, "%", &hf, fixed::MUTED);
                    let top_dmg = rows.iter().map(|(_, pl)| pl.damage).max().unwrap_or(1).max(1);
                    let mut ry = table.top() + head_h;
                    for (k, pl) in &rows {
                        let row = Rect::from_min_size(pos2(table.left() + 3.0, ry), vec2(table.width() - 6.0, row_h - 2.0));
                        // a bar as long as the damage (the most of the three: all of it); yours in gold
                        let bar = Rect::from_min_size(row.min, vec2(row.width() * pl.damage.max(0) as f32 / top_dmg as f32, row.height()));
                        let tint = if pl.me { mix(p.gold, p.header, 0.3) } else { mix(p.ink, p.header, 0.09) };
                        painter.rect_filled(bar, 2.0, tint);
                        let cy = row.center().y;
                        let ink = if pl.me { p.gold } else { p.ink };
                        let name_x = table.left() + pad + 34.0;
                        if pl.me {
                            jtext::draw_bold(&painter, pos2(table.left() + pad, cy), Align2::LEFT_CENTER, &format!("#{}", k + 1), &f, ink);
                            jtext::draw_bold(&painter, pos2(name_x, cy), Align2::LEFT_CENTER, &pl.name, &f, ink);
                        } else {
                            jtext::draw(&painter, pos2(table.left() + pad, cy), Align2::LEFT_CENTER, &format!("#{}", k + 1), &f, ink);
                            jtext::draw(&painter, pos2(name_x, cy), Align2::LEFT_CENTER, &pl.name, &f, ink);
                        }
                        jtext::draw(&painter, pos2(dmg_r, cy), Align2::RIGHT_CENTER, &num(i64::from(pl.damage)), &f, ink);
                        jtext::draw(
                            &painter,
                            pos2(pct_r, cy),
                            Align2::RIGHT_CENTER,
                            &format!("{:.1}%", crate::dps::share(b, pl)),
                            &f,
                            p.gold,
                        );
                        ry += row_h;
                    }
                    ty = table.bottom();
                    // anywhere on it: that boss under DPS
                    let hit = Rect::from_min_max(pos2(r.left() - 4.0, block_top - 2.0), pos2(table.right() + 4.0, ty + 2.0));
                    let resp = ui.interact(hit, ui.scope_id().with(("boss-fight", bi)), egui::Sense::click());
                    if resp.hovered() {
                        painter.rect_stroke(table, 4.0, Stroke::new(1.0, p.gold), StrokeKind::Inside);
                    }
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        *asked.borrow_mut() = Some((which, Some(bi)));
                    }
                    ty += 8.0;
                }
                ty += 8.0;
                let bw = jtext::width(&painter, "SHOW BOSS DAMAGE", &small()) + 32.0;
                if crate::inventory::button(
                    ui,
                    &p,
                    Rect::from_min_size(pos2(r.left(), ty), vec2(bw, 36.0)),
                    "Show boss damage",
                    false,
                    "boss-damage",
                ) {
                    *asked.borrow_mut() = Some((which, None));
                }
                ty + 36.0 - r.top()
            },
        );
        // the damage: dealt above the line, taken below
        let fights = crate::damage_graph::fights(v, run);
        y += widgets::section_box(
            ui,
            &p,
            pos2(top.x, y),
            w,
            "Damage",
            fixed::RED,
            |_, _| {},
            |ui, r| {
                let painter = ui.painter().clone();
                jtext::draw(&painter, r.min, Align2::LEFT_TOP, &taken_text(data, v), &f, fixed::MUTED);
                let mut ty = r.top() + fh;
                let any_dealt = v.dealt.iter().any(|d| *d > 0);
                if v.hit_damage.is_empty() && !any_dealt && !current {
                    return ty - r.top();
                }
                ty += 8.0;
                let n = crate::damage_graph::dangerous(v, crate::damage_graph::WINDOW_MS, now);
                let caption = format!("Per 2 s  \u{00B7}  {n} over 30% / 300").to_uppercase();
                let cr = jtext::draw(&painter, pos2(r.left(), ty), Align2::LEFT_TOP, &caption, &small(), p.ink_soft);
                widgets::tip(
                    ui,
                    cr,
                    ("graph-caption", v.start),
                    "Damage taken added up per 2 seconds; orange: 30% of your life or 300 damage in one of them",
                );
                ty += jtext::height(&painter, &small()) + 2.0;
                let gh = crate::damage_graph::height(&fights);
                let gr = Rect::from_min_size(pos2(r.left(), ty), vec2(r.width(), gh));
                let view = crate::damage_graph::view_of(ui.ctx(), v.start);
                let bar = crate::damage_graph::paint(&painter, ui.ctx(), icons, data, &p, v, &fights, now, gr, view);
                let graph = ui.interact(gr, ui.scope_id().with("graph"), Sense::click());
                if let Some(pos) = graph.hover_pos()
                    && let Some(t) = crate::damage_graph::tip(data, v, &fights, now, gr, pos, view)
                {
                    crate::damage_graph::show_tip(ui.ctx(), &p, pos, &t);
                }
                // a teardrop: scroll so its slice is in the middle
                if graph.clicked()
                    && let Some(pos) = graph.interact_pointer_pos()
                    && let Some(to) = crate::damage_graph::teardrop_click(v, &fights, now, gr, pos, view)
                {
                    crate::damage_graph::set_view(ui.ctx(), v.start, Some(to));
                }
                ty += gh;
                if let Some((at, len)) = bar {
                    // the scrollbar under it: dragged or clicked, the window moves (back at the end: it follows again)
                    ty += 2.0;
                    let track = Rect::from_min_size(pos2(r.left(), ty), vec2(r.width(), 18.0));
                    let inner = track.width() - 6.0;
                    let tw = (len * inner).max(20.0);
                    let thumb = Rect::from_min_size(pos2(track.left() + 3.0 + at * inner, track.top() + 5.0), vec2(tw, 8.0));
                    let bar = ui.interact(track, ui.scope_id().with(("graph-bar", v.start)), Sense::click_and_drag());
                    painter.rect_filled(thumb, 4.0, if bar.dragged() || bar.hovered() { p.ink_soft } else { p.line });
                    if (bar.dragged() || bar.clicked())
                        && let Some(pos) = bar.interact_pointer_pos()
                    {
                        let (total, extent) = crate::damage_graph::seconds(v, now, gr);
                        let max = total.max(extent);
                        // the thumb's middle under the pointer
                        let f = ((pos.x - track.left() - 3.0 - tw / 2.0) / inner).clamp(0.0, 1.0);
                        let to = ((f * max as f32).round() as i64).clamp(0, max - extent);
                        crate::damage_graph::set_view(ui.ctx(), v.start, if to >= max - extent { None } else { Some(to) });
                    }
                    ty += 18.0;
                }
                ty - r.top()
            },
        );
        if v.died_at >= 0 {
            y += widgets::section_box(ui, &p, pos2(top.x, y), w, "Death", fixed::RED, |_, _| {}, |ui, r| death(ui, &p, icons, data, v, r));
        }
        y += widgets::section_box(
            ui,
            &p,
            pos2(top.x, y),
            w,
            "Exaltations",
            fixed::PURPLE,
            |_, _| {},
            |ui, r| {
                let painter = ui.painter().clone();
                if v.exalts.is_empty() {
                    jtext::draw(
                        &painter,
                        r.min,
                        Align2::LEFT_TOP,
                        if current { "No exaltation progress yet." } else { "No exaltation progress in this dungeon." },
                        &f,
                        fixed::MUTED,
                    );
                    return fh;
                }
                let mut ty = r.top();
                let full = *lg_app::exalt_store::THRESHOLDS.last().expect("thresholds");
                for e in merged(v) {
                    let cy = ty + 18.0;
                    if let Some(t) = icons.object(ui.ctx(), data, e.class_type, 32) {
                        painter.image(t.id(), Rect::from_min_size(pos2(r.left(), cy - 16.0), vec2(32.0, 32.0)), uv(), Color32::WHITE);
                    }
                    let cls = data
                        .classes
                        .iter()
                        .find(|k| k.id == e.class_type)
                        .map_or_else(|| format!("Class {}", e.class_type), |k| k.name.clone());
                    jtext::draw(&painter, pos2(r.left() + 40.0, cy), Align2::LEFT_CENTER, &cls, &f, p.ink);
                    let x = r.left() + 150.0 + 10.0;
                    if let Some(t) = icons.object(ui.ctx(), data, STAT_POTION[EXALT_POTION[e.stat.clamp(0, 7) as usize]], 20) {
                        painter.image(t.id(), Rect::from_min_size(pos2(x, cy - 10.0), vec2(20.0, 20.0)), uv(), Color32::WHITE);
                    }
                    let earned = lg_app::exalt_store::level(e.after) - lg_app::exalt_store::level(e.before);
                    let t = if e.before >= full {
                        "Already exalted".to_string()
                    } else if e.after >= full {
                        "Exalted".to_string()
                    } else {
                        format!(
                            "{} {}/{} (+{}){}",
                            EXALT_STATS[e.stat.clamp(0, 7) as usize],
                            e.after,
                            full,
                            e.after - e.before,
                            if earned > 0 {
                                format!(
                                    "  \u{00B7}  exaltation {}/{}!",
                                    lg_app::exalt_store::level(e.after),
                                    lg_app::exalt_store::THRESHOLDS.len()
                                )
                            } else {
                                String::new()
                            }
                        )
                    };
                    jtext::draw(&painter, pos2(x + 28.0, cy), Align2::LEFT_CENTER, &t, &f, if e.after >= full { p.gold } else { p.ink });
                    ty += 36.0;
                }
                ty - r.top()
            },
        );
        let drops = visit_drops(app, v, current);
        // its shareable loot on one card, posted to your webhooks on a click
        let can_share = crate::loot_card::of_visit(app, v, current).is_some();
        let v_start = v.start;
        y += widgets::section_box(
            ui,
            &p,
            pos2(top.x, y),
            w,
            "Loot",
            fixed::GOLD,
            |ui, ar| {
                if !can_share {
                    return;
                }
                use crate::discord_state::{Post, share};
                let (label, note) = match share() {
                    Post::Sending(k) if k == v_start => ("Sending...", None),
                    Post::Sent { bag: k, at } if k == v_start && now - at < 8_000 => ("Share", Some(("Posted", fixed::GREEN))),
                    Post::Failed { bag: k, at, .. } if k == v_start && now - at < 15_000 => ("Share", Some(("Failed", fixed::RED))),
                    _ => ("Share", None),
                };
                let bw = jtext::width(ui.painter(), &label.to_uppercase(), &widgets::small()) + 28.0;
                let br = Rect::from_min_size(pos2(ar.right() - bw, ar.top()), vec2(bw, ar.height()));
                if crate::inventory::button(ui, &p, br, label, false, "share-dungeon") && label == "Share" {
                    c_asks.borrow_mut().push(Ask::Discord(crate::window::DiscordAsk::ShareVisit(v_start)));
                }
                widgets::tip(ui, br, ("share-dungeon", v_start), "Post this dungeon's loot as one card to your Discord webhooks");
                if let Some((t, c)) = note {
                    jtext::draw(ui.painter(), pos2(br.left() - 10.0, br.center().y), Align2::RIGHT_CENTER, t, &text(17.0), c);
                }
            },
            |ui, r| {
                let painter = ui.painter().clone();
                if drops.is_empty() {
                    jtext::draw(
                        &painter,
                        r.min,
                        Align2::LEFT_TOP,
                        if current { "No loot yet." } else { "No loot from this dungeon." },
                        &f,
                        fixed::MUTED,
                    );
                    return fh;
                }
                let mut ty = r.top();
                for (k, (id, find)) in drops.iter().enumerate() {
                    let row = Rect::from_min_size(pos2(r.left(), ty), vec2(r.width(), 36.0));
                    let resp = ui.interact(row, ui.scope_id().with(("loot", v.start, k)), Sense::click());
                    if resp.hovered() {
                        painter.rect_filled(row.expand2(vec2(4.0, 0.0)), 4.0, p.ink.gamma_multiply(0.08));
                    }
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        crate::window::open_later(ui.ctx(), format!("Inventory:item:{id}"));
                    }
                    let cy = ty + 18.0;
                    if let Some(t) = icons.object(ui.ctx(), data, *id, 32) {
                        painter.image(t.id(), Rect::from_min_size(pos2(r.left(), cy - 16.0), vec2(32.0, 32.0)), uv(), Color32::WHITE);
                    }
                    let name = data.items.item(*id).map_or_else(|| format!("Item {id}"), |i| i.name.clone());
                    let n = jtext::draw(&painter, pos2(r.left() + 40.0, cy), Align2::LEFT_CENTER, &name, &f, p.ink);
                    if let Some(t) = crate::profile::bag_id(&find.bag).and_then(|b| icons.object(ui.ctx(), data, b, 24)) {
                        painter.image(
                            t.id(),
                            Rect::from_min_size(pos2(n.right() + 10.0, cy - 12.0), vec2(24.0, 24.0)),
                            uv(),
                            Color32::WHITE,
                        );
                    }
                    let when = app.zone.local_date_time(find.at);
                    jtext::draw(&painter, pos2(r.right(), cy), Align2::RIGHT_CENTER, when.get(11..16).unwrap_or(""), &f, fixed::MUTED);
                    ty += 36.0;
                }
                ty - r.top()
            },
        );
        let gy = y;
        y += widgets::section_box(
            ui,
            &p,
            pos2(top.x, y),
            w,
            "Guild",
            fixed::GREEN,
            |_, _| {},
            |ui, r| guild(ui, &p, icons, app, v, run, &fights, current, now, r),
        );
        crate::guide::mark(ui, "battles.guild", Rect::from_min_size(pos2(top.x, gy), vec2(w, y - gy)));
        ui.allocate_exact_size(vec2(w, y - top.y), Sense::hover());
    });
    c.asks.extend(c_asks.take());
    asked.take()
}

/// What the days' sums were worked out for: the dungeons shown (how many, the newest), whose, and the second.
type SumsStamp = (usize, i64, Option<i32>, i64);

/// The "Show" picks at work: the drops' times by dungeon (looked up per visit), and which picks are on.
struct Shows {
    on: [bool; 5],
    drops: HashMap<String, Vec<i64>>,
}

impl Shows {
    fn new(app: &lg_app::App, on: [bool; 5]) -> Shows {
        let mut drops: HashMap<String, Vec<i64>> = HashMap::new();
        if on[2] {
            for (_, e) in app.collection.all() {
                for f in e.history.iter().flatten().filter(|f| f.source == lg_app::collection::DROP) {
                    drops.entry(f.r#where.clone()).or_default().push(f.at);
                }
            }
            for t in drops.values_mut() {
                t.sort_unstable();
            }
        }
        Shows { on, drops }
    }

    /// The visit has any of the picks on.
    fn any(&self, app: &lg_app::App, v: &Visit) -> bool {
        let data = app.world.data();
        let procs = || !v.amulet_saves.is_empty() || v.proc_item.iter().any(|i| saver_rank(data, *i).is_some());
        let exalts = || v.exalts.iter().any(|e| e.after > e.before);
        let loot = || {
            self.drops.get(&v.dungeon).is_some_and(|t| {
                let end = v.start + v.duration_ms.max(0) + 60_000;
                let i = t.partition_point(|&at| at < v.start);
                t.get(i).is_some_and(|&at| at <= end)
            })
        };
        let mates = || !app.server.mates.fought(dungeon_visits::run_of(v, &app.dps_history), &v.dungeon).is_empty();
        let died = || v.died_at >= 0;
        (self.on[0] && procs()) || (self.on[1] && exalts()) || (self.on[2] && loot()) || (self.on[3] && mates()) || (self.on[4] && died())
    }
}

/// Where an item that saved you stands on a tile (None: not shown for now): the Protective Matrix, the Amulet of
/// Restoration, the Heart of the Eternal Pyre.
fn saver_rank(data: &lg_gamedata::GameData, item: i32) -> Option<u8> {
    if item == AMULET {
        return Some(1);
    }
    let name = &data.save_procs.get(&item)?.name;
    if name.contains("Protective Matrix") {
        Some(0)
    } else if name.contains("Eternal Pyre") {
        Some(2)
    } else {
        None
    }
}

/// The drops you got in a visit (and in the minute after it, as a bag picked up on the way out), oldest first.
fn visit_drops<'a>(app: &'a lg_app::App, v: &Visit, current: bool) -> Vec<(i32, &'a lg_app::collection::Find)> {
    let end = if current { i64::MAX } else { v.start + v.duration_ms.max(0) + 60_000 };
    app.collection.drops_in(&v.dungeon, v.start, end)
}

/// Java's derived bold.
fn bold(painter: &egui::Painter, at: egui::Pos2, align: Align2, t: &str, font: &egui::FontId, color: Color32) -> Rect {
    jtext::draw_bold(painter, at, align, t, font, color)
}

const DODGE_STOPS: [(u8, u8, u8); 4] = [(0xE0, 0x53, 0x3F), (0xE8, 0x89, 0x3A), (0xE6, 0xC8, 0x4A), (0x5D, 0xBB, 0x63)];

/// Shots Dodged 0..100 along red, orange, yellow, green.
fn dodge_color(pct: f64) -> Color32 {
    let t = (pct / 100.0).clamp(0.0, 1.0) * 3.0;
    let k = (t as usize).min(2);
    let f = t - k as f64;
    let (a, b) = (DODGE_STOPS[k], DODGE_STOPS[k + 1]);
    let m = |x: u8, y: u8| (f64::from(x) + (f64::from(y) - f64::from(x)) * f).round() as u8;
    Color32::from_rgb(m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// The players' colours (shown when their look is unknown): you first, then the guildmates in turn.
const GUILD_COLORS: [Color32; 8] = [
    Color32::from_rgb(0xE5, 0xB2, 0x3A),
    Color32::from_rgb(0x5F, 0xA3, 0x43),
    Color32::from_rgb(0x4C, 0x8F, 0xE0),
    Color32::from_rgb(0xB3, 0x6B, 0xE0),
    Color32::from_rgb(0xE0, 0x67, 0x9C),
    Color32::from_rgb(0x3F, 0xC4, 0xD6),
    Color32::from_rgb(0xE8, 0x8A, 0x3A),
    Color32::from_rgb(0xC0, 0x50, 0x3C),
];

/// One player compared (Java's series, row, max HP and quick slot items).
struct Mate {
    name: String,
    color: Color32,
    at: Vec<i64>,
    damage: Vec<i32>,
    look: Option<(i32, i32, i32, i32)>,
    max_hp: i32,
    /// Items used from a quick slot and when (None: not known).
    quick: Option<Vec<i32>>,
    quick_at: Option<Vec<i64>>,
}

/// Java `guildmates`: the guildmates who were in the visit and finished its final boss with you join the list; what
/// to say above them (why they are not (yet) there), or None when all are in.
fn guildmates(
    app: &lg_app::App,
    v: &Visit,
    run: Option<&lg_app::dps_history::Run>,
    current: bool,
    mates: &mut Vec<Mate>,
    ask: &mut Vec<Ask>,
) -> Option<String> {
    use crate::window::ServerAsk;
    let s = &app.server;
    if s.state != lg_app::server::State::Online || s.user.is_none() {
        return Some("Log in to a Loot Gobbler server to compare with your guildmates.".into());
    }
    if current {
        return Some("Your guildmates are added once you have left the dungeon.".into());
    }
    let key = format!("{}/{}", v.dungeon, v.start);
    let looks = match s.mates.looks.get(&key) {
        None => {
            ask.push(Ask::Server(ServerAsk::RunLooks(v.dungeon.clone(), v.start, v.duration_ms)));
            return Some("Asking the server for your guildmates...".into());
        }
        Some(lg_app::guild::Looks::Asking) => return Some("Asking the server for your guildmates...".into()),
        Some(lg_app::guild::Looks::Failed) => return Some("The server could not answer right now.".into()),
        Some(lg_app::guild::Looks::Got(l)) => l,
    };
    let data = app.world.data();
    let fought = s.mates.fought(run, &v.dungeon);
    let in_table: HashMap<String, (String, i32, i32, i32, i32)> =
        s.mates.with(&key, &fought, &data.items.transform_skins).into_iter().map(|w| (w.0.to_lowercase(), w)).collect();
    // who finished the final boss: in its damage table, and only if it died (not when that cannot be told)
    let last = run.and_then(|r| r.main_boss());
    let mut finished: std::collections::HashSet<String> = std::collections::HashSet::new();
    if let Some(b) = last
        && dungeon_visits::completed(v, &app.dps_history, app.world.data()) != Some(false)
    {
        finished.extend(b.players.iter().map(|p| p.name.to_lowercase()));
    }
    let mut left_out = Vec::new();
    let mut names: Vec<&String> = looks.keys().collect();
    names.sort();
    for name in names {
        let all = &looks[name];
        let Some(visit) = all.iter().find(|l| l.source == "visit") else { continue };
        if !finished.contains(name) {
            left_out.push(visit.player.clone());
            continue;
        }
        let look = match in_table.get(name) {
            Some(w) => Some((w.1, w.2, w.3, w.4)),
            None => {
                // a guildmate who fought no boss with you: their saved look, else their character played last
                let l = if visit.class_type > 0 {
                    Some(visit)
                } else {
                    all.iter().filter(|x| x.source == "character").max_by_key(|x| x.last_played)
                };
                l.filter(|l| l.class_type > 0).map(|l| (l.class_type, l.skin, l.tex1, l.tex2))
            }
        };
        mates.push(Mate {
            name: visit.player.clone(),
            color: GUILD_COLORS[mates.len() % GUILD_COLORS.len()],
            at: visit.hit_at.clone(),
            damage: visit.hit_damage.clone(),
            look,
            max_hp: visit.max_hp,
            quick: visit.quick_used.clone(),
            quick_at: visit.quick_at.clone(),
        });
    }
    let awaited = s.mates.awaited(&key, &fought);
    if !awaited.is_empty() {
        let left = v.start + v.duration_ms;
        let retrying = c_now() - left + lg_app::guild::RETRY_MS <= lg_app::guild::RETRY_FOR_MS;
        if retrying {
            ask.push(Ask::Server(ServerAsk::RetryLooks(key)));
            return Some(format!("Waiting for {} to sync this run...", awaited.join(", ")));
        }
        return Some(format!("Not on the server: {}", awaited.join(", ")));
    }
    if !left_out.is_empty() {
        return Some(match last {
            None => format!("No final boss fought, so no guildmates are compared: {}", left_out.join(", ")),
            Some(b) => format!(
                "Only guildmates who finished {} are compared. Left out: {}",
                b.name.as_deref().unwrap_or("null"),
                left_out.join(", ")
            ),
        });
    }
    (mates.len() == 1).then(|| "No guildmates with Loot Gobbler were in this dungeon.".into())
}

fn c_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

/// Java `place`: the player's place in one fact, 1 for the best; equal values share a place.
fn place(values: &[f64], i: usize, higher_better: bool) -> usize {
    1 + values.iter().filter(|v| if higher_better { **v > values[i] } else { **v < values[i] }).count()
}

/// Java `guildSection` and `facts`: you and the guildmates ranked four ways, worst first (Most Critical Hits,
/// Biggest Slap, Shots Dodged, Quickslots Used), then a podium of who did best over all four.
#[allow(clippy::too_many_arguments)]
fn guild(
    ui: &mut Ui,
    p: &Palette,
    icons: &mut crate::icons::Icons,
    app: &lg_app::App,
    v: &Visit,
    run: Option<&lg_app::dps_history::Run>,
    fights: &[crate::damage_graph::Fight],
    current: bool,
    now: i64,
    r: Rect,
) -> f32 {
    let painter = ui.painter().clone();
    let data = app.world.data();
    let f = text(18.0);
    let fh = jtext::height(&painter, &f);
    let big = text(21.0);
    let mut y = r.top();
    // you first; the guildmates join once the server has answered
    let me =
        run.and_then(|run| run.bosses.iter().find_map(|b| b.players.iter().find(|x| x.me))).map(|m| (m.class_type, m.skin, m.tex1, m.tex2));
    let look_now = if v.look.is_none() && current { dungeon_visits::look_now(&app.characters) } else { None };
    let look =
        me.or_else(|| v.look.as_ref().or(look_now.as_ref()).filter(|l| l.class_type > 0).map(|l| (l.class_type, l.skin, l.tex1, l.tex2)));
    let mut players = vec![Mate {
        name: app.characters.player_name.clone().unwrap_or_else(|| "You".into()),
        color: GUILD_COLORS[0],
        at: v.hit_time.iter().map(|t| i64::from(*t)).collect(),
        damage: v.hit_damage.clone(),
        look,
        max_hp: v.max_hp,
        quick: Some(v.quick_item.clone()),
        quick_at: Some(v.quick_time.iter().map(|t| i64::from(*t)).collect()),
    }];
    let mut asks = Vec::new();
    if let Some(note) = guildmates(app, v, run, current, &mut players, &mut asks) {
        jtext::draw(&painter, pos2(r.left(), y), Align2::LEFT_TOP, &note, &f, fixed::MUTED);
        y += fh + 6.0;
    }
    for a in asks {
        crate::window::ask_later(ui.ctx(), a);
    }
    // the time fighting bosses, overlapping fights joined
    let mut spans: Vec<(i64, i64)> = Vec::new();
    for fi in fights {
        match spans.last_mut() {
            Some(l) if fi.from <= l.1 => l.1 = l.1.max(fi.to),
            _ => spans.push((fi.from, fi.to)),
        }
    }
    let during = |t: i64| spans.iter().any(|s| t >= s.0 && t <= s.1);
    let all = spans.is_empty();
    let counted: i64 = spans.iter().map(|s| s.1 - s.0).sum();
    let scope = if all {
        "No boss fought: these count the whole visit.".to_string()
    } else {
        format!("Counted during the boss fights only ({}).", duration(counted))
    };
    jtext::draw(&painter, pos2(r.left(), y), Align2::LEFT_TOP, &scope, &f, fixed::MUTED);
    y += fh + 8.0;
    let dur = if current { now - v.start } else { v.duration_ms };
    let minutes = (if all { dur } else { counted }).max(1000) as f64 / 60_000.0;
    let baseline = app.server.guild_settings.baseline_hpm;
    let n = players.len();
    let (mut critical, mut hurt, mut dodged, mut used) = (vec![0.0f64; n], vec![0.0f64; n], vec![0.0f64; n], vec![0.0f64; n]);
    let mut shown: Vec<Option<Vec<i32>>> = Vec::new();
    for (i, pl) in players.iter().enumerate() {
        let mut hits: Vec<(i64, i64)> =
            (0..pl.at.len().min(pl.damage.len())).map(|k| (pl.at[k], i64::from(pl.damage[k]))).filter(|h| all || during(h.0)).collect();
        hits.sort_by_key(|h| h.0);
        let thr = if pl.max_hp > 0 { 300.min((f64::from(pl.max_hp) * 0.30).round() as i64) } else { 300 };
        let mut slices: HashMap<i64, i64> = HashMap::new();
        for h in &hits {
            *slices.entry(h.0.div_euclid(2000)).or_default() += h.1;
        }
        critical[i] = slices.values().filter(|d| **d >= thr).count() as f64;
        let (mut sum, mut a) = (0i64, 0usize);
        for b in 0..hits.len() {
            sum += hits[b].1;
            while hits[b].0 - hits[a].0 >= 1000 {
                sum -= hits[a].1;
                a += 1;
            }
            hurt[i] = hurt[i].max(sum as f64);
        }
        let hpm = hits.len() as f64 / minutes;
        dodged[i] = (100.0 - if hpm <= 0.0 { 0.0 } else { 100.0 * hpm / (hpm + baseline) }).round();
        let items = pl.quick.as_ref().map(|items| match &pl.quick_at {
            Some(at) if !all && at.len() == items.len() => (0..items.len()).filter(|k| during(at[*k])).map(|k| items[k]).collect(),
            _ => items.clone(),
        });
        used[i] = items.as_ref().map_or(0.0, |x| x.len() as f64);
        shown.push(items);
    }
    let row_h = 36.0f32.max(jtext::height(&painter, &big)) + 2.0;
    let title_h = jtext::height(&painter, &big);
    let look_of = |icons: &mut crate::icons::Icons, i: usize, size: u32| {
        players[i].look.and_then(|(class, skin, t1, t2)| icons.skin(ui.ctx(), data, if skin > 0 { skin } else { class }, t1, t2, size))
    };
    // the quick slot items: "3x" and the icon, the most used first; "none", or "-" when not known
    let quick_counts = |i: usize| -> Option<Vec<(i32, usize)>> {
        shown[i].as_ref().map(|items| {
            let mut counts: Vec<(i32, usize)> = Vec::new();
            for it in items {
                match counts.iter_mut().find(|c| c.0 == *it) {
                    Some(c) => c.1 += 1,
                    None => counts.push((*it, 1)),
                }
            }
            counts.sort_by_key(|c| std::cmp::Reverse(c.1));
            counts
        })
    };
    let value_w = |k: usize, i: usize| -> f32 {
        match k {
            0 => jtext::bold_width(&painter, &format!("{}", critical[i] as i64), &big),
            1 => jtext::bold_width(&painter, &format!("{} HP", num(hurt[i] as i64)), &big),
            2 => jtext::bold_width(&painter, &format!("{:.0}%", dodged[i]), &big),
            _ => match quick_counts(i) {
                None => jtext::bold_width(&painter, "-", &big),
                Some(c) if c.is_empty() => jtext::bold_width(&painter, "none", &big),
                Some(c) => {
                    c.iter().map(|c| jtext::bold_width(&painter, &format!("{}x", c.1), &f) + 2.0 + 24.0).sum::<f32>()
                        + 6.0 * (c.len() as f32 - 1.0)
                }
            },
        }
    };
    let titles = ["Most Critical Hits", "Biggest Slap", "Shots Dodged", "Quickslots Used"];
    let values = [&critical, &hurt, &dodged, &used];
    let (mut x, mut line_h) = (r.left(), 0.0f32);
    for (k, title) in titles.iter().enumerate() {
        // worst first: the highest value; equal ones in the order they came
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|a, b| values[k][*b].total_cmp(&values[k][*a]));
        let vw = (0..n).map(|i| value_w(k, i)).fold(0.0, f32::max);
        let fw = jtext::bold_width(&painter, title, &big).max(8.0 + 36.0 + 8.0 + vw + 8.0);
        let fh_all = title_h + 4.0 + n as f32 * row_h;
        if x > r.left() && x + fw > r.right() {
            x = r.left();
            y += line_h + 14.0;
            line_h = 0.0;
        }
        bold(&painter, pos2(x, y), Align2::LEFT_TOP, title, &big, fixed::GOLD);
        let mut ry = y + title_h + 4.0;
        for i in order {
            let cy = ry + row_h / 2.0;
            let lr = Rect::from_min_size(pos2(x + 8.0, cy - 18.0), vec2(36.0, 36.0));
            match look_of(icons, i, 36) {
                Some(t) => {
                    painter.image(t.id(), lr, uv(), Color32::WHITE);
                }
                None => {
                    painter.rect_filled(lr, 0.0, players[i].color);
                }
            }
            widgets::tip(ui, Rect::from_min_size(pos2(x, ry), vec2(fw, row_h)), ("fact", k, i), &players[i].name);
            let vx = x + 8.0 + 36.0 + 8.0;
            match k {
                3 => match quick_counts(i) {
                    Some(c) if !c.is_empty() => {
                        let mut qx = vx;
                        for (it, cnt) in &c {
                            let t = bold(&painter, pos2(qx, cy), Align2::LEFT_CENTER, &format!("{cnt}x"), &f, p.ink);
                            qx = t.right() + 2.0;
                            if let Some(tx) = icons.object(ui.ctx(), data, *it, 24) {
                                painter.image(tx.id(), Rect::from_min_size(pos2(qx, cy - 12.0), vec2(24.0, 24.0)), uv(), Color32::WHITE);
                            }
                            let name = data.items.item(*it).map_or(format!("Item {it}"), |x| x.name.clone());
                            widgets::tip(ui, Rect::from_min_size(pos2(qx, cy - 12.0), vec2(24.0, 24.0)), ("quick", i, *it), &name);
                            qx += 24.0 + 6.0;
                        }
                    }
                    other => {
                        bold(&painter, pos2(vx, cy), Align2::LEFT_CENTER, if other.is_none() { "-" } else { "none" }, &big, p.ink);
                    }
                },
                2 => {
                    bold(&painter, pos2(vx, cy), Align2::LEFT_CENTER, &format!("{:.0}%", dodged[i]), &big, dodge_color(dodged[i]));
                }
                1 => {
                    bold(&painter, pos2(vx, cy), Align2::LEFT_CENTER, &format!("{} HP", num(hurt[i] as i64)), &big, p.ink);
                }
                _ => {
                    bold(&painter, pos2(vx, cy), Align2::LEFT_CENTER, &format!("{}", critical[i] as i64), &big, p.ink);
                }
            }
            ry += row_h;
        }
        line_h = line_h.max(fh_all);
        x += fw + 36.0;
    }
    y += line_h + 20.0;
    // the podium: the average place over the four (1 = best: the lowest value, the highest Shots Dodged)
    let mut average = vec![0.0f64; n];
    for vals in [&critical, &hurt, &used] {
        for (i, a) in average.iter_mut().enumerate() {
            *a += place(vals, i, false) as f64 / 4.0;
        }
    }
    for (i, a) in average.iter_mut().enumerate() {
        *a += place(&dodged, i, true) as f64 / 4.0;
    }
    let mut best: Vec<usize> = (0..n).collect();
    best.sort_by(|a, b| average[*a].total_cmp(&average[*b]));
    let (col, gap, name_h) = (96.0f32, 6.0f32, 18.0f32);
    let blocks = [64.0f32, 44.0, 30.0];
    let medals = [Color32::from_rgb(0xE5, 0xB2, 0x3A), Color32::from_rgb(0xB9, 0xC0, 0xC8), Color32::from_rgb(0xC0, 0x7A, 0x3C)];
    let places = n.min(3);
    let look_h: f32 = (0..places).map(|k| if k == 0 { 56.0 } else { 48.0 }).fold(0.0, f32::max);
    let base = y + blocks[0] + look_h + name_h + 4.0;
    for (column, place_k) in [1usize, 0, 2].iter().enumerate() {
        if *place_k >= places {
            continue;
        }
        let i = best[*place_k];
        let x0 = r.left() + column as f32 * (col + gap);
        let top = base - blocks[*place_k];
        let medal = medals[*place_k];
        let dark = Color32::from_rgb((medal.r() as f32 * 0.7) as u8, (medal.g() as f32 * 0.7) as u8, (medal.b() as f32 * 0.7) as u8);
        painter.rect_filled(Rect::from_min_size(pos2(x0, top), vec2(col, blocks[*place_k])), 0.0, dark);
        painter.rect_filled(Rect::from_min_size(pos2(x0, top), vec2(col, 6.0)), 0.0, medal);
        bold(
            &painter,
            pos2(x0 + col / 2.0, top + 6.0 + ((blocks[*place_k] - 6.0) / 2.0).floor()),
            Align2::CENTER_CENTER,
            &(place_k + 1).to_string(),
            &text(if *place_k == 0 { 26.0 } else { 20.0 }),
            Color32::from_white_alpha(200),
        );
        let size = if *place_k == 0 { 56.0 } else { 48.0 };
        let lr = Rect::from_min_size(pos2(x0 + (col - size) / 2.0, top - size), vec2(size, size));
        match look_of(icons, i, size as u32) {
            Some(t) => {
                painter.image(t.id(), lr, uv(), Color32::WHITE);
            }
            None => {
                painter.rect_filled(lr, 0.0, players[i].color);
            }
        }
        let shown_name = widgets::fit(&painter, &players[i].name, &f, col - 4.0);
        bold(&painter, pos2(x0 + col / 2.0, top - size - name_h / 2.0), Align2::CENTER_CENTER, &shown_name, &f, Color32::WHITE);
        let tip = format!("{}: average place {:.2} of {n} (1 = best)", players[i].name, average[i]);
        widgets::tip(ui, Rect::from_min_max(pos2(x0, top - size - name_h), pos2(x0 + col, base)), ("podium", *place_k), &tip);
    }
    base - r.top()
}

/// Java `deathRecap`: what killed you, and every hit in the 10 s before, the killing one last and bold.
fn death(ui: &mut Ui, p: &Palette, icons: &mut crate::icons::Icons, data: &lg_gamedata::GameData, v: &Visit, r: Rect) -> f32 {
    let painter = ui.painter().clone();
    let f = text(18.0);
    let fh = jtext::height(&painter, &f);
    let killer = v.killed_by.as_deref().filter(|k| !k.trim().is_empty()).unwrap_or("?");
    let head = format!("Killed by {killer} after {}", duration(i64::from(v.died_at)));
    bold(&painter, r.min, Align2::LEFT_TOP, &head, &f, p.ink);
    let mut ty = r.top() + fh;
    let hits: Vec<(i32, i32, i32)> = (0..v.hit_time.len())
        .filter_map(|i| {
            let before = v.died_at - v.hit_time[i];
            (0..=10_000).contains(&before).then(|| (before, v.hit_damage[i], v.hit_enemy[i]))
        })
        .collect();
    let total: i64 = hits.iter().map(|h| i64::from(h.1)).sum();
    let sum = if hits.is_empty() {
        "No hits recorded in the last 10 s.".to_string()
    } else {
        format!(
            "{} hits, {} damage in the last 10 s{}",
            hits.len(),
            num(total),
            if v.max_hp > 0 { format!(" ({:.0}% of your life)", 100.0 * total as f64 / f64::from(v.max_hp)) } else { String::new() }
        )
    };
    jtext::draw(&painter, pos2(r.left(), ty), Align2::LEFT_TOP, &sum, &f, fixed::MUTED);
    ty += fh + 6.0;
    let names: Vec<String> = hits.iter().map(|h| hit_source(data, h.2)).collect();
    let when_w = hits.iter().map(|h| jtext::width(&painter, &format!("-{:.1} s", f64::from(h.0) / 1000.0), &f)).fold(0.0, f32::max);
    let who_w = names.iter().zip(&hits).map(|(n, h)| jtext::width(&painter, n, &f) + if h.2 != 0 { 28.0 } else { 0.0 }).fold(0.0, f32::max);
    for (k, h) in hits.iter().enumerate() {
        let last = k == hits.len() - 1;
        let rh = fh.max(24.0) + 2.0;
        let cy = ty + rh / 2.0;
        jtext::draw(&painter, pos2(r.left(), cy), Align2::LEFT_CENTER, &format!("-{:.1} s", f64::from(h.0) / 1000.0), &f, fixed::MUTED);
        let mut x = r.left() + when_w + 12.0;
        if h.2 > 0 {
            if let Some(t) = icons.object(ui.ctx(), data, h.2, 24) {
                painter.image(t.id(), Rect::from_min_size(pos2(x, cy - 12.0), vec2(24.0, 24.0)), uv(), Color32::WHITE);
            }
            x += 28.0;
        } else if h.2 < 0 {
            x += 28.0;
        }
        let dmg = format!(
            "{}{}",
            num(i64::from(h.1)),
            if v.max_hp > 0 { format!("  ({:.0}%)", 100.0 * f64::from(h.1) / f64::from(v.max_hp)) } else { String::new() }
        );
        let dx = r.left() + when_w + 12.0 + who_w + 12.0;
        let draw = if last { jtext::draw_bold } else { jtext::draw };
        draw(&painter, pos2(x, cy), Align2::LEFT_CENTER, &names[k], &f, p.ink);
        draw(&painter, pos2(dx, cy), Align2::LEFT_CENTER, &dmg, &f, p.ink);
        ty += rh;
    }
    ty - r.top()
}

/// ui-shot `mock:grave`: a dungeon tile with everything it can show and each popup's place (outlined, numbered, its
/// text listed), then a death on it.
pub fn grave_mock(ui: &mut Ui, p: &Palette, icons: &mut crate::icons::Icons, app: &lg_app::App) {
    let painter = ui.painter().clone();
    let full = ui.max_rect();
    painter.rect_filled(full, 0.0, p.paper);
    let h = tile_height(&painter);
    let w = 420.0;
    // a visit with a boss fought (for its rank), dressed up with all a tile can carry
    let base = app
        .dungeon_visits
        .visits
        .iter()
        .find(|v| {
            dungeon_visits::run_of(v, &app.dps_history).is_some_and(|r| r.main_boss().is_some_and(|b| b.players.iter().any(|x| x.me)))
        })
        .cloned()
        .unwrap_or_else(|| Visit::new("Lost Halls", app.world.now()));
    let mut v = base.clone();
    v.late = true;
    let ex = |stat: i32, before: i32, after: i32| Exalt { class_type: 784, stat, before, after };
    v.exalts = vec![ex(0, 10, 11), ex(3, 5, 6), ex(5, 2, 3), ex(7, 1, 4), ex(4, 3, 5)];
    v.amulet_saves = vec![60_000];
    v.died_at = -1;
    v.killed_by = Some("Marble Colossus".into());
    let head = |at: egui::Pos2, t: &str| jtext::draw(&painter, at, Align2::LEFT_TOP, t, &crate::theme::head(18.0), p.gold);
    // 1: the tile as it is, its popups outlined
    head(pos2(full.left() + 20.0, full.top() + 16.0), "A DUNGEON TILE TODAY: EVERY POPUP");
    let r = Rect::from_min_size(pos2(full.left() + 20.0, full.top() + 48.0), vec2(w, h));
    widgets::record_tips(true);
    tile(ui, p, icons, app, &v, false, false, r);
    let tips = widgets::record_tips(false);
    // the guildmates' faces (only with a server): where they go
    let mates = Rect::from_min_size(pos2(r.right() - 72.0, r.top() + 8.0), vec2(62.0, 62.0));
    let mut zones: Vec<(Rect, String)> = tips;
    zones.push((mates, "With you: the guildmates who fought along (up to four faces, top right; only with a server)".into()));
    let palette = [
        Color32::from_rgb(0x3F, 0xC4, 0xD6),
        Color32::from_rgb(0xE0, 0x67, 0x9C),
        Color32::from_rgb(0x7F, 0xD0, 0x5A),
        Color32::from_rgb(0xF0, 0x8A, 0x3A),
        Color32::from_rgb(0x9A, 0x8A, 0xF0),
        Color32::from_rgb(0xE8, 0xD8, 0x4A),
        Color32::from_rgb(0xE5, 0x4B, 0x4B),
    ];
    let lx = r.right() + 40.0;
    let mut ly = r.top();
    for (i, (z, t)) in zones.iter().enumerate() {
        let c = palette[i % palette.len()];
        painter.add(egui::Shape::dashed_line(
            &[z.left_top(), z.right_top(), z.right_bottom(), z.left_bottom(), z.left_top()],
            Stroke::new(1.5, c),
            4.0,
            3.0,
        ));
        let n = (i + 1).to_string();
        let badge = Rect::from_center_size(z.left_top(), vec2(16.0, 16.0));
        painter.circle_filled(badge.center(), 8.0, c);
        jtext::draw_bold(&painter, badge.center(), Align2::CENTER_CENTER, &n, &text(12.0), Color32::BLACK);
        painter.circle_filled(pos2(lx + 8.0, ly + 9.0), 8.0, c);
        jtext::draw_bold(&painter, pos2(lx + 8.0, ly + 9.0), Align2::CENTER_CENTER, &n, &text(12.0), Color32::BLACK);
        let line = t.replace('\n', "  ·  ");
        jtext::draw(&painter, pos2(lx + 24.0, ly), Align2::LEFT_TOP, &line, &text(15.0), p.ink);
        ly += 24.0;
    }
    jtext::draw(
        &painter,
        pos2(lx, ly + 8.0),
        Align2::LEFT_TOP,
        "Also: the gold dot top left (the sniffer started inside: what came before is missing) has no popup.",
        &text(14.0),
        fixed::MUTED,
    );
    // 2: a death on it
    let top = r.bottom().max(ly + 30.0) + 40.0;
    head(pos2(full.left() + 20.0, top), "A DEATH ON IT (HOVER: \"DIED HERE AFTER 3:12, KILLED BY ...\")");
    let rr = Rect::from_min_size(pos2(full.left() + 20.0, top + 34.0), vec2(w, h));
    let mut died = v.clone();
    died.died_at = 192_000;
    tile(ui, p, icons, app, &died, false, false, rr);
}
