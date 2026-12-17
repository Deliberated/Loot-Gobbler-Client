//! The Battles tab's DPS page (Java `DpsPanel`): the run shown (live, held after it ended, or picked) with your DPS
//! and rank on top, its bosses' damage tables (the latest boss on top), and the run history on the right.

use crate::battles::duration;
use crate::jtext;
use crate::profile::{Ctx, num};
use crate::theme::{Palette, fixed, mix};
use crate::widgets::tag_colour;
use crate::widgets::{self, small, text};
use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use lg_app::dps_history::{Boss, PlayerRow, Run};
use std::collections::HashSet;

const DUNGEON_ICON: f32 = 34.0;
const WEAPON_RACK: i32 = 480;
const ROW_H: f32 = 26.0;
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// The class colours of the damage tables.
fn class_color(name: &str) -> Color32 {
    let c = match name {
        "Rogue" => 0x6E7B8B,
        "Archer" => 0x5FA343,
        "Wizard" => 0xB36BE0,
        "Priest" => 0xE0C36B,
        "Warrior" => 0xC0503C,
        "Knight" => 0xE88A3A,
        "Paladin" => 0xF2C230,
        "Assassin" => 0x49A07A,
        "Necromancer" => 0x8C5AD6,
        "Huntress" => 0xE0679C,
        "Mystic" => 0x3FC4D6,
        "Trickster" => 0xE85AB4,
        "Sorcerer" => 0x4C8FE0,
        "Ninja" => 0x7A8899,
        "Samurai" => 0xD64545,
        "Bard" => 0xD9B44A,
        "Summoner" => 0x57B894,
        "Kensei" => 0xB5543A,
        "Druid" => 0x6B6B48,
        _ => return fixed::STONE,
    };
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

pub struct DpsView {
    /// The run picked in the history (its start); None: live.
    pub selected: Option<i64>,
    /// LIVE on: between runs the last one stays in view until the next run's first damage.
    pub hold: bool,
    /// Toggled boss blocks: logged runs' opened ones, the live run's collapsed ones.
    pub expanded: HashSet<String>,
    held_opened: i64,
    /// "Show cheaters", three stops: off (0); the runs with any cheater tagged (1: potential ones too), or only those
    /// with a cheater by the records or reported (2), the others greyed out.
    pub show_cheaters: u8,
    /// Where the run history scrolls to next (from the "more above / below" marks).
    scroll_to: Option<f32>,
}

impl Default for DpsView {
    fn default() -> Self {
        DpsView { selected: None, hold: true, expanded: HashSet::new(), held_opened: 0, show_cheaters: 0, scroll_to: None }
    }
}

fn dps(b: &Boss, p: &PlayerRow) -> f64 {
    f64::from(p.damage) / (b.fight_ms as f64 / 1000.0).max(1.0)
}

pub(crate) fn share(b: &Boss, p: &PlayerRow) -> f64 {
    let t: i64 = b.players.iter().map(|x| i64::from(x.damage)).sum();
    if t == 0 { 0.0 } else { 100.0 * f64::from(p.damage) / t as f64 }
}

fn loadout_rank(run: &Run, block: &Boss) -> usize {
    let Some(me) = block.players.iter().find(|x| x.me) else { return 0 };
    let d = dps(block, me);
    1 + run.bosses.iter().filter(|b| b.players.iter().find(|x| x.me).is_some_and(|m| dps(b, m) > d)).count()
}

fn boss_key(run: &Run, live: bool, b: &Boss, index: usize) -> String {
    if live {
        format!("live/{}/{}", b.id, b.object_type)
    } else {
        format!("{}/{}", run.start, if b.id != 0 { b.id as usize } else { index })
    }
}

/// "14 Nov, 13:01".
fn when(zone: &lg_app::localtime::Zone, t: i64) -> String {
    let s = zone.local_date_time(t);
    format!("{} {}, {}", s[8..10].trim_start_matches('0'), MONTHS[s[5..7].parse::<usize>().unwrap_or(1) - 1], &s[11..16])
}

impl DpsView {
    /// The last run, kept in view while LIVE is on and the next run has dealt no damage yet.
    fn held<'a>(&self, hist: &'a lg_app::dps_history::DpsHistory) -> Option<&'a Run> {
        let live = hist.live.as_ref();
        (self.selected.is_none() && self.hold && live.is_none_or(|l| l.bosses.is_empty()))
            .then(|| hist.runs.iter().find(|r| !r.hidden))
            .flatten()
    }

    /// LIVE, its right edge at `right_top` (in the row of the page buttons).
    pub fn live_button(&mut self, ui: &Ui, p: &Palette, hist: &lg_app::dps_history::DpsHistory, right_top: egui::Pos2) {
        let painter = ui.painter();
        let live_on = self.selected.is_none() && self.hold;
        let lw = jtext::width(painter, "LIVE", &small()) + 32.0;
        let lr = Rect::from_min_size(pos2(right_top.x - lw, right_top.y), vec2(lw, 36.0));
        painter.rect(lr, 0.0, if live_on { p.gold } else { p.header }, Stroke::new(1.5, Color32::BLACK), StrokeKind::Inside);
        jtext::draw(painter, lr.center(), Align2::CENTER_CENTER, "LIVE", &small(), if live_on { p.on_accent } else { p.ink });
        let live_resp = ui.interact(lr, ui.scope_id().with("dps-live"), Sense::click());
        widgets::tip(
            ui,
            lr,
            "live-tip",
            "On: follow the dungeon you are in, and keep the last run open until the next one deals damage.
Off: show only what you click.",
        );
        if live_resp.clicked() {
            let on = self.selected.is_some() || !self.hold;
            if !on && let Some(h) = self.held(hist) {
                self.selected = Some(h.start);
            } else if on {
                self.selected = None;
            }
            self.hold = on;
        }
    }

    pub fn show(&mut self, ui: &mut Ui, c: &mut Ctx, body: Rect) {
        let p = *c.p;
        let app = c.app;
        let hist = &app.dps_history;
        let runs: Vec<&Run> = hist.runs.iter().filter(|r| !r.hidden).collect();
        if self.selected.is_some_and(|s| !runs.iter().any(|r| r.start == s)) {
            self.selected = None;
        }
        let live = hist.live.as_ref();
        let held =
            (self.selected.is_none() && self.hold && live.is_none_or(|l| l.bosses.is_empty())).then(|| runs.first().copied()).flatten();
        if let Some(h) = held
            && self.held_opened != h.start
        {
            self.held_opened = h.start;
            self.open_latest(h);
        }
        let picked = self.selected.and_then(|s| runs.iter().copied().find(|r| r.start == s));
        let shown = picked.or(held).or(live);
        let shown_live = picked.is_none() && held.is_none();
        // the bar on top: the switches (for now: Show cheaters)
        const SHOWN: [&str; 3] = ["Show cheaters: off", "Show: potential cheaters + cheaters", "Show: cheaters"];
        let (flipped, below) = crate::battles::stops_strip(
            ui,
            &p,
            body,
            SHOWN[usize::from(self.show_cheaters.min(2))],
            3,
            usize::from(self.show_cheaters.min(2)),
            "dps-show-cheaters",
            "Potential cheaters + cheaters: the runs with either in their boss fights tagged, the others greyed out. Cheaters: only those with a cheater by their records or reported. Click for the next",
        );
        if flipped {
            self.show_cheaters = (self.show_cheaters + 1) % 3;
        }
        // the boss damage and the run history beside it
        let (main, _) = widgets::side_split(ui, c.p, c.props, "dps", below, 400.0, 220.0, 200.0, None);
        let side = Rect::from_min_max(pos2(main.right() + 10.0, below.top()), pos2(below.right() - 8.0, below.bottom()));
        crate::guide::mark(ui, "dps.history", side);
        crate::guide::mark(ui, "dps.damage", main);
        let icons = &mut *c.icons;
        let data = app.world.data();
        let mut toggle: Option<String> = None;
        let suspects = crate::suspects::cheaters(ui.ctx(), app);
        let pending = std::cell::RefCell::new(Vec::new());
        let c_now = c.now;
        let zone = &app.zone;
        let props: &lg_app::properties::Properties = c.props;
        widgets::section(
            ui,
            &p,
            main,
            "Boss Damage",
            fixed::GOLD,
            |ui, head| {
                let bw = jtext::width(ui.painter(), "COPY ALL", &small()) + 32.0;
                if crate::inventory::button(
                    ui,
                    &p,
                    Rect::from_min_size(pos2(head.right() - bw, head.top()), vec2(bw, head.height())),
                    "Copy all",
                    false,
                    "dps-copy-all",
                ) && let Some(run) = shown
                {
                    let text: String = run.bosses.iter().map(|b| boss_text(data, zone, run, b) + "\n").collect();
                    ui.ctx().copy_text(text);
                }
            },
            |ui, _| {
                egui::ScrollArea::vertical().id_salt("boss-damage").show(ui, |ui| {
                    let top = ui.cursor().min;
                    let painter = ui.painter().clone();
                    let w = ui.available_width() - 16.0 - 1.0;
                    let x = top.x + 8.0;
                    let mut y = top.y + 8.0;
                    match shown.filter(|r| !r.bosses.is_empty()) {
                        None => {
                            jtext::draw(
                                &painter,
                                pos2(x + 14.0, y + 14.0),
                                Align2::LEFT_TOP,
                                "No bosses fought yet.",
                                &text(18.0),
                                fixed::MUTED,
                            );
                            y += 14.0 + jtext::height(&painter, &text(18.0)) + 14.0;
                        }
                        Some(run) => {
                            let is_live = shown_live && live.is_some_and(|l| std::ptr::eq(l, run));
                            let visit = if run.guild_hall { None } else { visit_of(app, run, is_live) };
                            // the guildmates' own numbers in place of what was observed of them, once the visit is
                            // over (asked from the server like the dungeon views do)
                            let shared = visit
                                .filter(|_| !is_live && app.server.user.is_some() && app.server.state == lg_app::server::State::Online)
                                .and_then(|v| {
                                    let key = format!("{}/{}", v.dungeon, v.start);
                                    match app.server.mates.looks.get(&key) {
                                        None => {
                                            pending.borrow_mut().push(crate::window::Ask::Server(crate::window::ServerAsk::RunLooks(
                                                v.dungeon.clone(),
                                                v.start,
                                                v.duration_ms,
                                            )));
                                            None
                                        }
                                        Some(lg_app::guild::Looks::Got(l)) => Some(lg_app::guild::with_shared(run, l, v.start)),
                                        Some(_) => None,
                                    }
                                });
                            // bosses of the same name as one (The Third Dimension's cube blocks)
                            let run = &shared.as_ref().unwrap_or(run).merged();
                            // Moonlight Village: the three dancers' subtotal above them (under Umi)
                            let mut interim = visit.filter(|v| v.mv_phases.iter().any(|ph| DANCERS.contains(&ph.boss)));
                            for i in (0..run.bosses.len()).rev() {
                                let b = &run.bosses[i];
                                if let Some(v) = interim
                                    && DANCERS.contains(&b.object_type)
                                {
                                    y += dancers_bar(ui, &p, v, c_now, pos2(x, y), w) + 6.0;
                                    interim = None;
                                }
                                let key = boss_key(run, is_live, b, i);
                                let open = is_live != self.expanded.contains(&key);
                                let who = Who {
                                    mates: &app.server.mates.names,
                                    friends: &app.friends,
                                    suspects: &suspects,
                                    server: &app.server,
                                    pending: &pending,
                                    dungeon: &run.dungeon,
                                    zone,
                                    app,
                                    props,
                                };
                                let (h, clicked) =
                                    boss_block(ui, &p, icons, data, run, b, open, pos2(x, y), w, &key, zone, visit, c_now, who);
                                if clicked {
                                    toggle = Some(key);
                                }
                                y += h + 6.0;
                            }
                        }
                    }
                    ui.allocate_exact_size(vec2(w + 16.0, y + 2.0 - top.y), Sense::hover());
                });
            },
        );
        if let Some(k) = toggle
            && !self.expanded.remove(&k)
        {
            self.expanded.insert(k);
        }
        let mut pick: Option<Option<i64>> = None;
        let show_cheaters = self.show_cheaters;
        let focus_mate = crate::focus::focused_mate(c.props).map(|m| m.to_lowercase());
        let scroll_to = self.scroll_to.take();
        let new_scroll = std::cell::Cell::new(None);
        widgets::section(
            ui,
            &p,
            side,
            "Run History",
            fixed::BLUE,
            |ui, head| {
                let bw = jtext::width(ui.painter(), "CLEAR ALL", &small()) + 32.0;
                if crate::inventory::button(
                    ui,
                    &p,
                    Rect::from_min_size(pos2(head.right() - bw, head.top()), vec2(bw, head.height())),
                    "Clear all",
                    true,
                    "dps-clear-all",
                ) {
                    pending.borrow_mut().push(crate::window::Ask::Confirm {
                        title: "Clear all".into(),
                        text: "Are you sure you want to delete all past dungeons?\nThis cannot be undone.".into(),
                        yes: "Yes".into(),
                        no: "No".into(),
                        then: Box::new(crate::window::Ask::ClearRuns),
                    });
                }
            },
            |ui, _| {
                // with "Show cheaters" on: each run's worst suspect (the others' rows greyed out), and where they lie
                let flag = |r: &Run| -> Option<(String, Color32)> {
                    // a player in focus: the runs with them (tagged where the god mode rule held for them), the
                    // others greyed out
                    if let Some(key) = &focus_mate {
                        return match crate::suspects::in_run(r, key) {
                            (false, _) => None,
                            (true, true) => Some(crate::suspects::tag_of(lg_app::suspects::Level::Potential, "CHEATER")),
                            (true, false) => Some((String::new(), Color32::TRANSPARENT)),
                        };
                    }
                    if show_cheaters == 0 {
                        return None;
                    }
                    let others = || r.bosses.iter().flat_map(|b| b.players.iter().map(move |x| (b, x))).filter(|(_, x)| !x.me);
                    let sure =
                        |x: &PlayerRow| suspects.get(&x.name.to_lowercase()).is_some_and(|s| s.level == lg_app::suspects::Level::Sure);
                    // a potential cheater in one of this run's fights (not one already a cheater)
                    // (or one other members' Gobblers flagged so)
                    let potential = || {
                        others().any(|(b, x)| {
                            !sure(x)
                                && app.server.reported(&x.name).is_none()
                                && (lg_app::suspects::god_mode(b, x) || app.server.flagged(&x.name).is_some_and(|f| f.others() > 0))
                        })
                    };
                    let potential_tag = || crate::suspects::tag_of(lg_app::suspects::Level::Potential, "CHEATER");
                    // a cheater by their record, else one reported by the server's members, else (potential ones too)
                    // a potential one
                    if others().any(|(_, x)| sure(x)) {
                        return Some(crate::suspects::tag_of(lg_app::suspects::Level::Sure, "CHEATER"));
                    }
                    if others().any(|(_, x)| app.server.reported(&x.name).is_some()) {
                        return Some(("REPORTED".into(), crate::suspects::colours("CHEATER").1));
                    }
                    (show_cheaters == 1 && potential()).then(potential_tag)
                };
                let mut marks: Vec<(f32, Color32)> = Vec::new();
                let mut area = egui::ScrollArea::vertical().id_salt("run-history");
                if let Some(to) = scroll_to {
                    area = area.vertical_scroll_offset(to);
                }
                let out = area.show(ui, |ui| {
                    let top = ui.cursor().min;
                    let painter = ui.painter().clone();
                    let w = ui.available_width() - 16.0 - 1.0;
                    let x = top.x + 8.0;
                    let mut y = top.y + 8.0;
                    if let Some(l) = live {
                        let sel = self.selected.is_none() && held.is_none();
                        let f = flag(l);
                        let dim = (show_cheaters > 0 || focus_mate.is_some()) && f.is_none();
                        let f = f.filter(|(t, _)| !t.is_empty());
                        if let Some((_, c)) = &f {
                            marks.push((y - top.y, *c));
                        }
                        if history_row(ui, &p, icons, app, l, true, sel, pos2(x, y), w, f, dim).0 {
                            pick = Some(None);
                        }
                        y += row_height(&painter);
                    }
                    if live.is_none() && runs.is_empty() {
                        jtext::draw(
                            &painter,
                            pos2(x + 10.0, y + 10.0),
                            Align2::LEFT_TOP,
                            "Your dungeon runs appear here.",
                            &text(18.0),
                            fixed::MUTED,
                        );
                        y += 20.0 + jtext::height(&painter, &text(18.0));
                    }
                    for run in &runs {
                        let sel = self.selected == Some(run.start) || held.is_some_and(|h| std::ptr::eq(h, *run));
                        let f = flag(run);
                        let dim = (show_cheaters > 0 || focus_mate.is_some()) && f.is_none();
                        let f = f.filter(|(t, _)| !t.is_empty());
                        if let Some((_, c)) = &f {
                            marks.push((y - top.y, *c));
                        }
                        let (clicked, removed) = history_row(ui, &p, icons, app, run, false, sel, pos2(x, y), w, f, dim);
                        if clicked {
                            pick = Some(Some(run.start));
                        }
                        if removed {
                            // only marked removed (Java `DpsHistory.remove`), no question asked
                            pending.borrow_mut().push(crate::window::Ask::HideRun(run.start));
                        }
                        y += row_height(&painter);
                    }
                    ui.allocate_exact_size(vec2(w + 16.0, y + 8.0 - top.y), Sense::hover());
                });
                // where the flagged runs lie: ticks along the scroll bar, and how many are above and below the view
                if !marks.is_empty() {
                    let view = out.inner_rect;
                    let content_h = out.content_size.y.max(1.0);
                    let off = out.state.clamped_offset().y;
                    let rh = row_height(ui.painter());
                    let painter = ui.painter().with_clip_rect(view.expand(2.0));
                    for (my, c) in &marks {
                        let ty = view.top() + view.height() * (my + rh / 2.0) / content_h;
                        painter.rect_filled(Rect::from_center_size(pos2(view.right() - 3.0, ty), vec2(6.0, 4.0)), 1.0, *c);
                    }
                    // per side: the potential cheaters' count at the edge, the cheaters' just inside it (each only with
                    // some there); a click scrolls to the nearest of its kind
                    let (orange, red) = crate::suspects::colours("CHEATER");
                    for up in [true, false] {
                        let out_of_view = |sure: bool| -> Vec<f32> {
                            marks
                                .iter()
                                .filter(|m| (m.1 == red) == sure)
                                .map(|m| m.0)
                                .filter(|my| if up { my + rh / 2.0 < off } else { my + rh / 2.0 > off + view.height() })
                                .collect()
                        };
                        // the labels of this side, the edge one first; drawn close together on one shadow
                        let mut labels: Vec<(String, Color32, f32, bool)> = Vec::new();
                        for sure in [false, true] {
                            let list = out_of_view(sure);
                            let Some(next) = (if up { list.last() } else { list.first() }).copied() else { continue };
                            let side = if up { "ABOVE" } else { "BELOW" };
                            let (t, colour) = if sure {
                                (format!("{} CHEATER{} {side}", list.len(), if list.len() == 1 { "" } else { "S" }), red)
                            } else {
                                (format!("{} MORE {side}", list.len()), orange)
                            };
                            labels.push((t, colour, next, sure));
                        }
                        if labels.is_empty() {
                            continue;
                        }
                        const STEP: f32 = 21.0;
                        let first = if up { view.top() + 16.0 } else { view.bottom() - 16.0 };
                        let ys: Vec<f32> = (0..labels.len()).map(|i| first + i as f32 * if up { STEP } else { -STEP }).collect();
                        // one shadow hugging each label: a band per label as wide as it, the bands meeting halfway
                        // between them; rounded where a band stands out past its neighbour
                        let pad = 4.0;
                        let half = (jtext::height(&painter, &text(16.0)) + 2.0) / 2.0 + pad;
                        let mut bands: Vec<(f32, f32)> =
                            labels.iter().zip(&ys).map(|(l, y)| (*y, crate::widgets::tag_width(&painter, &l.0) + 2.0 * pad)).collect();
                        bands.sort_by(|a, b| a.0.total_cmp(&b.0));
                        let shade = Color32::from_black_alpha(170);
                        for (i, (y, w)) in bands.iter().enumerate() {
                            let top = if i == 0 { y - half } else { (bands[i - 1].0 + y) / 2.0 };
                            let bottom = if i + 1 == bands.len() { y + half } else { (y + bands[i + 1].0) / 2.0 };
                            let wider_than = |j: Option<&(f32, f32)>| j.is_none_or(|o| *w > o.1 + 0.5);
                            let (up_r, down_r) = (
                                if wider_than(i.checked_sub(1).and_then(|j| bands.get(j))) { 6 } else { 0 },
                                if wider_than(bands.get(i + 1)) { 6 } else { 0 },
                            );
                            let corners = egui::CornerRadius { nw: up_r, ne: up_r, sw: down_r, se: down_r };
                            let r = Rect::from_min_max(pos2(view.center().x - w / 2.0, top), pos2(view.center().x + w / 2.0, bottom));
                            painter.rect_filled(r, corners, shade);
                        }
                        for ((t, colour, next, sure), cy) in labels.into_iter().zip(ys) {
                            let tw = crate::widgets::tag_width(&painter, &t);
                            let tr = crate::widgets::tag(&painter, pos2(view.center().x - tw / 2.0, cy), &t, colour);
                            let resp = ui
                                .interact(tr, ui.scope_id().with(("more-cheaters", up, sure)), Sense::click())
                                .on_hover_cursor(egui::CursorIcon::PointingHand);
                            let what = if sure { "cheater" } else { "potential cheater" };
                            widgets::tip(ui, tr, ("more-cheaters-tip", up, sure), &format!("Click: scroll to the next {what}"));
                            if resp.clicked() {
                                new_scroll.set(Some((next - view.height() / 2.0 + rh / 2.0).max(0.0)));
                            }
                        }
                    }
                }
            },
        );
        if let Some(to) = new_scroll.get() {
            self.scroll_to = Some(to);
            ui.ctx().request_repaint();
        }
        c.asks.extend(pending.take());
        if let Some(sel) = pick {
            self.selected = sel;
            if let Some(run) = sel.and_then(|s| runs.iter().find(|r| r.start == s)) {
                self.open_latest(run);
            }
        }
    }

    /// Java `showRun`: a saved run (None: the one in progress, followed live) with its latest boss opened.
    pub fn show_run(&mut self, history: &lg_app::dps_history::DpsHistory, start: Option<i64>) {
        self.selected = start;
        if let Some(run) = start.and_then(|s| history.runs.iter().find(|r| r.start == s)) {
            self.open_latest(run);
        }
    }

    /// A run (None: the one in progress) with one of its bosses (its place in the run) opened.
    pub fn show_boss(&mut self, history: &lg_app::dps_history::DpsHistory, start: Option<i64>, boss: usize) {
        self.selected = start;
        match start {
            Some(s) => {
                if let Some(run) = history.runs.iter().find(|r| r.start == s).map(Run::merged)
                    && let Some(b) = run.bosses.get(boss)
                {
                    self.expanded.insert(boss_key(&run, false, b, boss));
                }
            }
            // the live run's bosses are open unless collapsed
            None => {
                if let Some(run) = history.live.as_ref().map(Run::merged)
                    && let Some(b) = run.bosses.get(boss)
                {
                    self.expanded.remove(&boss_key(&run, true, b, boss));
                }
            }
        }
    }

    /// Opens a saved run's latest boss.
    fn open_latest(&mut self, run: &Run) {
        let run = &run.merged();
        if let Some(b) = run.bosses.last() {
            self.expanded.insert(boss_key(run, false, b, run.bosses.len() - 1));
        }
    }
}

fn row_height(painter: &egui::Painter) -> f32 {
    (2.0 * jtext::height(painter, &text(18.0))).max(DUNGEON_ICON) + 8.0 + 3.0
}

/// One run in the history (Java `historyRow`): portal, name and when, your rank, delete; true when clicked.
fn history_row(
    ui: &Ui,
    p: &Palette,
    icons: &mut crate::icons::Icons,
    app: &lg_app::App,
    r: &Run,
    current: bool,
    selected: bool,
    at: egui::Pos2,
    w: f32,
    flag: Option<(String, Color32)>,
    dim: bool,
) -> (bool, bool) {
    let painter = ui.painter();
    let data = app.world.data();
    let h = row_height(painter);
    let rr = Rect::from_min_size(at, vec2(w, h));
    // the row first: its delete button lies over it
    let row = ui.interact(rr, ui.scope_id().with(("run", r.start)), Sense::click());
    painter.rect(rr, 0.0, p.header, Stroke::new(1.0, p.line), StrokeKind::Inside);
    if selected {
        painter.rect_stroke(rr, 0.0, Stroke::new(2.0, p.gold), StrokeKind::Inside);
    }
    let left = rr.left() + if selected { 10.0 } else { 11.0 };
    let icon = if r.guild_hall {
        icons.object(ui.ctx(), data, WEAPON_RACK, DUNGEON_ICON as u32)
    } else {
        data.dungeons
            .portal_by_name
            .get(&r.dungeon)
            .and_then(|id| icons.fitted(ui.ctx(), data, *id, DUNGEON_ICON as u32, DUNGEON_ICON as u32))
    };
    if let Some(t) = icon {
        painter.image(
            t.id(),
            Rect::from_min_size(pos2(left, rr.center().y - DUNGEON_ICON / 2.0), vec2(DUNGEON_ICON, DUNGEON_ICON)),
            crate::detail::uv(),
            Color32::WHITE,
        );
    }
    let tx = left + DUNGEON_ICON + 10.0;
    let lh = jtext::height(painter, &text(18.0));
    let ty = rr.center().y - lh;
    let nr = jtext::draw(painter, pos2(tx, ty), Align2::LEFT_TOP, &r.dungeon, &text(18.0), if selected { p.gold } else { p.ink });
    let when_text = format!("{}  \u{00B7}  {}", when(&app.zone, r.start), duration(r.duration_ms));
    jtext::draw(painter, pos2(tx, ty + lh), Align2::LEFT_TOP, &when_text, &text(18.0), if selected { p.gold } else { fixed::MUTED });
    // at the right: delete, your rank before it
    let mut rx = rr.right() - 6.0;
    let mut removed = false;
    let mut rank_left = rx;
    if !current {
        let bw = 36.0;
        let br = Rect::from_min_size(pos2(rx - bw, rr.center().y - 18.0), vec2(bw, 36.0));
        removed = crate::inventory::button(ui, p, br, "x", true, &format!("run-x-{}", r.start));
        rx = br.left() - 8.0;
        rank_left = rx;
    }
    if !r.guild_hall {
        let (t, color) = match r.main_boss().and_then(|b| b.players.iter().position(|x| x.me).map(|i| (i + 1, b.players.len()))) {
            None => ("no boss fought".to_string(), fixed::MUTED),
            Some((place, of)) => (format!("#{place} of {of}"), if place == 1 { fixed::GOLD } else { p.ink_soft }),
        };
        let tr = jtext::draw(painter, pos2(rx, rr.center().y), Align2::RIGHT_CENTER, &t, &text(18.0), color);
        rank_left = tr.left();
        if let Some(b) = r.main_boss().filter(|b| b.players.iter().any(|x| x.me)) {
            widgets::tip(ui, tr, ("run-rank", r.start), &format!("Your place by damage on {}", b.name.as_deref().unwrap_or("null")));
        }
    }
    // the suspect's tag after the name, up to the rank (or the delete button): its initials when too long, else none
    if let Some((t, c)) = &flag {
        let end = rank_left - 8.0;
        let short: String = t.split(' ').filter_map(|w| w.chars().next()).collect();
        let x = nr.right() + 10.0;
        if let Some(t) = [t.clone(), short].into_iter().find(|t| x + crate::widgets::tag_width(painter, t) <= end) {
            crate::widgets::tag(painter, pos2(x, nr.center().y), &t, *c);
        }
    }
    // "Show cheaters" on and none in this run: greyed out
    if dim {
        painter.rect_filled(rr, 0.0, Color32::from_black_alpha(150));
    }
    (row.clicked() && !removed, removed)
}

/// One boss (Java `bossBlock`): its head (icon, name, fight length, players; your place, copy) and, when open, the
/// damage table. Gives its height and whether the head was clicked.
fn boss_block(
    ui: &Ui,
    p: &Palette,
    icons: &mut crate::icons::Icons,
    data: &lg_gamedata::GameData,
    run: &Run,
    b: &Boss,
    open: bool,
    at: egui::Pos2,
    w: f32,
    key: &str,
    zone: &lg_app::localtime::Zone,
    visit: Option<&lg_app::dungeon_visits::Visit>,
    now: i64,
    who: Who,
) -> (f32, bool) {
    let painter = ui.painter();
    let f = text(18.0);
    let head_h = 46.0;
    let hr = Rect::from_min_size(at, vec2(w, head_h));
    painter.rect(hr, 0.0, p.header, Stroke::new(1.0, p.line), StrokeKind::Inside);
    let mut x = hr.left() + 11.0;
    // an invisible boss part shows the boss itself
    let mut ty = b.object_type;
    if ty > 0
        && data.object(ty).is_none_or(|o| o.texture.is_empty() || o.texture.ends_with(",invisible"))
        && let Some(e) = data.enemy_sprites.candidates(ty, data.object_name(ty)).first()
    {
        ty = *e;
    }
    if ty > 0
        && let Some(t) = icons.object(ui.ctx(), data, ty, 20)
    {
        painter.image(t.id(), Rect::from_min_size(pos2(x, hr.center().y - 10.0), vec2(20.0, 20.0)), crate::detail::uv(), Color32::WHITE);
        x += 20.0 + 10.0;
    }
    let name = format!(
        "{}{}     {}{}",
        if open { "[-]  " } else { "[+]  " },
        b.name.as_deref().unwrap_or(""),
        duration(b.fight_ms),
        if run.guild_hall { String::new() } else { format!("  \u{00B7}  {} players", b.players.len()) }
    );
    let nr = jtext::draw(painter, pos2(x, hr.center().y), Align2::LEFT_CENTER, &name, &f, p.ink);
    if run.guild_hall {
        // the loadout of this block, then your damage with it
        let mut lx = nr.right() + 16.0;
        for i in 0..4 {
            if let Some(id) = b.loadout.map(|l| l[i]).filter(|id| *id > 0)
                && let Some(t) = icons.object(ui.ctx(), data, id, 22)
            {
                painter.image(
                    t.id(),
                    Rect::from_min_size(pos2(lx + i as f32 * 26.0, hr.center().y - 11.0), vec2(22.0, 22.0)),
                    crate::detail::uv(),
                    Color32::WHITE,
                );
            }
        }
        // Java `loadoutText`: "Weapon: name" per slot
        let text = match b.loadout {
            None => "unknown".to_string(),
            Some(l) => (0..4)
                .map(|i| {
                    let name = if l[i] > 0 {
                        data.items.item(l[i]).map_or(format!("Item {}", l[i]), |it| it.name.clone())
                    } else {
                        "empty".into()
                    };
                    format!("{}: {name}", crate::detail::SLOT_NAMES[i])
                })
                .collect::<Vec<_>>()
                .join("\n"),
        };
        widgets::tip(ui, Rect::from_min_size(pos2(lx, hr.top()), vec2(4.0 * 26.0, hr.height())), ("gh-loadout", key), &text);
        lx += 4.0 * 22.0 + 12.0 + 16.0;
        let total: i64 = b.players.iter().map(|x| i64::from(x.damage)).sum();
        let tr =
            jtext::draw(painter, pos2(lx, hr.center().y), Align2::LEFT_CENTER, &format!("{} total damage", num(total)), &f, fixed::GOLD);
        widgets::tip(ui, tr, ("gh-total", key), "Your damage with this loadout");
    }
    let bw = jtext::width(painter, "COPY LOG", &small()) + 32.0;
    let br = Rect::from_min_size(pos2(hr.right() - 7.0 - bw, hr.center().y - 18.0), vec2(bw, 36.0));
    if crate::inventory::button(ui, p, br, "Copy log", false, &format!("copy-{key}")) {
        ui.ctx().copy_text(boss_text(data, zone, run, b));
    }
    if let Some(i) = b.players.iter().position(|x| x.me) {
        let place = if run.guild_hall { loadout_rank(run, b) } else { i + 1 };
        let of = if run.guild_hall { run.bosses.iter().filter(|b| b.players.iter().any(|x| x.me)).count() } else { b.players.len() };
        let pr = jtext::draw(
            painter,
            pos2(br.left() - 16.0, hr.center().y),
            Align2::RIGHT_CENTER,
            &format!("#{place} of {of}"),
            &f,
            if place == 1 { fixed::GOLD } else { p.ink_soft },
        );
        let tip = if run.guild_hall { "This loadout's place among your loadouts, by DPS" } else { "Your place by damage on this boss" };
        widgets::tip(ui, pr, ("place", key), tip);
    }
    let clicked = ui.interact(nr, ui.scope_id().with(("boss", key)), Sense::click()).clicked();
    if !open {
        return (head_h, clicked);
    }
    let mut h = table(ui, p, data, b, run.guild_hall, pos2(at.x, hr.bottom()), w, who);
    // Moonlight Village: the boss's phases below its damage table
    if let Some(v) = visit {
        let phases: Vec<&lg_app::dungeon_visits::MvPhase> = v.mv_phases.iter().filter(|ph| ph.boss == b.object_type).collect();
        if !phases.is_empty() {
            h += 6.0 + phase_table(ui, painter, p, v, &phases, now, pos2(at.x, hr.bottom() + h + 6.0), w);
        }
    }
    (head_h + h, clicked)
}

/// The damage table (Java `bossTable` / `rangeTable`): #, player with a share bar, class, DPS, damage, taken, %.
/// Your guildmates' names (lower case) and your friends, for the marks after a player's name.
/// And the players the god mode rule makes suspects of.
/// And the server: the players its members reported as cheaters, where a report from the table goes (with the run's
/// dungeon).
#[derive(Clone, Copy)]
struct Who<'a> {
    mates: &'a std::collections::HashSet<String>,
    friends: &'a lg_app::friends::Friends,
    suspects: &'a std::collections::HashMap<String, lg_app::suspects::Suspect>,
    server: &'a lg_app::server::Connection,
    pending: &'a std::cell::RefCell<Vec<crate::window::Ask>>,
    dungeon: &'a str,
    zone: &'a lg_app::localtime::Zone,
    app: &'a lg_app::App,
    props: &'a lg_app::properties::Properties,
}

#[allow(clippy::too_many_arguments)]
fn table(ui: &Ui, p: &Palette, data: &lg_gamedata::GameData, b: &Boss, range: bool, at: egui::Pos2, w: f32, who: Who) -> f32 {
    let painter = &ui.painter().clone();
    let cols: &[&str] =
        if range { &["#", "Name", "Class", "DPS", "DMG", "%"] } else { &["#", "Player", "Class", "DPS", "DMG", "DMG Taken", "%"] };
    let n = cols.len();
    let rest = ((w - 40.0 - 70.0) / (n as f32 - 2.0)).floor();
    let mut widths = vec![40.0f32];
    widths.extend(std::iter::repeat_n(rest, n - 2));
    widths.push(w - 40.0 - rest * (n as f32 - 2.0));
    let hf = small();
    let head_h = 36.0;
    let hr = Rect::from_min_size(at, vec2(w, head_h));
    painter.rect_filled(hr, 0.0, p.header);
    let mut x = at.x;
    for (i, c) in cols.iter().enumerate() {
        jtext::draw(painter, pos2(x + widths[i] / 2.0, hr.center().y), Align2::CENTER_CENTER, c, &hf, p.ink_soft);
        x += widths[i];
        if i < n - 1 {
            painter.rect_filled(Rect::from_min_size(pos2(x - 1.0, hr.top() + 4.0), vec2(1.0, head_h - 8.0)), 0.0, p.line);
        }
    }
    painter.rect_filled(Rect::from_min_size(pos2(at.x, hr.bottom() - 1.0), vec2(w, 1.0)), 0.0, p.line);
    let f = text(18.0);
    let max_share =
        if range { b.players.iter().map(|x| share(b, x)).fold(0.0, f64::max) } else { b.players.first().map_or(1.0, |x| share(b, x)) };
    let max_share = if max_share <= 0.0 { 1.0 } else { max_share };
    let focus = crate::focus::focused_mate(who.props).map(|m| m.to_lowercase());
    let mut y = hr.bottom();
    for (row, pl) in b.players.iter().enumerate() {
        let mut bg = if row % 2 == 1 { p.header } else { p.paper };
        if pl.me {
            bg = mix(Color32::from_rgb(0xE8, 0xC5, 0x52), bg, 0.22);
        }
        let rr = Rect::from_min_size(pos2(at.x, y), vec2(w, ROW_H));
        // the player in focus (a cheater looked into): their row tinted and framed in gold, scrolled to once
        let focused = !pl.me && focus.as_deref() == Some(pl.name.to_lowercase().as_str());
        if focused {
            bg = mix(fixed::GOLD, bg, 0.28);
        }
        painter.rect_filled(rr, 0.0, bg);
        if focused {
            painter.rect_stroke(rr, 0.0, Stroke::new(2.0, fixed::GOLD), StrokeKind::Inside);
            let seen = egui::Id::unique(("focus-row-seen", b.object_type, b.fight_ms, &pl.name));
            if !ui.data(|d| d.get_temp::<bool>(seen).unwrap_or(false)) {
                ui.data_mut(|d| d.insert_temp(seen, true));
                ui.scroll_to_rect(rr, Some(egui::Align::Center));
            }
        }
        let class = data.classes.iter().find(|k| k.id == pl.class_type).map_or("?", |k| k.name.as_str());
        let mut cells: Vec<String> =
            vec![(row + 1).to_string(), pl.name.clone(), class.to_string(), num(dps(b, pl).round() as i64), num(i64::from(pl.damage))];
        if !range {
            cells.push(num(i64::from(pl.taken)));
        }
        cells.push(format!("{:.1}%", share(b, pl)));
        let mut x = at.x;
        for (i, t) in cells.iter().enumerate() {
            let cx = x + 8.0;
            let cy = rr.center().y;
            match i {
                1 => {
                    let bar = share(b, pl) / max_share;
                    if bar > 0.0 {
                        let g = fixed::GOLD;
                        painter.rect_filled(
                            Rect::from_min_size(pos2(x, rr.top() + 2.0), vec2((widths[i] as f64 * bar) as i32 as f32, ROW_H - 4.0)),
                            0.0,
                            Color32::from_rgba_unmultiplied(g.r(), g.g(), g.b(), 48),
                        );
                    }
                    let nr = jtext::draw(painter, pos2(cx, cy), Align2::LEFT_CENTER, t, &f, if pl.me { fixed::GOLD } else { p.ink });
                    // the tags: GUILD, FRIEND, DIED, and a suspect by the god mode rule over the dungeons they were in
                    let mine = b.players.iter().find(|x| x.me).and_then(|m| m.guild.as_deref()).filter(|g| !g.is_empty());
                    let guildmate = mine.is_some_and(|g| pl.guild.as_deref() == Some(g)) || who.mates.contains(&pl.name.to_lowercase());
                    let mut marks: Vec<(String, Color32)> = Vec::new();
                    // a suspect first: the tag least to be left out. A cheater by their record; else a potential one
                    // when the god mode rule holds in this very fight
                    let sure = who.suspects.get(&pl.name.to_lowercase()).is_some_and(|s| s.level == lg_app::suspects::Level::Sure);
                    // or other members' Gobblers saw them as a potential cheater (in their own fights)
                    let flagged = who.server.flagged(&pl.name).filter(|f| !pl.me && f.others() > 0);
                    if !pl.me && sure {
                        marks.push(crate::suspects::tag_of(lg_app::suspects::Level::Sure, "CHEATER"));
                    } else if lg_app::suspects::god_mode(b, pl) || flagged.is_some() {
                        marks.push(crate::suspects::tag_of(lg_app::suspects::Level::Potential, "CHEATER"));
                    }
                    // reported by the server's members: how many
                    let reported = if pl.me { None } else { who.server.reported(&pl.name) };
                    if let Some(r) = reported {
                        marks.push((format!("REPORTED {}", r.count), crate::suspects::colours("CHEATER").1));
                    }
                    if !pl.me && guildmate {
                        marks.push(("GUILD".into(), tag_colour::GUILD));
                    }
                    if !pl.me && who.friends.is_friend(&pl.name) {
                        marks.push(("FRIEND".into(), tag_colour::FRIEND));
                    }
                    if pl.died {
                        marks.push(("DIED".into(), tag_colour::DIED));
                    }
                    // too long for the cell: each by its initials (G, F, D, PC, C); what still doesn't fit is left out
                    let mut mx = nr.right() + 8.0;
                    let end = x + widths[i] - 4.0;
                    let fits = |m: &[(String, Color32)]| {
                        mx + m.iter().map(|(t, _)| crate::widgets::tag_width(painter, t) + 6.0).sum::<f32>() - 6.0 <= end
                    };
                    if !fits(&marks) {
                        for (t, _) in &mut marks {
                            *t = t.split(' ').filter_map(|w| w.chars().next()).collect();
                        }
                    }
                    for (t, c) in marks {
                        if mx + crate::widgets::tag_width(painter, &t) > end {
                            break;
                        }
                        let tr = crate::widgets::tag(painter, pos2(mx, cy), &t, c);
                        // the only tag starting so (whole, or by its initials)
                        if let Some(r) = reported.filter(|_| t.starts_with('R')) {
                            crate::widgets::tip(ui, tr, ("reported", b.object_type, row), &report_tip(r, who.zone));
                        }
                        mx = tr.right() + 6.0;
                    }
                    if !pl.me {
                        let potential =
                            !(who.suspects.get(&pl.name.to_lowercase()).is_some_and(|s| s.level == lg_app::suspects::Level::Sure))
                                && (lg_app::suspects::god_mode(b, pl) || flagged.is_some());
                        report_menu(ui, rr, (b.object_type, row), &pl.name, reported, potential, who);
                    }
                }
                2 => {
                    let c = class_color(t);
                    painter.rect_filled(Rect::from_min_size(pos2(cx, cy - 4.0), vec2(8.0, 8.0)), 0.0, c);
                    jtext::draw(painter, pos2(cx + 16.0, cy), Align2::LEFT_CENTER, t, &f, c);
                }
                _ => {
                    let gold = i == n - 1;
                    let tr = jtext::draw(painter, pos2(cx, cy), Align2::LEFT_CENTER, t, &f, if gold { fixed::GOLD } else { p.ink });
                    // the damage: how it was come by, yours sniffed (your own packets), the others' observed
                    if i == 4 {
                        // a guildmate's own sniffed numbers, through the server
                        let (label, c) =
                            if pl.me || pl.shared { ("SNIFFED", tag_colour::SNIFFED) } else { ("OBSERVED", tag_colour::OBSERVED) };
                        let r = crate::widgets::tag(painter, pos2(tr.right() + 8.0, cy), label, c);
                        if pl.shared {
                            crate::widgets::tip(
                                ui,
                                r,
                                ("shared", b.object_type, row),
                                &format!("{}'s own numbers: sniffed by their Gobbler, shared through the server", pl.name),
                            );
                        }
                    }
                }
            }
            x += widths[i];
        }
        y += ROW_H;
    }
    y - at.y
}

/// The REPORTED tag's tip: how many reported the player, and each report (who, for moderators).
fn report_tip(r: &lg_app::reports::Reported, zone: &lg_app::localtime::Zone) -> String {
    let mut t = format!(
        "Reported as a cheater by {} Gobbler user{}{}",
        r.count,
        if r.count == 1 { "" } else { "s" },
        if r.mine { ", you among them" } else { "" }
    );
    for n in r.notes.iter().take(8) {
        let (y, m, d, ..) = zone.fields(n.at);
        let date = format!("{y:04}-{m:02}-{d:02}");
        let place = if n.dungeon.is_empty() { String::new() } else { format!(" in {}", n.dungeon) };
        let by = if n.by.is_empty() { String::new() } else { format!(" by {}", n.by) };
        let why = if n.reason.is_empty() { String::new() } else { format!(": {}", n.reason) };
        t.push_str(&format!("\n{date}{place}{by}{why}"));
    }
    if r.notes.len() > 8 {
        t.push_str(&format!("\nand {} more", r.notes.len() - 8));
    }
    t.push_str("\nClick the player to report or take back.");
    t
}

/// A player's row, clicked or by its three dots at the right end: their menu (see [`player_menu_body`]).
#[allow(clippy::too_many_arguments)]
fn report_menu(ui: &Ui, row: Rect, key: (i32, usize), name: &str, reported: Option<&lg_app::reports::Reported>, potential: bool, who: Who) {
    let resp = ui.interact(row, ui.scope_id().with(("report-row", key)), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let unfold_row = ui.scope_id().with(("report-unfold-row", key));
    let menu = egui::Popup::menu(&resp).id(ui.scope_id().with(("player-menu", key))).frame(egui::Frame::NONE).width(MENU_W);
    if !menu.is_open() {
        unfold_reset(ui, unfold_row);
    }
    menu.show(|ui| unfold(ui, unfold_row, |ui| player_menu_body(ui, name, reported, potential, who)));
    // the three dots: over the row, so their click is theirs
    let dr = Rect::from_center_size(pos2(row.right() - 18.0, row.center().y), vec2(26.0, row.height() - 8.0));
    let dots = ui.interact(dr, ui.scope_id().with(("report-dots", key)), Sense::click()).on_hover_text("Focus on them, or report them");
    crate::guide::mark_first(ui, "dps.report", dr.expand(2.0));
    let open = egui::Popup::menu(&dots).is_open();
    let painter = ui.painter();
    if dots.hovered() || open {
        painter.rect_filled(dr, 4.0, Color32::from_white_alpha(28));
    }
    let ink = if dots.hovered() || open { fixed::GOLD } else { fixed::MUTED };
    for k in -1..=1 {
        painter.circle_filled(pos2(dr.center().x + k as f32 * 6.0, dr.center().y), 2.0, ink);
    }
    let unfold_dots = ui.scope_id().with(("report-unfold-dots", key));
    if !open {
        unfold_reset(ui, unfold_dots);
    }
    egui::Popup::menu(&dots)
        .frame(egui::Frame::NONE)
        .width(MENU_W)
        .show(|ui| unfold(ui, unfold_dots, |ui| player_menu_body(ui, name, reported, potential, who)));
}

/// The report menu's width.
const MENU_W: f32 = 240.0;
/// How long the menu takes to unfold.
const UNFOLD_S: f64 = 0.16;

/// A menu unfolding downward when it opens: its box grows to the contents' height (as measured last frame), the
/// contents clipped to it and fading in.
fn unfold(ui: &mut Ui, id: egui::Id, add: impl FnOnce(&mut Ui)) {
    let now = ui.input(|i| i.time);
    let opened = ui.data_mut(|d| *d.get_temp_mut_or_insert_with(id.with("at"), || now));
    let t = (((now - opened) / UNFOLD_S) as f32).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - t).powi(3);
    let full: f32 = ui.data(|d| d.get_temp(id.with("h"))).unwrap_or(0.0);
    let v = ui.visuals().clone();
    let top = ui.cursor().min;
    let w = ui.available_width();
    let shown = Rect::from_min_size(top, vec2(w, (full * ease).max(1.0)));
    ui.painter().rect(shown, 6.0, v.window_fill, v.window_stroke, egui::StrokeKind::Inside);
    let inner = ui
        .scope(|ui| {
            ui.set_clip_rect(ui.clip_rect().intersect(shown));
            ui.multiply_opacity(ease);
            egui::Frame::NONE.inner_margin(8.0).show(ui, add).response.rect
        })
        .inner;
    ui.data_mut(|d| d.insert_temp(id.with("h"), inner.height()));
    if t < 1.0 {
        ui.ctx().request_repaint();
    }
}

/// The menu closed: it unfolds again next time.
fn unfold_reset(ui: &Ui, id: egui::Id) {
    ui.data_mut(|d| d.remove::<f64>(id.with("at")));
}

/// A menu row: `draw` paints its icon in the square at its left, `label` after it; true when clicked.
fn menu_row(ui: &mut Ui, label: &str, tip: &str, draw: impl FnOnce(&egui::Painter, Rect)) -> bool {
    let w = if label.is_empty() { 44.0 } else { ui.available_width() };
    let (r, resp) = ui.allocate_exact_size(vec2(w, 30.0), Sense::click());
    let painter = ui.painter();
    if resp.hovered() {
        painter.rect_filled(r, 4.0, Color32::from_white_alpha(24));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    draw(painter, Rect::from_min_size(r.min + vec2(4.0, 0.0), vec2(36.0, r.height())));
    if !label.is_empty() {
        jtext::draw(painter, pos2(r.left() + 46.0, r.center().y), Align2::LEFT_CENTER, label, &text(18.0), fixed::GOLD);
    }
    resp.on_hover_text(tip).clicked()
}

/// A player's menu: in how many of your dungeons with them they were a potential cheater (and reported by how many);
/// a focus on them (DPS and Battles then show only your dungeons with them, tagged where they were one); and the
/// report (red C): report them as a cheater (the run's dungeon goes along), take your report back, or (moderators)
/// clear every report of them.
fn player_menu_body(ui: &mut Ui, name: &str, reported: Option<&lg_app::reports::Reported>, potential: bool, who: Who) {
    use crate::window::{Ask, ServerAsk};
    let (with, flagged) = crate::suspects::runs_with(who.app, &name.to_lowercase());
    ui.label(egui::RichText::new(name).strong());
    if potential || flagged > 0 {
        ui.label(format!("Potential cheater in {flagged} of {with} dungeon{} you ran with them", if with == 1 { "" } else { "s" }));
    } else {
        ui.label(format!("In {with} dungeon{} you ran with them", if with == 1 { "" } else { "s" }));
    }
    if let Some(f) = who.server.flagged(name).filter(|f| f.others() > 0) {
        let n = f.others();
        ui.label(format!(
            "Flagged as potential cheater by {n} other Gobbler user{} ({} run{} in all)",
            if n == 1 { "" } else { "s" },
            f.runs,
            if f.runs == 1 { "" } else { "s" }
        ));
    }
    if let Some(r) = reported {
        ui.label(format!("Reported by {} Gobbler user{}", r.count, if r.count == 1 { "" } else { "s" }));
    }
    ui.separator();
    // the focus, the eye in front
    let paper = ui.visuals().window_fill;
    if menu_row(ui, &format!("Focus on {name}"), "DPS and Battles show only your dungeons with them", |p, r| {
        crate::characters::eye(p, r, fixed::GOLD, paper);
    }) {
        crate::playbag::focus_on_mate(ui, who.props, name, false);
        egui::Popup::close_all(ui.ctx());
    }
    // the report: the red C in its frame
    let online = who.server.user.is_some() && who.server.state == lg_app::server::State::Online;
    if !online {
        ui.label(egui::RichText::new("Log in on the Server tab to report cheaters.").small());
    } else if !lg_app::reports::reportable(name) {
        ui.label(egui::RichText::new("This name cannot be reported.").small());
    } else {
        let mine = reported.is_some_and(|r| r.mine);
        let red = crate::suspects::colours("CHEATER").1;
        let tip = if mine { "Report as a cheater again (replaces your report)" } else { "Report as a cheater" };
        let label = if mine { "Report cheater again" } else { "Report cheater" };
        if menu_row(ui, label, tip, |p, r| {
            let tw = crate::widgets::tag_width(p, "C");
            crate::widgets::tag(p, pos2(r.center().x - tw / 2.0, r.center().y), "C", red);
        }) {
            who.pending.borrow_mut().push(Ask::Server(ServerAsk::ReportCheater {
                ign: name.to_string(),
                reason: String::new(),
                dungeon: who.dungeon.to_string(),
            }));
            egui::Popup::close_all(ui.ctx());
        }
        if mine && ui.button("Take back my report").clicked() {
            who.pending.borrow_mut().push(Ask::Server(ServerAsk::WithdrawReport(name.to_string())));
            egui::Popup::close_all(ui.ctx());
        }
        if who.server.moderates() && reported.is_some() && ui.button("Clear all reports of this player").clicked() {
            who.pending.borrow_mut().push(Ask::Confirm {
                title: "Clear reports".into(),
                text: format!("Remove every report of {name}?\nThis cannot be undone."),
                yes: "Yes".into(),
                no: "No".into(),
                then: Box::new(Ask::Server(ServerAsk::ClearReports(name.to_string()))),
            });
            egui::Popup::close_all(ui.ctx());
        }
    }
    if !who.server.report_feedback.is_empty() {
        ui.separator();
        ui.label(egui::RichText::new(&who.server.report_feedback).small());
    }
}

/// Java's line end in `String.format("%n")`.
const NL: &str = if cfg!(windows) { "\r\n" } else { "\n" };

/// Java `%-<w>s`: padded on the right, never cut.
fn left(t: &str, w: usize) -> String {
    format!("{t:<w$}")
}

/// Java `bossText`: one boss as text for the clipboard (Moonlight Village's phases are not ported yet).
pub fn boss_text(data: &lg_gamedata::GameData, zone: &lg_app::localtime::Zone, run: &Run, b: &Boss) -> String {
    let class = |t: i32| data.classes.iter().find(|k| k.id == t).map_or("?".to_string(), |k| k.name.clone());
    let mut out =
        format!("{} - {} ({})  {}\n", b.name.as_deref().unwrap_or("null"), run.dungeon, when(zone, run.start), duration(b.fight_ms));
    if run.guild_hall {
        const SLOTS: [&str; 4] = ["Weapon", "Ability", "Armor", "Ring"];
        let loadout = match b.loadout {
            None => "unknown".to_string(),
            Some(l) => (0..4)
                .map(|i| {
                    let id = l[i];
                    let name =
                        if id <= 0 { "empty".to_string() } else { data.items.item(id).map_or(format!("Item {id}"), |it| it.name.clone()) };
                    format!("{}: {name}", SLOTS[i])
                })
                .collect::<Vec<_>>()
                .join(", "),
        };
        out += &format!("{loadout}\n");
        out += &format!("{} {} {} {:>8} {:>10} {:>7}{NL}", left("#", 3), left("Name", 14), left("Class", 12), "DPS", "DMG", "%");
        for (i, pl) in b.players.iter().enumerate() {
            out += &format!(
                "{} {} {} {:>8} {:>10} {:>6.1}%{NL}",
                left(&(i + 1).to_string(), 3),
                left(&pl.name, 14),
                left(&class(pl.class_type), 12),
                num(dps(b, pl).round() as i64),
                num(i64::from(pl.damage)),
                share(b, pl)
            );
        }
        return out;
    }
    out +=
        &format!("{} {} {} {:>8} {:>10} {:>8} {:>7}{NL}", left("#", 3), left("Player", 14), left("Class", 12), "DPS", "DMG", "Taken", "%");
    for (i, pl) in b.players.iter().enumerate() {
        out += &format!(
            "{} {} {} {:>8} {:>10} {:>8} {:>6.1}%{}{NL}",
            left(&(i + 1).to_string(), 3),
            left(&pl.name, 14),
            left(&class(pl.class_type), 12),
            num(dps(b, pl).round() as i64),
            num(i64::from(pl.damage)),
            num(i64::from(pl.taken)),
            share(b, pl),
            if pl.died { "  died" } else { "" }
        );
    }
    out
}

const DANCERS: [i32; 3] = [20450, 20451, 20452];

/// The dungeon visit a run belongs to: the one in progress for the live run, else the one linked to it.
fn visit_of<'a>(app: &'a lg_app::App, run: &Run, live: bool) -> Option<&'a lg_app::dungeon_visits::Visit> {
    if live {
        return app.dungeon_visits.current.as_ref().filter(|v| v.dungeon == run.dungeon);
    }
    app.dungeon_visits.visits.iter().find(|v| v.run_start == run.start)
}

fn phase_ms(ph: &lg_app::dungeon_visits::MvPhase, v: &lg_app::dungeon_visits::Visit, now: i64) -> i64 {
    if ph.duration_ms > 0 { ph.duration_ms } else { (now - v.start - ph.start_ms).max(0) }
}

/// Your damage between two times after entering (the visit keeps it per second).
fn dealt(v: &lg_app::dungeon_visits::Visit, from: i64, to: i64) -> i64 {
    let end = ((to + 999) / 1000).min(v.dealt.len() as i64);
    ((from / 1000)..end).map(|s| i64::from(v.dealt[s as usize])).sum()
}

fn dancer_name(t: i32) -> String {
    match t {
        20450 => "Sage Genji".into(),
        20451 => "Dancer Miko".into(),
        20452 => "Drummer Kaguya".into(),
        _ => t.to_string(),
    }
}

/// Java `dancersBar`: the three dancers' phases summed up (time, your damage and DPS, at the lantern, flames).
fn dancers_bar(ui: &Ui, p: &Palette, v: &lg_app::dungeon_visits::Visit, now: i64, at: egui::Pos2, w: f32) -> f32 {
    let painter = ui.painter();
    let (mut ms, mut dmg, mut lantern, mut range, mut flames) = (0i64, 0i64, 0i64, 0i64, 0i32);
    let mut per: Vec<(i32, i32)> = Vec::new();
    for ph in v.mv_phases.iter().filter(|ph| DANCERS.contains(&ph.boss)) {
        let d = phase_ms(ph, v, now);
        ms += d;
        dmg += dealt(v, ph.start_ms, ph.start_ms + d);
        lantern += ph.lantern_ms;
        range += ph.range_ms;
        flames += ph.flames;
        match per.iter_mut().find(|x| x.0 == ph.boss) {
            Some(x) => x.1 += ph.flames,
            None => per.push((ph.boss, ph.flames)),
        }
    }
    let tf = text(16.0);
    let sf = text(15.0);
    let h = jtext::height(painter, &tf).max(jtext::height(painter, &sf)) + 16.0;
    let r = Rect::from_min_size(at, vec2(w, h));
    painter.rect_filled(r, 0.0, crate::widgets::brighter(p.sand));
    painter.rect_filled(Rect::from_min_size(at, vec2(3.0, h)), 0.0, fixed::GOLD);
    jtext::draw_bold(painter, pos2(r.left() + 14.0, r.center().y), Align2::LEFT_CENTER, "Dancers interim", &tf, fixed::GOLD);
    let at_lantern = if lantern > 0 { format!("{}%", (100.0 * range as f64 / lantern as f64).round()) } else { "-".into() };
    let stats = format!(
        "{}   \u{00B7}   {} DMG   \u{00B7}   {} DPS   \u{00B7}   at lantern {at_lantern}   \u{00B7}   {flames} flames",
        duration(ms),
        num(dmg),
        num((dmg as f64 * 1000.0 / ms.max(1000) as f64).round() as i64)
    );
    jtext::draw(painter, pos2(r.right() - 14.0, r.center().y), Align2::RIGHT_CENTER, &stats, &sf, p.ink);
    let tip = std::iter::once("Kaguya, Genji and Miko together, before Umi".to_string())
        .chain(per.iter().map(|(b, f)| format!("{}: {f} flames", dancer_name(*b))))
        .collect::<Vec<_>>()
        .join("\n");
    widgets::tip(ui, r, ("dancers", v.start), &tip);
    h
}

/// Java `phaseTable`: one row per phase (song, damage or lantern, time, your damage and DPS, at the lantern,
/// flames), then the totals.
#[allow(clippy::too_many_arguments)]
fn phase_table(
    ui: &Ui,
    painter: &egui::Painter,
    p: &Palette,
    v: &lg_app::dungeon_visits::Visit,
    phases: &[&lg_app::dungeon_visits::MvPhase],
    now: i64,
    at: egui::Pos2,
    w: f32,
) -> f32 {
    let cols = ["Phase", "Song", "Type", "Time", "Your DMG", "Your DPS", "At lantern", "Flames"];
    // Phase at most 60, Flames at most 70, Song wider; the rest share
    let rest = ((w - 60.0 - 70.0 - 220.0) / 5.0).floor();
    let widths = [60.0, 220.0 + (w - 60.0 - 70.0 - 220.0 - rest * 5.0), rest, rest, rest, rest, rest, 70.0];
    let head_h = 36.0;
    let hr = Rect::from_min_size(at, vec2(w, head_h));
    painter.rect_filled(hr, 0.0, p.header);
    let mut x = at.x;
    for (i, c) in cols.iter().enumerate() {
        jtext::draw(painter, pos2(x + widths[i] / 2.0, hr.center().y), Align2::CENTER_CENTER, c, &small(), p.ink_soft);
        x += widths[i];
        if i < cols.len() - 1 {
            painter.rect_filled(Rect::from_min_size(pos2(x - 1.0, hr.top() + 4.0), vec2(1.0, head_h - 8.0)), 0.0, p.line);
        }
    }
    painter.rect_filled(Rect::from_min_size(pos2(at.x, hr.bottom() - 1.0), vec2(w, 1.0)), 0.0, p.line);
    let (mut tms, mut tdmg, mut tl, mut tr, mut tf) = (0i64, 0i64, 0i64, 0i64, 0i32);
    let mut rows: Vec<[String; 8]> = Vec::new();
    for (i, ph) in phases.iter().enumerate() {
        let ms = phase_ms(ph, v, now);
        let dmg = dealt(v, ph.start_ms, ph.start_ms + ms);
        let last = ph.lantern && i > 0 && phases[i - 1].lantern;
        rows.push([
            (i + 1).to_string(),
            ph.title.clone(),
            if ph.lantern { if last { "Lantern (final)" } else { "Lantern" } } else { "Damage" }.into(),
            duration(ms),
            num(dmg),
            num((dmg as f64 * 1000.0 / ms.max(1000) as f64).round() as i64),
            if ph.lantern && ph.lantern_ms > 0 {
                format!("{}%", (100.0 * ph.range_ms as f64 / ph.lantern_ms as f64).round())
            } else {
                "-".into()
            },
            if ph.duration_ms > 0 { ph.flames.to_string() } else { "...".into() },
        ]);
        tms += ms;
        tdmg += dmg;
        tl += ph.lantern_ms;
        tr += ph.range_ms;
        tf += ph.flames;
    }
    rows.push([
        "Total".into(),
        String::new(),
        String::new(),
        duration(tms),
        num(tdmg),
        num((tdmg as f64 * 1000.0 / tms.max(1000) as f64).round() as i64),
        if tl > 0 { format!("{}%", (100.0 * tr as f64 / tl as f64).round()) } else { "-".into() },
        tf.to_string(),
    ]);
    let total = rows.len() - 1;
    let mut y = hr.bottom();
    let f = text(18.0);
    for (k, row) in rows.iter().enumerate() {
        let rr = Rect::from_min_size(pos2(at.x, y), vec2(w, 24.0));
        painter.rect_filled(rr, 0.0, if k % 2 == 1 { p.header } else { p.paper });
        let mut x = at.x;
        for (i, t) in row.iter().enumerate() {
            let mut color = p.ink;
            if i == 7 {
                color = fixed::GOLD;
            }
            if i == 6
                && let Some(pct) = t.strip_suffix('%').and_then(|n| n.parse::<i32>().ok())
            {
                color = if pct >= 90 {
                    fixed::GREEN
                } else if pct < 60 {
                    Color32::from_rgb(0xBE, 0x33, 0x2D)
                } else {
                    p.ink
                };
            }
            if k == total {
                color = if i == 7 { fixed::GOLD } else { p.ink_soft };
            }
            let draw = if k == total { jtext::draw_bold } else { jtext::draw };
            draw(painter, pos2(x + 8.0, rr.center().y), Align2::LEFT_CENTER, t, &f, color);
            x += widths[i];
        }
        y += 24.0;
    }
    let r = Rect::from_min_max(at, pos2(at.x + w, y));
    widgets::tip(
        ui,
        r,
        ("phases", v.start, phases[0].boss),
        "At lantern: your time within 3.5 tiles of the lantern while it was there.\nFlames: the score the game gave for the phase.",
    );
    y - at.y
}
