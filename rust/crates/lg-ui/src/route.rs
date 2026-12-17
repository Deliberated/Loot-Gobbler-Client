//! The Overview's quest route, a box of its own: bundles of the dungeons between you and the missions (and fame
//! bonuses) you track, from what you can do now at the left to the rewards at the right, a line from each bundle to
//! what it opens; dashed lines where runs count elsewhere too (see `lg_app::quest_graph`).

use crate::icons::Icons;
use crate::jtext;
use crate::theme::{Palette, fixed};
use crate::widgets::{self, text};
use egui::{Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};
use lg_app::App;
use lg_app::quest_graph::{Bundle, Graph};
use lg_app::quest_route;

const COL_W: f32 = 232.0;
/// A goal's box: its rewards, the points below.
const GOAL_H: f32 = 58.0;
const ICON: f32 = 30.0;
const CLAIM: Color32 = Color32::from_rgb(0xF2, 0xC2, 0x30);

/// "8.5" or "6" (no ".0").
fn trim(v: f64) -> String {
    if (v - v.round()).abs() < 1e-9 { format!("{}", v.round() as i64) } else { format!("{v}") }
}

/// The dungeons an objective asking for any dungeon of a difficulty may take: those you ran most first, then the
/// rest from the easiest.
fn pool(app: &App) -> Vec<String> {
    let data = app.world.data();
    // (all PCs' counts together)
    let counts = app.world.dungeon_stats.combined();
    let ran = |n: &str| counts.get(n).map_or(0, |i| i.entered);
    let mut all: Vec<(&String, f64)> = data
        .difficulty
        .iter()
        .filter(|(n, d)| **d > 0.0 && data.dungeons.portal_by_name.contains_key(*n) && !n.contains("Realm"))
        .map(|(n, d)| (n, *d))
        .collect();
    all.sort_by(|a, b| ran(b.0).cmp(&ran(a.0)).then(a.1.total_cmp(&b.1)).then(a.0.cmp(b.0)));
    all.into_iter().map(|(n, _)| n.clone()).collect()
}

/// The box: a hint while nothing is tracked, else the flow (scrolling sideways when it is wider than the box).
pub fn section(
    ui: &mut Ui,
    p: &Palette,
    app: &App,
    icons: &mut Icons,
    props: &lg_app::properties::Properties,
    now: i64,
    asks: &mut Vec<crate::window::Ask>,
) {
    let value = props.get(quest_route::KEY).unwrap_or("").to_string();
    let goals = quest_route::goals(&value);
    let bonus_value = props.get(lg_app::fame_bonus::KEY).unwrap_or("").to_string();
    let bonuses = crate::fame_bonuses::route_bonuses(app, props);
    let mut untrack: Option<String> = None;
    let route_top = ui.cursor().min.y;
    widgets::row(
        ui,
        p,
        16.0,
        icons,
        vec![Box::new(|ui: &mut Ui, icons: &mut Icons| {
            widgets::heading(ui, p, "Quest route");
            ui.add_space(6.0);
            if goals.is_empty() && bonuses.is_empty() {
                widgets::muted(
                    ui,
                    "Click a mission under Quests (or a fame bonus's route mark) to track it: the dungeons on the way to it flow here, in the order they open.",
                );
                return;
            }
            let data = app.world.data();
            let pool = pool(app);
            let picks = quest_route::choices(props.get(quest_route::CHOICES_KEY).unwrap_or(""));
            let graph = lg_app::quest_graph::graph(&app.missions, &goals, &data.difficulty, &pool, &picks, &bonuses, now / 1000);
            if graph.nodes.is_empty() && graph.goals.is_empty() {
                widgets::muted(ui, "The missions you track load when you log in to the game.");
                return;
            }
            let total = graph.runs();
            widgets::soft(
                ui,
                p,
                &format!(
                    "You need {total} dungeon{} to complete your goal{}. Click on the dungeons for more information.",
                    if total == 1 { "" } else { "s" },
                    if goals.len() + bonuses.len() == 1 { "" } else { "s" }
                ),
            );
            ui.add_space(6.0);
            egui::ScrollArea::horizontal().id_salt("quest-route").show(ui, |ui| {
                let rewards = goal_rewards(app, &graph, now / 1000);
                let mut colours: std::collections::HashMap<String, Color32> =
                    quest_route::tracked(&value).into_iter().map(|(k, c)| (k, crate::quests::lane_colour(c))).collect();
                let used: Vec<usize> = quest_route::tracked(&value).into_iter().map(|(_, c)| c).collect();
                let mut free = (0..).filter(|c| !used.contains(c));
                for (name, _) in &bonuses {
                    let c = free.next().unwrap_or(0);
                    colours.insert(lg_app::fame_bonus::route_key(name), crate::quests::lane_colour(c));
                }
                let picks_value = props.get(quest_route::CHOICES_KEY).unwrap_or("");
                untrack = flow_new(ui, p, app, icons, &graph, &pool, picks_value, &rewards, &colours);
            });
        })],
    );
    // the tours frame the whole section
    let m = ui.max_rect();
    crate::guide::mark(
        ui,
        "route.section",
        egui::Rect::from_min_max(egui::pos2(m.left(), route_top), egui::pos2(m.right(), ui.cursor().min.y)),
    );
    if let Some(k) = untrack {
        match k.strip_prefix("bonus:") {
            Some(name) => {
                asks.push(crate::window::Ask::Set(lg_app::fame_bonus::KEY.into(), lg_app::fame_bonus::toggled(&bonus_value, name)))
            }
            None => asks.push(crate::window::Ask::Set(quest_route::KEY.into(), quest_route::toggled(&value, &k))),
        }
    }
}

/// A portal in a bundle: its cell's width, the picture's size.
const CELL: f32 = 46.0;
const PORTAL: f32 = 36.0;
/// A bundle's height (one row of portals), a row more.
const TRAY_H: f32 = 74.0;
const TRAY_ROW: f32 = 58.0;
/// At most this many portals in a row of a bundle.
const PER_ROW: usize = 8;
/// The room above a one-of-several bundle for its label.
const LABEL_H: f32 = 16.0;
const ONE_OF: Color32 = Color32::from_rgb(0x3F, 0xC4, 0xD6);
const GOAL_W: f32 = 230.0;

/// A bundle's size (a one-of-several's with its label above it).
fn bundle_size(painter: &egui::Painter, b: &Bundle) -> egui::Vec2 {
    let grid = |n: usize| {
        let per = n.clamp(1, PER_ROW);
        let rows = n.div_ceil(PER_ROW).max(1);
        vec2(per as f32 * CELL + 16.0, TRAY_H + (rows - 1) as f32 * TRAY_ROW)
    };
    match b {
        Bundle::All(v) => grid(v.len()),
        Bundle::Bonus(v) => grid(v.len()),
        Bundle::OneOf { options, .. } => vec2(options.len() as f32 * (CELL + 10.0) + 6.0, TRAY_H + LABEL_H),
        Bundle::Range { .. } => vec2(214.0, TRAY_H),
        Bundle::Other(t) => vec2((jtext::width(painter, t, &text(14.0)) + 24.0).clamp(120.0, 260.0), 34.0),
    }
}

/// A dungeon's portal at `c`, `size` wide, tinted.
#[allow(clippy::too_many_arguments)]
fn portal_at(
    ui: &Ui,
    painter: &egui::Painter,
    data: &lg_gamedata::GameData,
    icons: &mut Icons,
    name: &str,
    c: Pos2,
    size: f32,
    tint: Color32,
) {
    if let Some(id) = crate::fame_bonuses::portal_id(data, name) {
        icons.draw_portal(ui.ctx(), painter, data, id, Rect::from_center_size(c, vec2(size, size)), tint);
    }
}

/// A dashed rectangle.
fn dashed_rect(painter: &egui::Painter, r: Rect, stroke: Stroke) {
    let pts = vec![
        r.left_top(),
        r.right_top(),
        r.right_top(),
        r.right_bottom(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    painter.extend(Shape::dashed_line(&pts, stroke, 6.0, 4.0));
}

/// A bundle: all of these (plain), one of these (cyan, slashes between; a click on a portal picks it), any of a
/// difficulty (dashed, a stack of what fits), anything else (a line of text), a fame bonus's dungeons. Its runs below
/// each portal. A click elsewhere on it: the mission (or fame bonus) it is for.
#[allow(clippy::too_many_arguments)]
fn bundle_box(
    ui: &Ui,
    painter: &egui::Painter,
    p: &Palette,
    data: &lg_gamedata::GameData,
    icons: &mut Icons,
    pool: &[String],
    choices_value: &str,
    r: Rect,
    i: usize,
    n: &lg_app::quest_graph::Node,
    now: bool,
    only: Option<&[String]>,
) {
    let edge = if now { p.gold } else { p.line };
    // a fame bonus hovered: the dungeons that do not count for it darkened
    let off = |d: &str| only.is_some_and(|o| !o.contains(&lg_app::fame_bonus::plain(d)));
    let runs_f = crate::theme::head(15.0);
    let small = text(13.0);
    let rating = |d: &str| data.difficulty.get(d).copied();
    let diff_text = |d: &str| rating(d).map_or(String::new(), |v| format!(" (difficulty {})", trim(v)));
    let tip_name = format!("{}: click for the mission", n.name);
    match &n.bundle {
        Bundle::All(_) | Bundle::Bonus(_) => {
            let list: Vec<(String, i32)> = match &n.bundle {
                Bundle::All(v) => v.clone(),
                Bundle::Bonus(v) => v.iter().map(|d| (d.clone(), 1)).collect(),
                _ => Vec::new(),
            };
            open_mission(ui, r, ("route-bundle", i), Some(&n.mission));
            painter.rect_filled(r, 10.0, p.header);
            painter.rect_stroke(r, 10.0, Stroke::new(if now { 1.5 } else { 1.0 }, edge), StrokeKind::Inside);
            for (k, (d, runs)) in list.iter().enumerate() {
                let (col, row) = ((k % PER_ROW) as f32, (k / PER_ROW) as f32);
                let c = pos2(r.left() + 8.0 + CELL * (col + 0.5), r.top() + 8.0 + PORTAL / 2.0 + row * TRAY_ROW);
                let dark = off(d);
                portal_at(ui, painter, data, icons, d, c, PORTAL, if dark { Color32::from_gray(60) } else { Color32::WHITE });
                jtext::draw(
                    painter,
                    pos2(c.x, c.y + PORTAL / 2.0 + 13.0),
                    Align2::CENTER_CENTER,
                    &format!("×{runs}"),
                    &runs_f,
                    if dark { fixed::MUTED.gamma_multiply(0.5) } else { p.gold },
                );
                let cell = Rect::from_center_size(c, vec2(CELL, PORTAL));
                widgets::tip(ui, cell, ("route-portal", i, k), &format!("{d}{}\n{}", diff_text(d), tip_name));
            }
        }
        Bundle::OneOf { id, options, picked, front } => {
            let tr = Rect::from_min_max(pos2(r.left(), r.top() + LABEL_H), r.max);
            open_mission(ui, tr, ("route-bundle", i), Some(&n.mission));
            painter.rect_filled(tr, 10.0, p.header);
            painter.rect_stroke(tr, 10.0, Stroke::new(1.5, ONE_OF), StrokeKind::Inside);
            jtext::draw(
                painter,
                pos2(tr.left() + 10.0, tr.top() - 2.0),
                Align2::LEFT_BOTTOM,
                &format!("ONE OF {}", options.len()),
                &crate::theme::head(12.0),
                ONE_OF,
            );
            for (k, (d, left, asked)) in options.iter().enumerate() {
                let x = tr.left() + 8.0 + k as f32 * (CELL + 10.0) + CELL / 2.0;
                let c = pos2(x, tr.top() + 8.0 + PORTAL / 2.0);
                // none taken yet (nothing picked or begun): all of them alike
                let taken = front.as_ref().is_none_or(|f| f == d);
                let cell = Rect::from_center_size(c, vec2(CELL, PORTAL + 6.0));
                let resp = ui
                    .interact(cell, ui.scope_id().with(("route-pick", i, k)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                let dark = off(d);
                let tint = if dark {
                    Color32::from_gray(60)
                } else if taken || resp.hovered() {
                    Color32::WHITE
                } else {
                    Color32::from_gray(115)
                };
                if picked.contains(d) && !dark {
                    painter.rect_stroke(cell.expand(1.0), 5.0, Stroke::new(1.5, p.gold), StrokeKind::Inside);
                }
                portal_at(ui, painter, data, icons, d, c, PORTAL, tint);
                jtext::draw(
                    painter,
                    pos2(x, c.y + PORTAL / 2.0 + 13.0),
                    Align2::CENTER_CENTER,
                    &format!("{}/{asked}", asked - left),
                    &small,
                    if taken { p.ink } else { fixed::MUTED },
                );
                if k + 1 < options.len() {
                    let sx = x + CELL / 2.0 + 5.0;
                    painter.line_segment(
                        [pos2(sx + 4.0, tr.top() + 14.0), pos2(sx - 4.0, tr.top() + 46.0)],
                        Stroke::new(1.5, ONE_OF.gamma_multiply(0.7)),
                    );
                }
                let what = if picked.contains(d) { "picked: click to let it go" } else { "click to pick it" };
                widgets::tip(ui, cell, ("route-pick-tip", i, k), &format!("{d}{}: {}/{asked}\n{what}", diff_text(d), asked - left));
                if resp.clicked() {
                    let value = quest_route::toggled_choice(choices_value, id, d);
                    crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(quest_route::CHOICES_KEY.into(), value));
                }
            }
        }
        Bundle::Range { low, high, needed, asked, fed, front } => {
            painter.rect_filled(r, 10.0, p.header);
            dashed_rect(painter, r.shrink(1.0), Stroke::new(1.5, p.gold.gamma_multiply(if now { 1.0 } else { 0.7 })));
            let fits = |d: &str| rating(d).is_some_and(|v| v >= low - 1e-9 && v <= high + 1e-9);
            let mut all: Vec<&String> = pool.iter().filter(|d| fits(d)).collect();
            all.sort_by(|a, b| rating(b).unwrap_or(0.0).total_cmp(&rating(a).unwrap_or(0.0)).then(a.cmp(b)));
            let ir = Rect::from_center_size(pos2(r.left() + 30.0 + PORTAL / 2.0, r.center().y + 2.0), vec2(PORTAL, PORTAL));
            for (k, d) in all.iter().filter(|d| Some(**d) != front.as_ref()).take(2).enumerate().collect::<Vec<_>>().into_iter().rev() {
                portal_at(ui, painter, data, icons, d, ir.center() - vec2(8.0, 8.0) * (k + 1) as f32, PORTAL, Color32::from_gray(130));
            }
            if let Some(f) = front {
                portal_at(ui, painter, data, icons, f, ir.center(), PORTAL, Color32::WHITE);
            }
            let tx = ir.right() + 14.0;
            jtext::draw(
                painter,
                pos2(tx, r.top() + 8.0),
                Align2::LEFT_TOP,
                &format!("×{}", (needed - fed).max(0)),
                &crate::theme::head(24.0),
                p.gold,
            );
            jtext::draw(
                painter,
                pos2(tx, r.top() + 36.0),
                Align2::LEFT_TOP,
                &format!("any {}–{} · {}/{asked}", trim(*low), trim(*high), asked - needed),
                &small,
                p.ink_soft,
            );
            // runs still to do elsewhere on the route that will count here too (not done yet)
            if *fed > 0 {
                jtext::draw(painter, pos2(tx, r.top() + 52.0), Align2::LEFT_TOP, &format!("+{fed} from linked runs"), &small, fixed::GREEN);
            }
            let entries: Vec<Entry> = all
                .iter()
                .map(|d| Entry { name: (*d).clone(), note: rating(d).map_or(String::new(), trim), taken: Some(*d) == front.as_ref() })
                .collect();
            let panel_open = entries.len() > 1 && stack_panel(ui, p, data, icons, ir.expand(6.0), &format!("range {i}"), &entries);
            if !panel_open {
                open_mission(ui, r, ("route-bundle", i), Some(&n.mission));
            }
            let tip = format!(
                "{}: any {needed} dungeons of difficulty {}–{}{}\n{tip_name}",
                n.name,
                trim(*low),
                trim(*high),
                if *fed > 0 { format!("\n{fed} of them from runs linked to it (still to do)") } else { String::new() }
            );
            widgets::tip(ui, Rect::from_min_max(pos2(ir.right() + 8.0, r.top()), r.max), ("route-range", i), &tip);
        }
        Bundle::Other(t) => {
            open_mission(ui, r, ("route-bundle", i), Some(&n.mission));
            painter.rect_stroke(r, 14.0, Stroke::new(1.0, p.line), StrokeKind::Inside);
            let f = text(14.0);
            let col = if t.ends_with("claim it") { CLAIM } else { fixed::MUTED };
            jtext::draw(
                painter,
                pos2(r.left() + 12.0, r.center().y),
                Align2::LEFT_CENTER,
                &widgets::fit(painter, t, &f, r.width() - 24.0),
                &f,
                col,
            );
            widgets::tip(ui, r, ("route-other", i), &format!("{t}\n{tip_name}"));
        }
    }
}

/// A dungeon in a stack's panel: its name, what shows under it (its difficulty), whether it is the one taken.
struct Entry {
    name: String,
    note: String,
    taken: bool,
}

/// Whether the mouse at `q` is on what this ui shows: inside its clip (not scrolled away under the bars above) and
/// on its layer (no window over it).
fn visible_at(ui: &Ui, q: Pos2) -> bool {
    ui.clip_rect().contains(q) && ui.ctx().layer_id_at(q) == Some(ui.layer_id())
}

/// A stack's dungeons folded open above it while the mouse is on it (as the fame graph's stacks open): their portals
/// in a grid with their difficulty under each, the one taken marked in gold. Open while the mouse is on the stack, the
/// panel, or crossing the gap between them. Whether it is open.
fn stack_panel(ui: &Ui, p: &Palette, data: &lg_gamedata::GameData, icons: &mut Icons, ir: Rect, salt: &str, entries: &[Entry]) -> bool {
    const CELL: f32 = 46.0;
    const PER_ROW: usize = 6;
    let cols = entries.len().min(PER_ROW);
    let rows = entries.len().div_ceil(PER_ROW);
    let row_h = CELL + 12.0;
    let (w, h) = (cols as f32 * CELL + 16.0, rows as f32 * row_h + 12.0);
    let panel = Rect::from_min_size(pos2(ir.center().x - 20.0, ir.top() - 8.0 - h), vec2(w, h));
    let hover = ui.input(|i| i.pointer.hover_pos());
    let id = ui.scope_id().with(("route-stack", salt));
    let was_open: bool = ui.data(|m| m.get_temp(id)).unwrap_or(false);
    // only where the stack is seen: not where it is scrolled under the bars above, nor under another window
    let on_stack = hover.is_some_and(|q| ir.expand(6.0).contains(q) && visible_at(ui, q));
    let gap = Rect::from_min_max(pos2(ir.left(), panel.bottom() - 2.0), pos2(ir.right(), ir.top() + 2.0));
    let open = on_stack || (was_open && hover.is_some_and(|q| panel.contains(q) || gap.contains(q)));
    ui.data_mut(|m| m.insert_temp(id, open));
    let t = ui.ctx().animate_bool_with_time(id.with("t"), open, 0.2);
    if t <= 0.0 {
        return false;
    }
    // over everything else, folding out of the stack
    egui::Area::new(id.with("panel")).order(egui::Order::Foreground).fixed_pos(panel.min).show(ui.ctx(), |aui| {
        let (area, _) = aui.allocate_exact_size(panel.size(), Sense::hover());
        let mut painter = aui.painter().clone();
        painter.set_opacity(t);
        let e = 1.0 - (1.0 - t) * (1.0 - t);
        let from = ir.center();
        let grown = Rect::from_center_size(
            area.center() + (from - area.center()) * (1.0 - e) * 0.6,
            vec2(area.width() * (0.5 + 0.5 * e), area.height() * (0.5 + 0.5 * e)),
        );
        let ground = Color32::from_rgb(p.header.r(), p.header.g(), p.header.b());
        painter.rect(grown, 6.0, ground, Stroke::new(1.0, p.gold.gamma_multiply(0.6)), StrokeKind::Inside);
        for (k, en) in entries.iter().enumerate() {
            let (c, rw) = ((k % PER_ROW) as f32, (k / PER_ROW) as f32);
            let cell = Rect::from_min_size(pos2(area.left() + 8.0 + c * CELL, area.top() + 8.0 + rw * row_h), vec2(CELL, row_h));
            let cell = Rect::from_center_size(cell.center() + (from - cell.center()) * (1.0 - e) * 0.6, cell.size());
            let resp = aui.interact(cell, id.with(("cell", k)), Sense::hover()).on_hover_text(&en.name);
            let under = t > 0.99 && resp.hovered();
            let mag = aui.ctx().animate_value_with_time(id.with(("mag", k)), if under { 1.2 } else { 1.0 }, 0.08);
            let icon_c = pos2(cell.center().x, cell.top() + CELL / 2.0);
            if let Some(pid) = crate::fame_bonuses::portal_id(data, &en.name) {
                let size = ICON * (0.6 + 0.4 * e) * mag;
                icons.draw_portal(aui.ctx(), &painter, data, pid, Rect::from_center_size(icon_c, vec2(size, size)), Color32::WHITE);
            }
            if en.taken {
                // the one taken: gold underneath
                painter.rect_filled(Rect::from_min_size(pos2(icon_c.x - 8.0, cell.top() + CELL - 3.0), vec2(16.0, 2.0)), 1.0, p.gold);
            }
            jtext::draw(&painter, pos2(icon_c.x, cell.top() + CELL), Align2::CENTER_TOP, &en.note, &text(12.0), p.ink_soft);
        }
    });
    ui.ctx().request_repaint();
    true
}

/// A box clicked: the Quests page opens at the mission it is for.
fn open_mission(ui: &Ui, r: Rect, id: impl std::hash::Hash + std::fmt::Debug, key: Option<&str>) {
    let Some(key) = key else { return };
    let resp = ui.interact(r, ui.scope_id().with(id), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        match key.strip_prefix("bonus:") {
            Some(name) => crate::window::open_later(ui.ctx(), format!("Profile:fame:{name}")),
            None => crate::window::open_later(ui.ctx(), format!("Profile:quests:{key}")),
        }
    }
}

/// What a goal brings: the items (the same item from several missions added up), the choices (one item of each),
/// the battle pass points; for a fame bonus the fame the character gains with it, and how.
#[derive(Default)]
struct GoalReward {
    /// Each item, how many, the mission giving it (the first, where several do).
    items: Vec<(i32, i64, String)>,
    /// Each choice and the mission it is chosen at.
    choices: Vec<(Vec<(i32, i64)>, String)>,
    points: i64,
    fame: Option<(i64, String)>,
    /// The missions counted in (the goal and those on the way to it no other goal takes).
    missions: Vec<String>,
}

/// Each goal's rewards: a mission's own and those of the missions the route completes on the way to it (each counted
/// for the first goal it leads to; claimed ones not at all); a fame bonus's fame for the character it is for.
fn goal_rewards(app: &App, graph: &Graph, now_s: i64) -> std::collections::HashMap<String, GoalReward> {
    let views = app.missions.views(now_s);
    let by: std::collections::HashMap<String, &lg_app::missions::Mission> =
        views.iter().flat_map(|(s, l)| l.iter().map(move |v| (format!("{}:{}", s.id, v.mission.id), v.mission))).collect();
    let after: std::collections::HashMap<&String, &String> = graph.after.iter().collect();
    let goals: Vec<&String> = graph.goals.iter().map(|(k, _)| k).collect();
    let mut taken: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut out = std::collections::HashMap::new();
    for g in &goals {
        let mut r = GoalReward::default();
        if let Some(name) = g.strip_prefix("bonus:") {
            if let Some(set) = lg_app::fame_bonus::SETS.iter().find(|s| s.name == name) {
                // the fame it adds as such (its share of the base fame shows on the Fame Bonuses page)
                let (_, flat) = parse_bonus(set.bonus);
                r.fame = Some((flat, set.bonus.to_string()));
            }
            out.insert(g.to_string(), r);
            continue;
        }
        // the goal, then back along the missions it waits for
        let mut at = Some(*g);
        let mut depth = 0;
        while let Some(k) = at {
            depth += 1;
            if depth > 64 {
                break;
            }
            let own = k == *g;
            let other_goal = !own && goals.contains(&k);
            let done = graph.finished.contains(k);
            if !other_goal
                && !done
                && taken.insert(k.clone())
                && let Some(m) = by.get(k)
            {
                add_rewards(&mut r, m, k);
                r.missions.push(graph.names.get(k).cloned().unwrap_or_else(|| k.clone()));
            }
            if other_goal {
                break;
            }
            at = after.get(k).copied();
        }
        out.insert(g.to_string(), r);
    }
    out
}

/// A mission's rewards into a goal's: one item: added up; several: a choice; points.
fn add_rewards(r: &mut GoalReward, m: &lg_app::missions::Mission, key: &str) {
    for group in m.reward_groups() {
        let group: Vec<&lg_app::missions::Reward> = group.iter().flat_map(|x| x.as_ref()).collect();
        if group.len() == 1 && group[0].kind == 1 {
            r.points += group[0].amount;
            continue;
        }
        let items: Vec<(i32, i64)> = group.iter().filter(|x| x.kind == 2 && x.item_id() > 0).map(|x| (x.item_id(), x.amount)).collect();
        match items.len() {
            0 => {}
            1 => match r.items.iter_mut().find(|(id, _, _)| *id == items[0].0) {
                Some(e) => e.1 += items[0].1,
                None => r.items.push((items[0].0, items[0].1, key.to_string())),
            },
            _ => r.choices.push((items, key.to_string())),
        }
    }
}

/// "+7.5%, +3,000 Fame": the share of the base fame and the fame on top (its thousands written with commas).
pub(crate) fn parse_bonus(t: &str) -> (f64, i64) {
    let (pct, rest) = match t.split_once('%') {
        Some((a, b)) => (a.trim().trim_start_matches('+').parse().unwrap_or(0.0), b),
        None => (0.0, t),
    };
    let digits: String = rest.chars().filter(char::is_ascii_digit).collect();
    (pct, digits.parse().unwrap_or(0))
}

const REWARD: f32 = 30.0;
const REWARD_ROW: f32 = 36.0;
/// The width the rewards have in a goal's box (the star left, the cross right).
const REWARD_W: f32 = COL_W - 36.0 - 30.0;

/// A reward's place in a goal's box: an item (its index) or a choice's stack (its index).
#[derive(Clone, Copy)]
enum Slot {
    Item(usize),
    Choice(usize),
}

/// The rewards in rows that fit the box, each slot with its width.
fn reward_rows(rw: &GoalReward) -> Vec<Vec<(Slot, f32)>> {
    let count_w = |n: i64| if n > 1 { 4.0 + 8.0 * (n.to_string().len() as f32 + 1.0) } else { 0.0 };
    let slots = rw
        .items
        .iter()
        .enumerate()
        .map(|(i, (_, n, _))| (Slot::Item(i), REWARD + count_w(*n) + 6.0))
        .chain(rw.choices.iter().enumerate().map(|(j, _)| (Slot::Choice(j), REWARD + 16.0)));
    let mut rows: Vec<Vec<(Slot, f32)>> = Vec::new();
    let mut used = f32::MAX;
    for (slot, w) in slots {
        if used + w > REWARD_W {
            rows.push(Vec::new());
            used = 0.0;
        }
        rows.last_mut().expect("a row").push((slot, w));
        used += w;
    }
    rows
}

/// A goal's box height: its rows of rewards and the points below, at least a box's.
fn goal_height(rw: Option<&GoalReward>) -> f32 {
    match rw {
        Some(rw) if rw.fame.is_none() => {
            let rows = reward_rows(rw).len() as f32;
            let points = if rw.points > 0 && rows > 0.0 { 18.0 } else { 0.0 };
            (10.0 + rows * REWARD_ROW + points + 4.0).max(GOAL_H)
        }
        _ => GOAL_H,
    }
}

/// A reward clicked: the Quests page at the mission it is claimed (or chosen) at.
fn open_reward(ui: &Ui, r: Rect, id: impl std::hash::Hash + std::fmt::Debug, key: &str) -> bool {
    let resp = ui.interact(r, ui.scope_id().with(id), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        crate::window::open_later(ui.ctx(), format!("Profile:quests:{key}"));
    }
    resp.hovered()
}

/// A goal's box: its rewards (a choice as a stack, all of it on hover), the points or fame below; its name on hover.
#[allow(clippy::too_many_arguments)]
fn goal_node(
    ui: &Ui,
    painter: &egui::Painter,
    p: &Palette,
    app: &App,
    icons: &mut Icons,
    r: Rect,
    k: &str,
    name: &str,
    rw: Option<&GoalReward>,
) {
    painter.rect_filled(r, 8.0, p.gold.gamma_multiply(0.16));
    painter.rect_stroke(r, 8.0, Stroke::new(2.0, p.gold), StrokeKind::Inside);
    // a click on the box (not its cross): the mission, or the fame bonus (its rewards open their own missions)
    open_mission(ui, Rect::from_min_max(r.min, pos2(r.right() - 30.0, r.bottom())), ("route-goal-open", k), Some(k));
    jtext::draw(painter, pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, "★", &text(18.0), p.gold);
    let data = app.world.data();
    let x0 = r.left() + 36.0;
    let right = r.right() - 30.0;
    let mut tip = if k.starts_with("bonus:") {
        format!("{name}: a fame bonus you track (Profile › Fame Bonuses)")
    } else {
        format!("{name}: a mission you track")
    };
    match rw {
        Some(GoalReward { fame: Some((gain, how)), .. }) => {
            jtext::draw(
                painter,
                pos2(x0, r.top() + 8.0),
                Align2::LEFT_TOP,
                &format!("+{} Fame", crate::profile::num(*gain)),
                &crate::theme::head(20.0),
                p.gold,
            );
            let sub = widgets::fit(painter, name, &text(13.0), right - x0);
            jtext::draw(painter, pos2(x0, r.bottom() - 8.0), Align2::LEFT_BOTTOM, &sub, &text(13.0), fixed::MUTED);
            tip += &format!("\n{} fame more on death (the bonus: {how})", crate::profile::num(*gain));
        }
        Some(rw) => {
            let size = REWARD;
            let rows = reward_rows(rw);
            let points_h = if rw.points > 0 && !rows.is_empty() { 18.0 } else { 0.0 };
            let content = rows.len() as f32 * REWARD_ROW + points_h;
            let mut y = r.top() + ((r.height() - content) / 2.0).max(6.0);
            for row in &rows {
                let iy = y + (REWARD_ROW - size) / 2.0;
                let mut x = x0;
                for (slot, w) in row {
                    match *slot {
                        Slot::Item(i) => {
                            let (id, n, key) = &rw.items[i];
                            let ir = Rect::from_min_size(pos2(x, iy), vec2(size, size));
                            let hovered = open_reward(ui, ir, ("route-reward-item", k, i), key);
                            if let Some(t) = icons.object(ui.ctx(), data, *id, size as u32) {
                                painter.image(t.id(), ir.expand(if hovered { 2.0 } else { 0.0 }), crate::detail::uv(), Color32::WHITE);
                            }
                            widgets::item_tip(ui, ir, data, *id, None, data.items.item(*id).map_or("", |it| it.slot_name()));
                            if *n > 1 {
                                jtext::draw(
                                    painter,
                                    pos2(ir.right() + 2.0, ir.center().y),
                                    Align2::LEFT_CENTER,
                                    &format!("x{n}"),
                                    &text(14.0),
                                    fixed::MUTED,
                                );
                            }
                        }
                        Slot::Choice(j) => {
                            let (options, key) = &rw.choices[j];
                            // a stack: the options behind the first, all of them on hover (a click: where it is chosen)
                            let ir = Rect::from_min_size(pos2(x + 10.0, iy), vec2(size, size));
                            open_reward(ui, ir, ("route-reward-choice", k, j), key);
                            for (b, (id, _)) in options.iter().enumerate().skip(1).take(2).rev() {
                                if let Some(t) = icons.object(ui.ctx(), data, *id, size as u32) {
                                    let o = 4.0 * b as f32;
                                    painter.image(t.id(), ir.translate(vec2(-o, -o)), crate::detail::uv(), Color32::from_gray(170));
                                }
                            }
                            if let Some(t) = icons.object(ui.ctx(), data, options[0].0, size as u32) {
                                painter.image(t.id(), ir, crate::detail::uv(), Color32::WHITE);
                            }
                            item_panel(ui, p, app, icons, ir, ("route-reward", k, j), options, key);
                        }
                    }
                    x += w;
                }
                y += REWARD_ROW;
            }
            if rw.points > 0 {
                let t = format!("+{} BXP", crate::profile::num(rw.points));
                let f = if rw.items.is_empty() && rw.choices.is_empty() { crate::theme::head(18.0) } else { text(13.0) };
                let at = if rw.items.is_empty() && rw.choices.is_empty() { pos2(x0, r.center().y) } else { pos2(x0, r.bottom() - 13.0) };
                jtext::draw(painter, at, Align2::LEFT_CENTER, &t, &f, p.gold);
            }
            if rw.missions.len() > 1 {
                tip += &format!("\nThe rewards of {} missions on the way: {}", rw.missions.len(), rw.missions.join(", "));
            }
        }
        None => {
            jtext::draw(
                painter,
                pos2(x0, r.center().y),
                Align2::LEFT_CENTER,
                &widgets::fit(painter, name, &text(16.0), right - x0),
                &text(16.0),
                p.ink,
            );
        }
    }
    widgets::tip(ui, Rect::from_min_max(r.min, pos2(r.left() + 34.0, r.bottom())), ("route-goal", k), &tip);
}

/// A choice of items folded open above its stack while the mouse is on the stack or the panel (or crossing the gap).
fn item_panel(
    ui: &Ui,
    p: &Palette,
    app: &App,
    icons: &mut Icons,
    ir: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    options: &[(i32, i64)],
    key: &str,
) {
    const CELL: f32 = 46.0;
    let data = app.world.data();
    let (w, h) = (options.len() as f32 * CELL + 16.0, CELL + 30.0);
    let panel = Rect::from_min_size(pos2(ir.center().x - 20.0, ir.top() - 8.0 - h), vec2(w, h));
    let hover = ui.input(|i| i.pointer.hover_pos());
    let id = ui.scope_id().with(id);
    let was_open: bool = ui.data(|m| m.get_temp(id)).unwrap_or(false);
    // only where the stack is seen: not where it is scrolled under the bars above, nor under another window
    let on_stack = hover.is_some_and(|q| ir.expand(6.0).contains(q) && visible_at(ui, q));
    let gap = Rect::from_min_max(pos2(ir.left(), panel.bottom() - 2.0), pos2(ir.right(), ir.top() + 2.0));
    let open = on_stack || (was_open && hover.is_some_and(|q| panel.contains(q) || gap.contains(q)));
    ui.data_mut(|m| m.insert_temp(id, open));
    let t = ui.ctx().animate_bool_with_time(id.with("t"), open, 0.2);
    if t <= 0.0 {
        return;
    }
    egui::Area::new(id.with("panel")).order(egui::Order::Foreground).fixed_pos(panel.min).show(ui.ctx(), |aui| {
        let (area, _) = aui.allocate_exact_size(panel.size(), Sense::hover());
        let mut painter = aui.painter().clone();
        painter.set_opacity(t);
        let ground = Color32::from_rgb(p.header.r(), p.header.g(), p.header.b());
        painter.rect(area, 6.0, ground, Stroke::new(1.0, p.gold.gamma_multiply(0.6)), StrokeKind::Inside);
        jtext::draw(
            &painter,
            pos2(area.left() + 8.0, area.top() + 6.0),
            Align2::LEFT_TOP,
            "One of these",
            &text(12.0),
            crate::quests::ONE_OF,
        );
        for (k, (item, n)) in options.iter().enumerate() {
            let cell = Rect::from_min_size(pos2(area.left() + 8.0 + k as f32 * CELL, area.top() + 22.0), vec2(CELL, CELL));
            let icon = Rect::from_center_size(cell.center(), vec2(34.0, 34.0));
            if let Some(tex) = icons.object(aui.ctx(), data, *item, 34) {
                painter.image(tex.id(), icon, crate::detail::uv(), Color32::WHITE);
            }
            if *n > 1 {
                jtext::draw(&painter, icon.right_bottom(), Align2::RIGHT_BOTTOM, &format!("x{n}"), &text(12.0), p.ink);
            }
            if t > 0.99 {
                let resp = aui.interact(icon, id.with(("cell", k)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                if resp.clicked() {
                    crate::window::open_later(aui.ctx(), format!("Profile:quests:{key}"));
                }
                widgets::item_tip(aui, icon, data, *item, None, data.items.item(*item).map_or("", |it| it.slot_name()));
            }
        }
    });
    ui.ctx().request_repaint();
}

/// An arrowhead's length and half width for a line `w` wide (it stays pointy around it).
fn head_size(w: f32) -> (f32, f32) {
    (9.0f32.max(w * 2.8), 5.0f32.max(w * 1.6))
}

// ---- the route drawn from its layout (lg-flowlayout) ----

/// The goals each bundle leads to (what it opens, the goals it brings, the bonuses and difficulties it counts for),
/// in the goals' order.
fn reach_goals(g: &Graph) -> Vec<Vec<String>> {
    fn of(g: &Graph, i: usize, memo: &mut Vec<Option<Vec<String>>>, depth: usize) -> Vec<String> {
        if let Some(r) = &memo[i] {
            return r.clone();
        }
        let mut out: Vec<String> = Vec::new();
        for (_, k) in g.to_goal.iter().chain(g.counts_for.iter()).chain(g.or_later.iter()).filter(|e| e.0 == i) {
            if !out.contains(k) {
                out.push(k.clone());
            }
        }
        if depth < 64 {
            let next: Vec<usize> =
                g.opens.iter().filter(|e| e.0 == i).map(|e| e.1).chain(g.flows.iter().filter(|e| e.0 == i).map(|e| e.1)).collect();
            for t in next {
                for k in of(g, t, memo, depth + 1) {
                    if !out.contains(&k) {
                        out.push(k);
                    }
                }
            }
        }
        out.sort_by_key(|k| g.goals.iter().position(|(x, _)| x == k).unwrap_or(usize::MAX));
        memo[i] = Some(out.clone());
        out
    }
    let mut memo = vec![None; g.nodes.len()];
    (0..g.nodes.len()).map(|i| of(g, i, &mut memo, 0)).collect()
}

/// A polyline as drawn: its corners rounded, an arc over each of its hops (on its level stretches, bulging up).
fn drawn_path(pts: &[Pos2], hops: &[Pos2], radius: f32, hop: f32) -> Vec<Pos2> {
    let n = pts.len();
    if n < 2 {
        return pts.to_vec();
    }
    // the corner radius at each point: no more than half its stretches
    let len = |a: Pos2, b: Pos2| (b - a).length();
    let r: Vec<f32> = (0..n)
        .map(|k| if k == 0 || k == n - 1 { 0.0 } else { radius.min(len(pts[k - 1], pts[k]) / 2.0).min(len(pts[k], pts[k + 1]) / 2.0) })
        .collect();
    let mut out: Vec<Pos2> = Vec::new();
    for k in 0..n - 1 {
        let (a, b) = (pts[k], pts[k + 1]);
        let d = (b - a).normalized();
        let (s, e) = (a + d * r[k], b - d * r[k + 1]);
        // the corner at a
        if k > 0 && r[k] > 0.0 {
            let din = (a - pts[k - 1]).normalized();
            let s0 = a - din * r[k];
            for i in 0..=6 {
                let t = i as f32 / 6.0;
                let u = 1.0 - t;
                out.push((s0.to_vec2() * (u * u) + a.to_vec2() * (2.0 * u * t) + s.to_vec2() * (t * t)).to_pos2());
            }
        } else {
            out.push(s);
        }
        // the hops on this stretch, in its direction
        if (a.y - b.y).abs() < 0.5 {
            let mut on: Vec<f32> = hops
                .iter()
                .filter(|h| (h.y - a.y).abs() < 0.5 && h.x > a.x.min(b.x) + hop && h.x < a.x.max(b.x) - hop)
                .map(|h| h.x)
                .collect();
            on.sort_by(|p, q| (p * d.x).total_cmp(&(q * d.x)));
            for hx in on {
                for i in 0..=10 {
                    let ang = std::f32::consts::PI * i as f32 / 10.0;
                    out.push(pos2(hx - d.x * hop * ang.cos(), a.y - hop * ang.sin()));
                }
            }
        } else if (a.x - b.x).abs() < 0.5 {
            // on an upright stretch (a dotted line giving way): the arch bulges to the right
            let mut on: Vec<f32> = hops
                .iter()
                .filter(|h| (h.x - a.x).abs() < 0.5 && h.y > a.y.min(b.y) + hop && h.y < a.y.max(b.y) - hop)
                .map(|h| h.y)
                .collect();
            on.sort_by(|p, q| (p * d.y).total_cmp(&(q * d.y)));
            for hy in on {
                for i in 0..=10 {
                    let ang = std::f32::consts::PI * i as f32 / 10.0;
                    out.push(pos2(a.x + hop * ang.sin(), hy - d.y * hop * ang.cos()));
                }
            }
        }
        out.push(e);
    }
    out.push(pts[n - 1]);
    out
}

/// The route from the new layout: the same boxes as ever, at the rectangles it gives; the lines it routes (rounded
/// corners, hops, junction dots, arrowheads). The layout is kept and made anew only when the graph or the boxes'
/// sizes change. The goal whose cross was clicked.
#[allow(clippy::too_many_arguments)]
fn flow_new(
    ui: &mut Ui,
    p: &Palette,
    app: &App,
    icons: &mut Icons,
    g: &Graph,
    pool: &[String],
    choices_value: &str,
    rewards: &std::collections::HashMap<String, GoalReward>,
    colours: &std::collections::HashMap<String, Color32>,
) -> Option<String> {
    use lg_flowlayout as fl;
    let data = app.world.data();
    let measure = ui.painter().clone();
    // the layers: one per step, two where a run is split off ahead of a difficulty; the goals last
    let levels = g.nodes.iter().map(|n| n.level).max().map_or(0, |l| l + 1);
    let mut base = vec![0u32; levels + 1];
    for l in 0..levels {
        let two = g.nodes.iter().any(|n| n.level == l && n.sub == 1);
        base[l + 1] = base[l] + if two { 2 } else { 1 };
    }
    let goal_layer = base[levels];
    let mut fg = fl::Graph::default();
    for n in &g.nodes {
        let s = bundle_size(&measure, &n.bundle);
        fg.node(&n.name, s.x as f64, s.y as f64, Some(base[n.level] + n.sub as u32));
    }
    let first_goal = g.nodes.len();
    for (k, _) in &g.goals {
        fg.node(k, GOAL_W as f64, goal_height(rewards.get(k)) as f64, Some(goal_layer));
    }
    // each edge's goal (its colour): the goal it leads to (one of several: the first both ends lead to)
    let reaches = reach_goals(g);
    let goal_of = |k: &str| g.goals.iter().position(|(x, _)| x == k);
    let first = |i: usize| reaches[i].first().and_then(|k| goal_of(k)).unwrap_or(0) as u32;
    for (a, b) in &g.opens {
        let tag = reaches[*b].iter().find(|k| reaches[*a].contains(k)).and_then(|k| goal_of(k)).map_or(first(*b), |i| i as u32);
        fg.edge(*a, *b, fl::Kind::Solid, tag);
    }
    for (a, k) in g.to_goal.iter().chain(g.counts_for.iter()) {
        if let Some(i) = goal_of(k) {
            fg.edge(*a, first_goal + i, fl::Kind::Solid, i as u32);
        }
    }
    // a later block whose runs can count for a fame bonus instead of its dungeon done now: dashed
    for (a, k) in &g.or_later {
        if let Some(i) = goal_of(k) {
            fg.edge(*a, first_goal + i, fl::Kind::Dashed, i as u32);
        }
    }
    for (a, b, _) in &g.flows {
        if !g.opens.contains(&(*a, *b)) {
            fg.edge(*a, *b, fl::Kind::Dashed, first(*b));
        }
    }
    for (a, b) in &g.could {
        fg.edge(*a, *b, fl::Kind::Dotted, first(*b));
    }
    // LG_FLOWLAYOUT_DUMP=<file>: the graph written out as a fixture (to reproduce a layout in lg-flowlayout's tests)
    if let Ok(path) = std::env::var("LG_FLOWLAYOUT_DUMP") {
        let mut t = String::new();
        for n in &fg.nodes {
            t += &format!(
                "    g.node({:?}, {:.0}.0, {:.0}.0, {:?});
",
                n.name, n.w, n.h, n.layer
            );
        }
        for e in &fg.edges {
            t += &format!(
                "    g.edge({}, {}, Kind::{:?}, {});
",
                e.from, e.to, e.kind, e.tag
            );
        }
        let _ = std::fs::write(path, t);
    }
    // the gaps between the columns wide enough that the route takes about 2/3 of the room (110 at least; steps of
    // 20 px, so a slightly resized window keeps its layout)
    let opts = {
        let layers = fg.nodes.iter().map(|n| n.layer.unwrap_or(0) as usize + 1).max().unwrap_or(1);
        let mut widest = vec![0.0f64; layers];
        for n in &fg.nodes {
            let l = n.layer.unwrap_or(0) as usize;
            widest[l] = widest[l].max(n.w);
        }
        let boxes: f64 = widest.iter().sum();
        let target = f64::from(ui.available_width()) * 2.0 / 3.0;
        let gap = ((target - boxes) / (layers.max(2) - 1) as f64 / 20.0).floor() * 20.0;
        fl::Options { layer_gap: gap.max(fl::Options::default().layer_gap), ..fl::Options::default() }
    };
    // the layout, kept while the graph, the sizes and the gaps stay the same
    let key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        opts.layer_gap.to_bits().hash(&mut h);
        for n in &fg.nodes {
            (n.w.to_bits(), n.h.to_bits(), n.layer, &n.name).hash(&mut h);
        }
        for e in &fg.edges {
            (e.from, e.to, e.kind, e.flow, e.tag).hash(&mut h);
        }
        h.finish()
    };
    // a changed route is drawn at once from a quick layout; the best one is worked out beside the window (it takes up
    // to half a second) and takes its place when done
    let id = ui.scope_id().with("route-new-layout");
    type Laid = std::sync::Arc<(fl::Layout, Vec<Vec<fl::shared::Run>>)>;
    type Done = std::sync::Arc<std::sync::Mutex<Option<(u64, Laid)>>>;
    let laid = |l: fl::Layout| -> Laid {
        // each line's runs: how many edges of its flow each stretch carries
        let runs = fl::shared::runs(&fg, &l);
        std::sync::Arc::new((l, runs))
    };
    let done: Done = ui.data_mut(|d| d.get_temp_mut_or_default::<Done>(id.with("done")).clone());
    if let Some((k, l)) = done.lock().ok().and_then(|mut s| s.take())
        && k == key
    {
        ui.data_mut(|d| d.insert_temp(id, (key, l)));
    }
    let cached: Option<(u64, Laid)> = ui.data(|d| d.get_temp(id));
    let kept = match cached {
        Some((k, l)) if k == key => l,
        // LG_LAYOUT_SYNC (set by ui-shot): the best layout at once, as a picture needs it
        _ if std::env::var_os("LG_LAYOUT_SYNC").is_some() => {
            let l = laid(fl::layout(&fg, &opts));
            ui.data_mut(|d| d.insert_temp(id, (key, l.clone())));
            l
        }
        _ => {
            let l = laid(fl::layout_quick(&fg, &opts));
            ui.data_mut(|d| d.insert_temp(id, (key, l.clone())));
            let (g2, ctx, slot) = (fg.clone(), ui.ctx().clone(), done.clone());
            std::thread::spawn(move || {
                let l = fl::layout(&g2, &opts);
                let runs = fl::shared::runs(&g2, &l);
                if let Ok(mut s) = slot.lock() {
                    *s = Some((key, std::sync::Arc::new((l, runs))));
                }
                ctx.request_repaint();
            });
            l
        }
    };
    let (layout, runs) = (&kept.0, &kept.1);
    // its bounds, and where it is drawn (pan and zoom would go here: layout coordinates to the screen)
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for r in &layout.nodes {
        (x0, y0, x1, y1) = (x0.min(r.x), y0.min(r.y), x1.max(r.right()), y1.max(r.bottom()));
    }
    for q in layout.edges.iter().flatten() {
        (x0, y0, x1, y1) = (x0.min(q.x), y0.min(q.y), x1.max(q.x), y1.max(q.y));
    }
    if x0 > x1 {
        return None;
    }
    let scale = 1.0f32;
    let (w, h) = (((x1 - x0) as f32 + 24.0) * scale, ((y1 - y0) as f32 + 12.0) * scale + 22.0);
    let (area, _) = ui.allocate_exact_size(vec2(w.max(ui.available_width()), h), Sense::hover());
    let painter = ui.painter().clone();
    let origin = pos2(area.left() + ((area.width() - w) / 2.0).max(0.0) + 12.0 * scale, area.top() + 22.0);
    let to_screen = |q: fl::Point| pos2(origin.x + (q.x - x0) as f32 * scale, origin.y + (q.y - y0) as f32 * scale);
    let rect_of = |r: fl::Rect| Rect::from_min_max(to_screen(fl::Point::new(r.x, r.y)), to_screen(fl::Point::new(r.right(), r.bottom())));
    let colour = |tag: u32| g.goals.get(tag as usize).and_then(|(k, _)| colours.get(k)).copied().unwrap_or(p.gold.gamma_multiply(0.6));
    // a reward hovered: only what leads to it stays lit, the rest greys out
    let hovered = (0..g.goals.len()).find(|&gi| ui.rect_contains_pointer(rect_of(layout.nodes[first_goal + gi])));
    // a dungeon you can do now hovered: only what it leads to stays lit (its later steps and rewards)
    let now_hovered = (0..g.nodes.len())
        .filter(|&i| base[g.nodes[i].level] + g.nodes[i].sub as u32 == 0)
        .find(|&i| ui.rect_contains_pointer(rect_of(layout.nodes[i])));
    // what it contributes to: its own lines (solid, and dashed: its runs flowing into a difficulty), then from each box
    // reached only the solid ones (opening the next, bringing a reward); a later box's dashed or dotted lines (its runs
    // counting elsewhere instead, where it could take runs from) are not the hovered dungeon's doing
    let (ahead, ahead_edges): (Vec<bool>, Vec<bool>) = {
        let mut seen = vec![false; fg.nodes.len()];
        let mut lines = vec![false; fg.edges.len()];
        if let Some(h) = now_hovered {
            let mut todo = vec![h];
            seen[h] = true;
            while let Some(v) = todo.pop() {
                for (k, e) in fg.edges.iter().enumerate().filter(|(_, e)| e.from == v) {
                    let follows = e.kind == fl::Kind::Solid || (v == h && e.kind == fl::Kind::Dashed);
                    if !follows {
                        continue;
                    }
                    lines[k] = true;
                    if !seen[e.to] {
                        seen[e.to] = true;
                        todo.push(e.to);
                    }
                }
            }
        }
        (seen, lines)
    };
    let lit_node = |v: usize| match (hovered, now_hovered) {
        (_, Some(_)) => ahead[v],
        (None, None) => true,
        (Some(gi), None) if v >= first_goal => v == first_goal + gi,
        (Some(gi), None) => reaches[v].contains(&g.goals[gi].0),
    };
    // a fame bonus hovered: its set's dungeons (the others in the boxes leading to it are darkened)
    let bonus_only: Option<Vec<String>> = hovered.filter(|_| now_hovered.is_none()).and_then(|gi| {
        let name = g.goals[gi].0.strip_prefix("bonus:")?;
        let set = lg_app::fame_bonus::SETS.iter().find(|s| s.name == name)?;
        Some(set.dungeons.iter().map(|(d, _)| lg_app::fame_bonus::plain(d)).collect())
    });
    let lit_edge = |k: usize| {
        if now_hovered.is_some() { ahead_edges[k] } else { lit_node(fg.edges[k].from) && lit_node(fg.edges[k].to) }
    };
    let grey = |c: Color32| {
        let l = ((c.r() as u32 + c.g() as u32 + c.b() as u32) / 3) as u8;
        Color32::from_rgb(l, l, l).gamma_multiply(0.3)
    };
    // the lines, under the boxes: the greyed ones first, the lit ones over them
    let mut drawn: Vec<usize> = (0..layout.edges.len()).collect();
    drawn.sort_by_key(|&k| lit_edge(k));
    for k in drawn {
        let line = &layout.edges[k];
        let e = &fg.edges[k];
        if line.len() < 2 {
            continue;
        }
        let hops: Vec<Pos2> = layout.hops.iter().filter(|hp| hp.edge == k).map(|hp| to_screen(hp.at)).collect();
        let col = if lit_edge(k) { colour(e.tag) } else { grey(colour(e.tag)) };
        // one width throughout (joined or shared stretches too)
        let width = |_carries: usize| 2.0;
        let edge_runs = runs.get(k).cloned().unwrap_or_default();
        let last_w = edge_runs.last().map_or(2.0, |r| width(r.carries));
        let pts: Vec<Pos2> = line.iter().map(|q| to_screen(*q)).collect();
        let (a, b) = (pts[pts.len() - 2], pts[pts.len() - 1]);
        let dir = (b - a).normalized();
        let (head_len, head_half) = head_size(last_w);
        for (ri, run) in edge_runs.iter().enumerate() {
            let mut body: Vec<Pos2> = run.points.iter().map(|q| to_screen(*q)).collect();
            // the line stops a little inside its arrowhead
            if ri + 1 == edge_runs.len()
                && let Some(last) = body.last_mut()
            {
                *last = b - dir * (head_len - 3.0);
            }
            let path = drawn_path(&body, &hops, 8.0, if e.kind == fl::Kind::Dotted { 8.0 } else { 6.0 });
            match e.kind {
                fl::Kind::Solid => {
                    painter.add(Shape::line(path, Stroke::new(width(run.carries), col)));
                }
                fl::Kind::Dashed => painter.extend(Shape::dashed_line(&path, Stroke::new(1.5, col), 5.0, 4.0)),
                fl::Kind::Dotted => painter.extend(Shape::dotted_line(&path, col.gamma_multiply(0.75), 6.0, 1.3)),
            }
        }
        let nrm = vec2(-dir.y, dir.x);
        let back = b - dir * head_len;
        let head = if e.kind == fl::Kind::Dotted { col.gamma_multiply(0.75) } else { col };
        painter.add(Shape::convex_polygon(vec![b, back + nrm * head_half, back - nrm * head_half], head, Stroke::NONE));
    }
    for j in &layout.junctions {
        let tag = fg.edges.iter().find(|e| e.flow == j.flow).map_or(0, |e| e.tag);
        let lit = (0..fg.edges.len()).any(|k| fg.edges[k].flow == j.flow && lit_edge(k));
        painter.circle_filled(to_screen(j.at), 3.5, if lit { colour(tag) } else { grey(colour(tag)) });
    }
    // over a greyed box: the background, see-through
    let veil = |r: Rect| painter.rect_filled(r.expand(1.0), 6.0, p.paper.gamma_multiply(0.72));
    // the boxes
    jtext::draw(&painter, pos2(origin.x, area.top()), Align2::LEFT_TOP, "NOW", &crate::theme::head(14.0), fixed::GREEN);
    let mut untrack = None;
    for (i, n) in g.nodes.iter().enumerate() {
        let only = if lit_node(i) { bonus_only.as_deref() } else { None };
        bundle_box(
            ui,
            &painter,
            p,
            data,
            icons,
            pool,
            choices_value,
            rect_of(layout.nodes[i]),
            i,
            n,
            base[n.level] + n.sub as u32 == 0,
            only,
        );
        if !lit_node(i) {
            veil(rect_of(layout.nodes[i]));
        }
    }
    for (gi, (k, name)) in g.goals.iter().enumerate() {
        let r = rect_of(layout.nodes[first_goal + gi]);
        goal_node(ui, &painter, p, app, icons, r, k, name, rewards.get(k));
        let xr = Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(16.0, 16.0));
        let resp = ui
            .interact(xr, ui.scope_id().with(("untrack-new", k.as_str())), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Stop tracking it");
        let col = if resp.hovered() { p.ink } else { fixed::MUTED };
        let (a, b) = (xr.shrink(3.0).min, xr.shrink(3.0).max);
        painter.line_segment([a, b], Stroke::new(1.5, col));
        painter.line_segment([pos2(a.x, b.y), pos2(b.x, a.y)], Stroke::new(1.5, col));
        if resp.clicked() {
            untrack = Some(k.clone());
        }
        if !lit_node(first_goal + gi) {
            veil(r);
        }
    }
    untrack
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_a_fame_bonus() {
        assert_eq!(super::parse_bonus("+7.5%, +3,000 Fame"), (7.5, 3000));
        assert_eq!(super::parse_bonus("+25%, +10,000 Fame"), (25.0, 10000));
        assert_eq!(super::parse_bonus("+2.5%, +100 Fame"), (2.5, 100));
    }
}
