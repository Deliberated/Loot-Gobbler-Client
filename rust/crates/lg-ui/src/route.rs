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
    let ran = |n: &str| app.world.dungeon_stats.data.get(n).map_or(0, |i| i.entered);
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
    let new_layout = props.get(NEW_LAYOUT_KEY) == Some("new");
    let mut switch_layout = false;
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
            // the new layout (a preview while it is worked on), or the current one
            let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
            let label = if new_layout { "Back to the current layout" } else { "New layout (preview)" };
            let bw = jtext::width(&ui.painter().clone(), &label.to_uppercase(), &widgets::small()) + 32.0;
            let br = Rect::from_min_size(pos2(row.right() - bw, row.top()), vec2(bw, 26.0));
            switch_layout = crate::inventory::button(ui, p, br, label, false, "route-layout-switch");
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
                untrack = if new_layout {
                    flow_new(ui, p, app, icons, &graph, &pool, picks_value, &rewards, &colours)
                } else {
                    flow(ui, p, app, icons, &graph, &pool, picks_value, &rewards, &colours)
                };
            });
        })],
    );
    if switch_layout {
        asks.push(crate::window::Ask::Set(NEW_LAYOUT_KEY.into(), if new_layout { String::new() } else { "new".into() }));
    }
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

/// A box of the drawing: a bundle, a goal (its key), or a line passing through a column.
#[derive(Clone)]
enum Item {
    Bundle(usize),
    Goal(String),
    Pass,
}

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
    if let Some(t) = crate::fame_bonuses::portal_id(data, name).and_then(|id| icons.object(ui.ctx(), data, id, size as u32)) {
        painter.image(t.id(), Rect::from_center_size(c, vec2(size, size) * crate::icons::portal_scale(name)), crate::detail::uv(), tint);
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
) {
    let edge = if now { p.gold } else { p.line };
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
                portal_at(ui, painter, data, icons, d, c, PORTAL, Color32::WHITE);
                jtext::draw(painter, pos2(c.x, c.y + PORTAL / 2.0 + 13.0), Align2::CENTER_CENTER, &format!("×{runs}"), &runs_f, p.gold);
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
                let tint = if taken || resp.hovered() { Color32::WHITE } else { Color32::from_gray(115) };
                if picked.contains(d) {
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

/// The route: bundles from the left (all that can be done now in the first column), lines to what they open, the
/// goals' rewards at the right; dashed lines where runs count elsewhere too. The goal whose cross was clicked.
#[allow(clippy::too_many_arguments)]
fn flow(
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
    let data = app.world.data();
    let measure = ui.painter().clone();
    // the goals each bundle leads to (what it opens, the goals it brings, the bonuses and difficulties it counts for)
    let mut reach: Vec<Option<Vec<String>>> = vec![None; g.nodes.len()];
    fn goals_of(g: &Graph, i: usize, reach: &mut Vec<Option<Vec<String>>>, depth: usize) -> Vec<String> {
        if let Some(r) = &reach[i] {
            return r.clone();
        }
        let mut out: Vec<String> = Vec::new();
        let add = |k: &String, out: &mut Vec<String>| {
            if !out.contains(k) {
                out.push(k.clone());
            }
        };
        for (_, k) in g.to_goal.iter().filter(|e| e.0 == i) {
            add(k, &mut out);
        }
        for (_, k) in g.counts_for.iter().chain(g.or_later.iter()).filter(|e| e.0 == i) {
            add(k, &mut out);
        }
        if depth < 64 {
            let next: Vec<usize> =
                g.opens.iter().filter(|e| e.0 == i).map(|e| e.1).chain(g.flows.iter().filter(|e| e.0 == i).map(|e| e.1)).collect();
            for t in next {
                for k in goals_of(g, t, reach, depth + 1) {
                    add(&k, &mut out);
                }
            }
        }
        // in the goals' order
        out.sort_by_key(|k| g.goals.iter().position(|(x, _)| x == k).unwrap_or(usize::MAX));
        reach[i] = Some(out.clone());
        out
    }
    let reaches: Vec<Vec<String>> = (0..g.nodes.len()).map(|i| goals_of(g, i, &mut reach, 0)).collect();
    let gold_line = p.gold.gamma_multiply(0.6);
    let colour_of_goal = |k: &str| colours.get(k).copied().unwrap_or(gold_line);
    // a bundle's colour: the first goal it leads to (one of several: the first)
    let node_colour = |i: usize| reaches[i].first().map_or(gold_line, |k| colour_of_goal(k));
    // the columns: one per step, two where a run is split off ahead of a difficulty; the goals last
    let levels = g.nodes.iter().map(|n| n.level).max().map_or(0, |l| l + 1);
    let mut base = vec![0usize; levels + 1];
    for l in 0..levels {
        let two = g.nodes.iter().any(|n| n.level == l && n.sub == 1);
        base[l + 1] = base[l] + if two { 2 } else { 1 };
    }
    let goal_col = base[levels];
    let cols = goal_col + 1;
    let mut items: Vec<Item> = Vec::new();
    let mut col_of: Vec<usize> = Vec::new();
    let mut size: Vec<egui::Vec2> = Vec::new();
    let mut ids: Vec<Vec<usize>> = vec![Vec::new(); cols];
    let mut node_item = vec![0usize; g.nodes.len()];
    for (i, n) in g.nodes.iter().enumerate() {
        node_item[i] = items.len();
        ids[base[n.level] + n.sub].push(items.len());
        col_of.push(base[n.level] + n.sub);
        size.push(bundle_size(&measure, &n.bundle));
        items.push(Item::Bundle(i));
    }
    let mut goal_item: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    for (k, _) in &g.goals {
        goal_item.insert(k.as_str(), items.len());
        ids[goal_col].push(items.len());
        col_of.push(goal_col);
        size.push(vec2(GOAL_W, goal_height(rewards.get(k))));
        items.push(Item::Goal(k.clone()));
    }
    // the solid lines (passing columns through gaps of their own)
    let mut edges: Vec<(usize, usize)> = g.opens.iter().map(|(a, b)| (node_item[*a], node_item[*b])).collect();
    edges.extend(g.to_goal.iter().filter_map(|(a, k)| goal_item.get(k.as_str()).map(|t| (node_item[*a], *t))));
    // a block a fame bonus needs too: a line of its own into the bonus
    edges.extend(g.counts_for.iter().chain(g.or_later.iter()).filter_map(|(a, k)| goal_item.get(k.as_str()).map(|t| (node_item[*a], *t))));
    // lines to the same box share their way through the columns between: they merge as early as they can
    let mut passes: std::collections::HashMap<(usize, usize), usize> = std::collections::HashMap::new();
    let mut segs: Vec<(usize, usize)> = Vec::new();
    let mut seg_col: std::collections::HashMap<(usize, usize), Color32> = std::collections::HashMap::new();
    let mut seg_n: std::collections::HashMap<(usize, usize), usize> = std::collections::HashMap::new();
    for (a, b) in edges {
        let colour = match &items[b] {
            Item::Goal(k) => colour_of_goal(k),
            Item::Bundle(tb) => {
                let from: &[String] = match &items[a] {
                    Item::Bundle(ta) => &reaches[*ta],
                    _ => &[],
                };
                reaches[*tb].iter().find(|k| from.contains(k)).or(reaches[*tb].first()).map_or(gold_line, |k| colour_of_goal(k))
            }
            Item::Pass => gold_line,
        };
        let mut prev = a;
        let mut step = |prev: usize, d: usize, segs: &mut Vec<(usize, usize)>| {
            if !segs.contains(&(prev, d)) {
                segs.push((prev, d));
            }
            seg_col.entry((prev, d)).or_insert(colour);
            *seg_n.entry((prev, d)).or_insert(0) += 1;
        };
        #[allow(clippy::needless_range_loop)]
        for cc in col_of[a] + 1..col_of[b] {
            let d = *passes.entry((b, cc)).or_insert_with(|| {
                items.push(Item::Pass);
                col_of.push(cc);
                size.push(vec2(0.0, 12.0));
                ids[cc].push(items.len() - 1);
                items.len() - 1
            });
            step(prev, d, &mut segs);
            prev = d;
        }
        step(prev, b, &mut segs);
    }
    // the places: each box level with those it follows, pushed apart where they would overlap
    let n = items.len();
    let mut cy = vec![0.0f32; n];
    for list in ids.iter_mut() {
        let want = |i: usize| {
            let ps: Vec<f32> = segs.iter().filter(|s| s.1 == i).map(|s| cy[s.0]).collect();
            (!ps.is_empty()).then(|| ps.iter().sum::<f32>() / ps.len() as f32)
        };
        let mut sorted: Vec<(usize, Option<f32>)> = list.iter().map(|&i| (i, want(i))).collect();
        sorted.sort_by(|a, b| a.1.unwrap_or(f32::MAX).total_cmp(&b.1.unwrap_or(f32::MAX)));
        let mut bottom: Option<f32> = None;
        for (i, w) in &sorted {
            let h = size[*i].y;
            let below = bottom.map(|b| b + 14.0);
            let top = match (w, below) {
                (Some(w), Some(b)) => (w - h / 2.0).max(b),
                (Some(w), None) => w - h / 2.0,
                (None, Some(b)) => b,
                (None, None) => 0.0,
            };
            cy[*i] = top + h / 2.0;
            bottom = Some(top + h);
        }
        let off: Vec<f32> = sorted.iter().filter_map(|(i, w)| w.map(|w| w - cy[*i])).collect();
        if !off.is_empty() {
            let shift = off.iter().sum::<f32>() / off.len() as f32;
            for (i, _) in &sorted {
                cy[*i] += shift;
            }
        }
        *list = sorted.into_iter().map(|(i, _)| i).collect();
    }
    // a line passing a column keeps the height it comes at where that is free there (fewer bends)
    for col in &ids {
        for &i in col {
            if !matches!(items[i], Item::Pass) {
                continue;
            }
            // (the height lines leave a box at: a one-of-several's below its label)
            let leaves = |u: usize| {
                cy[u]
                    + match &items[u] {
                        Item::Bundle(b) if matches!(g.nodes[*b].bundle, Bundle::OneOf { .. }) => LABEL_H / 2.0,
                        _ => 0.0,
                    }
            };
            let from: Vec<f32> = segs.iter().filter(|s| s.1 == i).map(|s| leaves(s.0)).collect();
            if from.is_empty() {
                continue;
            }
            let want = from.iter().sum::<f32>() / from.len() as f32;
            let clear = |y: f32| {
                col.iter().all(|&o| {
                    o == i
                        || if matches!(items[o], Item::Pass) {
                            (cy[o] - y).abs() > 20.0
                        } else {
                            (cy[o] - y).abs() > size[o].y / 2.0 + 16.0
                        }
                })
            };
            // the height it comes at, else one clearly apart from it (a real turn, not a little jog)
            let at = [0.0, 22.0, -22.0, 44.0, -44.0, 66.0, -66.0, 88.0, -88.0].iter().map(|o| want + o).find(|y| clear(*y));
            if let Some(y) = at {
                cy[i] = y;
            }
        }
    }
    // the rewards spread over the same height as the beginning (the first column)
    let (f_lo, f_hi) =
        ids[0].iter().fold((f32::MAX, f32::MIN), |(l, h), &i| (l.min(cy[i] - size[i].y / 2.0), h.max(cy[i] + size[i].y / 2.0)));
    {
        let mut gs: Vec<usize> = ids[goal_col].iter().copied().filter(|&i| matches!(items[i], Item::Goal(_))).collect();
        gs.sort_by(|a, b| cy[*a].total_cmp(&cy[*b]));
        let sum: f32 = gs.iter().map(|&i| size[i].y).sum();
        if gs.len() > 1 && f_hi - f_lo > sum + 14.0 * (gs.len() - 1) as f32 {
            let space = (f_hi - f_lo - sum) / (gs.len() - 1) as f32;
            let mut y = f_lo;
            for &i in &gs {
                cy[i] = y + size[i].y / 2.0;
                y += size[i].y + space;
            }
        }
    }
    let lo = (0..n).map(|i| cy[i] - size[i].y / 2.0).fold(f32::MAX, f32::min);
    let hi = (0..n).map(|i| cy[i] + size[i].y / 2.0).fold(f32::MIN, f32::max);
    let tallest = (hi - lo).max(TRAY_H);
    // the columns' widths: their widest box
    let col_w: Vec<f32> = (0..cols).map(|c| ids[c].iter().map(|&i| size[i].x).fold(40.0, f32::max)).collect();
    // where a line leaves a box and enters one (a one-of-several below its label), before placing
    let mid_of = |i: usize| {
        cy[i]
            + match &items[i] {
                Item::Bundle(b) if matches!(g.nodes[*b].bundle, Bundle::OneOf { .. }) => LABEL_H / 2.0,
                _ => 0.0,
            }
    };
    // the upright stretches in each gap, each its own lane: the solid lines' (one per box they turn to, lines to the
    // same box meeting there; the higher box further left), the dashed and dotted lines' (near the side they leave
    // or enter)
    let gaps = cols.saturating_sub(1);
    // boxes leading to the very same boxes (two or more each way): their lines join one shared upright stretch in the
    // gap first and split to the boxes from there (no crossing of each other's)
    let mut buses: Vec<(usize, Vec<usize>, Vec<usize>)> = Vec::new();
    for c in 0..gaps {
        // each box's targets; the boxes sharing two or more of them the most (boxes × targets) first
        let mut us: Vec<usize> = segs.iter().filter(|s| col_of[s.0] == c).map(|s| s.0).collect();
        us.sort_unstable();
        us.dedup();
        let mut left: Vec<(usize, Vec<usize>)> = us
            .into_iter()
            .map(|u| {
                let mut vs: Vec<usize> = segs.iter().filter(|s| s.0 == u).map(|s| s.1).collect();
                vs.sort_unstable();
                (u, vs)
            })
            .collect();
        for _ in 0..4 {
            let mut best: Option<(Vec<usize>, Vec<usize>)> = None;
            for i in 0..left.len() {
                for j in i + 1..left.len() {
                    let common: Vec<usize> = left[i].1.iter().copied().filter(|v| left[j].1.contains(v)).collect();
                    if common.len() < 2 {
                        continue;
                    }
                    let from: Vec<usize> = left.iter().filter(|(_, vs)| common.iter().all(|v| vs.contains(v))).map(|(u, _)| *u).collect();
                    if best.as_ref().is_none_or(|(f, t)| from.len() * common.len() > f.len() * t.len()) {
                        best = Some((from, common));
                    }
                }
            }
            let Some((from, common)) = best else { break };
            for (u, vs) in left.iter_mut() {
                if from.contains(u) {
                    vs.retain(|v| !common.contains(v));
                }
            }
            buses.push((c, from, common));
        }
    }
    let on_bus = |u: usize, v: usize| buses.iter().any(|(_, from, to)| from.contains(&u) && to.contains(&v));
    let mut solid_v: Vec<Vec<usize>> = vec![Vec::new(); gaps];
    for (c, list) in solid_v.iter_mut().enumerate() {
        let mut vs: Vec<usize> =
            segs.iter().filter(|s| col_of[s.0] == c && !on_bus(s.0, s.1) && (mid_of(s.0) - mid_of(s.1)).abs() > 1.0).map(|s| s.1).collect();
        vs.sort_by(|a, b| mid_of(*a).total_cmp(&mid_of(*b)));
        vs.dedup();
        // the order of the turns crossing the fewest: each lane's lines come in level at their heights, turn up or
        // down there, and go on level at the box's height
        let froms: Vec<Vec<f32>> = vs
            .iter()
            .map(|v| segs.iter().filter(|s| col_of[s.0] == c && s.1 == *v && !on_bus(s.0, s.1)).map(|s| mid_of(s.0)).collect())
            .collect();
        let tos: Vec<f32> = vs.iter().map(|v| mid_of(*v)).collect();
        let cost = |order: &[usize]| -> usize {
            let mut k = 0;
            for (pi, &i) in order.iter().enumerate() {
                for &j in &order[pi + 1..] {
                    // i turns left of j: j's lines coming in cross i's upright stretch; i's line going on crosses j's
                    for &si in &froms[i] {
                        let (lo, hi) = (si.min(tos[i]), si.max(tos[i]));
                        k += froms[j].iter().filter(|sj| **sj > lo + 1.0 && **sj < hi - 1.0).count();
                    }
                    for &sj in &froms[j] {
                        let (lo, hi) = (sj.min(tos[j]), sj.max(tos[j]));
                        if tos[i] > lo + 1.0 && tos[i] < hi - 1.0 {
                            k += 1;
                        }
                    }
                }
            }
            k
        };
        let n_v = vs.len();
        if (2..=7).contains(&n_v) {
            let mut best: Vec<usize> = (0..n_v).collect();
            let mut best_cost = cost(&best);
            let mut perm: Vec<usize> = (0..n_v).collect();
            // every order (Heap's way), the first crossing the fewest kept
            let mut cnt = vec![0usize; n_v];
            let mut i = 0;
            while i < n_v {
                if cnt[i] < i {
                    if i % 2 == 0 {
                        perm.swap(0, i);
                    } else {
                        perm.swap(cnt[i], i);
                    }
                    let c2 = cost(&perm);
                    if c2 < best_cost {
                        best_cost = c2;
                        best = perm.clone();
                    }
                    cnt[i] += 1;
                    i = 0;
                } else {
                    cnt[i] = 0;
                    i += 1;
                }
            }
            vs = best.into_iter().map(|k| vs[k]).collect();
        }
        *list = vs;
    }
    let links: Vec<(usize, usize, u8)> = g
        .flows
        .iter()
        .filter(|(a, b, _)| !g.opens.contains(&(*a, *b)))
        .map(|(a, b, _)| (*a, *b, 1u8))
        .chain(g.could.iter().map(|(a, b)| (*a, *b, 2u8)))
        .collect();
    // (links of one style share their way: those leaving one box one lane, those into one box one lane; a lane is
    // (bundle, style, which end))
    let mut near_left: Vec<Vec<(usize, u8, u8)>> = vec![Vec::new(); gaps];
    let mut near_right: Vec<Vec<(usize, u8, u8)>> = vec![Vec::new(); gaps];
    let add = |list: &mut Vec<(usize, u8, u8)>, key: (usize, u8, u8)| {
        if !list.contains(&key) {
            list.push(key);
        }
    };
    for (a, b, style) in &links {
        let (ca, cb) = (col_of[node_item[*a]], col_of[node_item[*b]]);
        if ca >= gaps {
            continue;
        }
        if ca == cb {
            add(&mut near_left[ca], (*b, *style, 2));
        } else if ca < cb {
            add(&mut near_left[ca], (*a, *style, 0));
            if cb > ca + 1 {
                add(&mut near_right[cb - 1], (*b, *style, 1));
            }
        } else {
            if ca >= 1 {
                add(&mut near_right[ca - 1], (*a, *style, 0));
            }
            add(&mut near_left[cb], (*b, *style, 1));
        }
    }
    // a gap as wide as its lanes need (at least the usual)
    let n_bus = |c: usize| buses.iter().filter(|b| b.0 == c).count();
    let gap_w: Vec<f32> = (0..gaps)
        .map(|c| 110.0f32.max((near_left[c].len() + n_bus(c) + solid_v[c].len() + near_right[c].len() + 1) as f32 * 16.0))
        .collect();
    let w = col_w.iter().sum::<f32>() + gap_w.iter().sum::<f32>();
    let top_h = 22.0;
    let (area, _) = ui.allocate_exact_size(vec2(w.max(ui.available_width()), top_h + tallest + 16.0), Sense::hover());
    let painter = ui.painter().clone();
    let left = area.left() + ((area.width() - w) / 2.0).max(0.0);
    let mut col_x = vec![left; cols];
    for c in 1..cols {
        col_x[c] = col_x[c - 1] + col_w[c - 1] + gap_w[c - 1];
    }
    // each lane's x: the gap's lanes spread evenly, left to right
    let mut lane: std::collections::HashMap<(usize, usize), f32> = std::collections::HashMap::new();
    let mut link_x: std::collections::HashMap<(usize, u8, u8), f32> = std::collections::HashMap::new();
    let mut bus_x: std::collections::HashMap<usize, f32> = std::collections::HashMap::new();
    for c in 0..gaps {
        let x0 = col_x[c] + col_w[c];
        let m = near_left[c].len() + n_bus(c) + solid_v[c].len() + near_right[c].len();
        let at = |i: usize| x0 + (i + 1) as f32 * gap_w[c] / (m + 1) as f32;
        let mut i = 0;
        for k in &near_left[c] {
            link_x.insert(*k, at(i));
            i += 1;
        }
        // (a shared stretch first: lines join it right after leaving)
        for (bi, b) in buses.iter().enumerate() {
            if b.0 == c {
                bus_x.insert(bi, at(i));
                i += 1;
            }
        }
        for v in &solid_v[c] {
            lane.insert((c, *v), at(i));
            i += 1;
        }
        for k in &near_right[c] {
            link_x.insert(*k, at(i));
            i += 1;
        }
    }
    let y0 = area.top() + top_h - lo;
    let rects: Vec<Rect> = (0..n)
        .map(|i| {
            let c = col_of[i];
            // a pass spans its column; a box starts at its column's left
            let wdt = if matches!(items[i], Item::Pass) { col_w[c] } else { size[i].x };
            Rect::from_min_size(pos2(col_x[c], y0 + cy[i] - size[i].y / 2.0), vec2(wdt, size[i].y))
        })
        .collect();
    let mid_y = |i: usize| y0 + mid_of(i);
    let is_pass = |i: usize| matches!(items[i], Item::Pass);
    let line = gold_line;
    let seg = |a: usize, b: usize| seg_col.get(&(a, b)).copied().unwrap_or(line);
    let width = |n: usize| (2.0 + (n as f32 - 1.0) * 0.9).min(5.0);
    // the colour a line leaving a box comes from (that of the lines arriving there): it fades from it into its own
    let came = |u: usize| match &items[u] {
        Item::Bundle(b) => Some(node_colour(*b)),
        Item::Pass => segs.iter().find(|s| s.1 == u).map(|s| seg(s.0, s.1)),
        Item::Goal(_) => None,
    };
    let mut lines: Vec<RouteLine> = Vec::new();
    // into each box: how many lines arrive (the last stretch and the arrowhead as wide as they are together)
    let mut arriving: std::collections::HashMap<usize, (usize, Color32, f32, f32)> = std::collections::HashMap::new();
    for &(u, v) in &segs {
        if on_bus(u, v) {
            continue;
        }
        let n_uv = seg_n.get(&(u, v)).copied().unwrap_or(1);
        let a = pos2(rects[u].right(), mid_y(u));
        // one line into a box nearly at its height goes in at its own (no little jog)
        let alone = !is_pass(v) && segs.iter().filter(|s| s.1 == v).count() == 1;
        let yv = if alone && (a.y - mid_y(v)).abs() < 12.0 { a.y } else { mid_y(v) };
        let turn = lane.get(&(col_of[u], v)).copied().unwrap_or(rects[v].left() - 20.0);
        let b = if is_pass(v) { pos2(rects[v].left(), yv) } else { pos2(rects[v].left() - 3.0, yv) };
        let mut pts =
            if (a.y - yv).abs() <= 1.0 { vec![a, pos2(b.x, a.y)] } else { rounded(&[a, pos2(turn, a.y), pos2(turn, yv), b], 10.0) };
        if is_pass(v) {
            pts.push(pos2(rects[v].right(), yv));
        } else {
            let e = arriving.entry(v).or_insert((0, seg(u, v), turn, yv));
            e.0 += n_uv;
            e.2 = e.2.max(turn);
        }
        let colour = seg(u, v);
        let from = came(u).filter(|c| *c != colour);
        lines.push(RouteLine { pts, colour, width: width(n_uv), style: 0, from });
    }
    // the shared stretches: the lines in (in the colour they come with) join it at the middle of their heights, the
    // lines out leave it at their boxes' heights (keeping that colour until they turn off, then fading into their own)
    for (bi, (_, from, to)) in buses.iter().enumerate() {
        let x = bus_x.get(&bi).copied().unwrap_or(0.0);
        let join = from.iter().map(|&u| mid_y(u)).sum::<f32>() / from.len() as f32;
        let bus_colour = came(from[0]).unwrap_or_else(|| seg(from[0], to[0]));
        for &u in from {
            let a = pos2(rects[u].right(), mid_y(u));
            let n_u: usize = to.iter().map(|&v| seg_n.get(&(u, v)).copied().unwrap_or(1)).sum();
            let pts = if (a.y - join).abs() <= 1.0 { vec![a, pos2(x, a.y)] } else { rounded(&[a, pos2(x, a.y), pos2(x, join)], 10.0) };
            lines.push(RouteLine { pts, colour: bus_colour, width: width(n_u), style: 0, from: None });
        }
        for &v in to {
            let yv = mid_y(v);
            let n_v: usize = from.iter().map(|&u| seg_n.get(&(u, v)).copied().unwrap_or(1)).sum();
            let b = if is_pass(v) { pos2(rects[v].left(), yv) } else { pos2(rects[v].left() - 3.0, yv) };
            let mut pts = if (join - yv).abs() <= 1.0 { vec![pos2(x, join), b] } else { rounded(&[pos2(x, join), pos2(x, yv), b], 10.0) };
            if is_pass(v) {
                pts.push(pos2(rects[v].right(), yv));
            } else {
                let e = arriving.entry(v).or_insert((0, seg(from[0], v), x, yv));
                e.0 += n_v;
                e.2 = e.2.max(x);
            }
            let colour = seg(from[0], v);
            lines.push(RouteLine { pts, colour, width: width(n_v), style: 0, from: Some(bus_colour).filter(|c| *c != colour) });
        }
    }
    // the last stretch into a box several lines arrive at: as wide as they are together; every arrowhead sized to its
    // line, the lines stopping a little inside it
    let mut heads: Vec<(Pos2, Color32, f32, bool)> = Vec::new();
    let mut caps: Vec<(Pos2, f32, Color32)> = Vec::new();
    for (&v, &(n_in, colour, turn, yv)) in &arriving {
        let tip = pos2(rects[v].left() - 3.0, yv);
        let w = width(n_in);
        if n_in > 1 {
            // from where they have merged (past the turn's rounded corner, so it stays round), starting round
            let start = pos2((turn + 10.0).min(tip.x - 12.0), tip.y);
            lines.push(RouteLine { pts: vec![start, tip], colour, width: w, style: 0, from: None });
            caps.push((start, w, colour));
        }
        heads.push((tip, colour, w, false));
    }
    // a line into a box stops a little inside its arrowhead
    for l in lines.iter_mut().filter(|l| l.style == 0) {
        if let Some(last) = l.pts.last_mut()
            && let Some(h) = heads.iter().find(|h| (h.0 - *last).length() < 1.0)
        {
            last.x = h.0.x - head_size(h.2).0 + 3.0;
        }
    }
    // the free heights across columns: none of their boxes there, and clear of the solid lines passing
    let free_ys = |from_col: usize, to_col: usize, also: &[f32]| -> Vec<f32> {
        let boxes: Vec<Rect> = (0..n)
            .filter(|&i| col_of[i] > from_col && col_of[i] < to_col)
            .map(|i| if is_pass(i) { rects[i].expand2(vec2(0.0, 16.0)) } else { rects[i].expand(12.0) })
            .collect();
        let clear = |y: f32| !boxes.iter().any(|r| y >= r.top() && y <= r.bottom());
        let mut out: Vec<f32> =
            also.iter().copied().chain(boxes.iter().flat_map(|r| [r.top() - 1.0, r.bottom() + 1.0])).filter(|y| clear(*y)).collect();
        out.dedup_by(|a, b| (*a - *b).abs() < 1.0);
        out
    };
    // how often a line would cross those drawn so far
    let crossings = |pts: &[Pos2], lines: &[RouteLine]| -> usize {
        let mut k = 0;
        for s in pts.windows(2) {
            for l in lines {
                for o in l.pts.windows(2) {
                    if crossing(s[0], s[1], o[0], o[1]).is_some() {
                        k += 1;
                    }
                }
            }
        }
        k
    };
    // dashed (runs flowing into a difficulty) and dotted (where it could take runs from): straight, 90° corners, each
    // upright stretch in a lane of its own; within one column out to its right side and back in. A line running
    // along columns takes the free height it crosses the fewest lines at (then the nearest), and those into one box
    // (of one style) share it
    let mut shared_y: std::collections::HashMap<(usize, u8), f32> = std::collections::HashMap::new();
    for (a, b, style) in links.iter() {
        let style = *style;
        let colour = if style == 1 { node_colour(*b) } else { node_colour(*b).gamma_multiply(0.75) };
        let (ia, ib) = (node_item[*a], node_item[*b]);
        let (ra, rb) = (rects[ia], rects[ib]);
        let (ca, cb) = (col_of[ia], col_of[ib]);
        let ya = ra.center().y + if style == 1 { 8.0 } else { 14.0 };
        let yb = rb.top() + rb.height() * if style == 1 { 0.3 } else { 0.75 };
        let w = 1.5;
        let x0 = link_x.get(&(if ca == cb { *b } else { *a }, style, if ca == cb { 2 } else { 0 })).copied();
        let x1 = link_x.get(&(*b, style, 1)).copied();
        let (wp, tip, left_head) = if ca == cb {
            let x = x0.unwrap_or(col_x[ca] + col_w[ca] + 16.0);
            let tip = pos2(rb.right() + 3.0, yb);
            (vec![pos2(ra.right(), ya), pos2(x, ya), pos2(x, yb), pos2(tip.x + head_size(w).0 - 3.0, yb)], tip, true)
        } else if ca < cb {
            let tip = pos2(rb.left() - 3.0, yb);
            let xa = x0.unwrap_or(col_x[ca] + col_w[ca] + 20.0);
            let end = pos2(tip.x - head_size(w).0 + 3.0, yb);
            if cb == ca + 1 {
                // the turn where it crosses the fewest lines (then the nearest its lane), clear of the other upright
                // stretches there
                let (g0, g1) = (col_x[ca] + col_w[ca] + 8.0, end.x - 12.0);
                let uprights: Vec<f32> = lane
                    .iter()
                    .filter(|((c, _), _)| *c == ca)
                    .map(|(_, x)| *x)
                    .chain(bus_x.values().copied())
                    .chain(link_x.values().copied())
                    .filter(|x| (*x - xa).abs() > 0.5)
                    .collect();
                let mut xs: Vec<f32> = vec![xa];
                let mut x = g0;
                while x <= g1 {
                    if uprights.iter().all(|u| (u - x).abs() > 6.0) {
                        xs.push(x);
                    }
                    x += 6.0;
                }
                let way = |x: f32| vec![pos2(ra.right(), ya), pos2(x, ya), pos2(x, yb), end];
                let x = xs
                    .into_iter()
                    .min_by(|p, q| {
                        let cost = |x: f32| crossings(&rounded(&way(x), 8.0), &lines) as f32 * 1000.0 + (x - xa).abs();
                        cost(*p).total_cmp(&cost(*q))
                    })
                    .unwrap_or(xa);
                (way(x), tip, false)
            } else {
                let xb = x1.unwrap_or(col_x[cb] - 20.0);
                let way = |yc: f32| vec![pos2(ra.right(), ya), pos2(xa, ya), pos2(xa, yc), pos2(xb, yc), pos2(xb, yb), end];
                let yc = match shared_y.get(&(*b, style)) {
                    Some(y) => *y,
                    None => {
                        let best = free_ys(ca, cb, &[yb, ya])
                            .into_iter()
                            .min_by(|p, q| {
                                let cost = |y: f32| crossings(&rounded(&way(y), 8.0), &lines) as f32 * 1000.0 + (y - yb).abs();
                                cost(*p).total_cmp(&cost(*q))
                            })
                            .unwrap_or(yb);
                        shared_y.insert((*b, style), best);
                        best
                    }
                };
                (way(yc), tip, false)
            }
        } else {
            // back to an earlier column: out of its left, along a free height, into the box's right
            let tip = pos2(rb.right() + 3.0, yb);
            let xa = x0.unwrap_or(col_x[ca] - 20.0);
            let xb = x1.unwrap_or(col_x[cb] + col_w[cb] + 20.0);
            let end = pos2(tip.x + head_size(w).0 - 3.0, yb);
            let way = |yc: f32| vec![pos2(ra.left(), ya), pos2(xa, ya), pos2(xa, yc), pos2(xb, yc), pos2(xb, yb), end];
            let yc = free_ys(cb, ca, &[yb, ya])
                .into_iter()
                .min_by(|p, q| {
                    let cost = |y: f32| crossings(&rounded(&way(y), 8.0), &lines) as f32 * 1000.0 + (y - yb).abs();
                    cost(*p).total_cmp(&cost(*q))
                })
                .unwrap_or(yb);
            (way(yc), tip, true)
        };
        lines.push(RouteLine { pts: rounded(&wp, 8.0), colour, width: w, style, from: None });
        heads.push((tip, colour, w, left_head));
    }
    draw_lines(&painter, &lines);
    for (at, w, colour) in caps {
        painter.circle_filled(at, w / 2.0, colour);
    }
    for (tip, colour, w, left) in heads {
        arrow_w(&painter, tip, colour, w, left);
    }
    // the boxes
    jtext::draw(&painter, pos2(left, area.top()), Align2::LEFT_TOP, "NOW", &crate::theme::head(14.0), fixed::GREEN);
    let mut untrack = None;
    for i in 0..n {
        let r = rects[i];
        match &items[i] {
            Item::Pass => {}
            Item::Bundle(b) => {
                let node = &g.nodes[*b];
                bundle_box(ui, &painter, p, data, icons, pool, choices_value, r, *b, node, col_of[i] == 0);
            }
            Item::Goal(k) => {
                let name = g.names.get(k).map_or(k.as_str(), String::as_str);
                goal_node(ui, &painter, p, app, icons, r, k, name, rewards.get(k));
                let xr = Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(16.0, 16.0));
                let resp = ui
                    .interact(xr, ui.scope_id().with(("untrack", k.as_str())), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Stop tracking it");
                let col = if resp.hovered() { p.ink } else { fixed::MUTED };
                let (a, b) = (xr.shrink(3.0).min, xr.shrink(3.0).max);
                painter.line_segment([a, b], Stroke::new(1.5, col));
                painter.line_segment([pos2(a.x, b.y), pos2(b.x, a.y)], Stroke::new(1.5, col));
                if resp.clicked() {
                    untrack = Some(k.clone());
                }
            }
        }
    }
    untrack
}

/// A dungeon in a stack's panel: its name, what shows under it (its difficulty), whether it is the one taken.
struct Entry {
    name: String,
    note: String,
    taken: bool,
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
    let on_stack = hover.is_some_and(|q| ir.expand(6.0).contains(q));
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
            if let Some(tex) =
                crate::fame_bonuses::portal_id(data, &en.name).and_then(|pid| icons.object(aui.ctx(), data, pid, ICON as u32))
            {
                let size = ICON * (0.6 + 0.4 * e) * mag * crate::icons::portal_scale(&en.name);
                painter.image(tex.id(), Rect::from_center_size(icon_c, vec2(size, size)), crate::detail::uv(), Color32::WHITE);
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
    let on_stack = hover.is_some_and(|q| ir.expand(6.0).contains(q));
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

/// A line of the route: its points, colour, width, and style (0 solid: opens or brings; 1 dashed: runs flowing in;
/// 2 dotted: runs it could take).
struct RouteLine {
    pts: Vec<Pos2>,
    colour: Color32,
    width: f32,
    style: u8,
    /// The colour it fades from over its first stretch (that of the lines it comes from), if another.
    from: Option<Color32>,
}

/// A line through waypoints joined straight (each step level or upright), its corners rounded (90°).
fn rounded(wp: &[Pos2], r: f32) -> Vec<Pos2> {
    let mut clean: Vec<Pos2> = Vec::new();
    for p in wp {
        if clean.last().is_none_or(|q| (*q - *p).length() > 0.5) {
            clean.push(*p);
        }
    }
    let mut k = 1;
    while k + 1 < clean.len() {
        let (a, p, b) = (clean[k - 1], clean[k], clean[k + 1]);
        let cross = (p - a).x * (b - p).y - (p - a).y * (b - p).x;
        if cross.abs() < 0.5 {
            clean.remove(k);
        } else {
            k += 1;
        }
    }
    let wp = &clean[..];
    if wp.len() < 3 {
        return wp.to_vec();
    }
    let mut out = vec![wp[0]];
    for k in 1..wp.len() - 1 {
        let (p, a, b) = (wp[k], wp[k - 1], wp[k + 1]);
        let (din, dout) = ((p - a), (b - p));
        let rr = r.min(din.length() / 2.0).min(dout.length() / 2.0);
        if rr < 0.5 {
            out.push(p);
            continue;
        }
        let (s, e) = (p - din.normalized() * rr, p + dout.normalized() * rr);
        for i in 0..=6 {
            let t = i as f32 / 6.0;
            let u = 1.0 - t;
            out.push((s.to_vec2() * (u * u) + p.to_vec2() * (2.0 * u * t) + e.to_vec2() * (t * t)).to_pos2());
        }
    }
    out.push(wp[wp.len() - 1]);
    out
}

/// An arrowhead's length and half width for a line `w` wide (it stays pointy around it).
fn head_size(w: f32) -> (f32, f32) {
    (9.0f32.max(w * 2.8), 5.0f32.max(w * 1.6))
}

/// An arrowhead at `tip`, pointing right (or left), sized for its line.
fn arrow_w(painter: &egui::Painter, tip: Pos2, color: Color32, w: f32, left: bool) {
    let (len, half) = head_size(w);
    let back = if left { tip.x + len } else { tip.x - len };
    painter.add(Shape::convex_polygon(vec![tip, pos2(back, tip.y - half), pos2(back, tip.y + half)], color, Stroke::NONE));
}

/// Where two segments cross (the share along the first), if they do.
fn crossing(a: Pos2, b: Pos2, c: Pos2, d: Pos2) -> Option<f32> {
    let (r, s) = (b - a, d - c);
    let den = r.x * s.y - r.y * s.x;
    if den.abs() < 1e-6 {
        return None;
    }
    let t = ((c.x - a.x) * s.y - (c.y - a.y) * s.x) / den;
    let u = ((c.x - a.x) * r.y - (c.y - a.y) * r.x) / den;
    (t > 0.0 && t < 1.0 && u > 0.0 && u < 1.0).then_some(t)
}

/// The route's lines; where two cross, the one giving way arches over the other: dashed and dotted over solid, of two
/// alike the shorter over the longer. Crossings close together share one arch; an arch follows the line; lines meeting
/// where they start or end (merging) do not cross.
fn draw_lines(painter: &egui::Painter, ls: &[RouteLine]) {
    const HOP: f32 = 7.0;
    let len = |v: &[Pos2]| v.windows(2).map(|w| (w[1] - w[0]).length()).sum::<f32>();
    let mut order: Vec<usize> = (0..ls.len()).collect();
    order.sort_by(|a, b| (ls[*a].style > 0).cmp(&(ls[*b].style > 0)).then(len(&ls[*b].pts).total_cmp(&len(&ls[*a].pts))));
    for (rank, &i) in order.iter().enumerate() {
        let l = &ls[i];
        let pts = &l.pts;
        if pts.len() < 2 {
            continue;
        }
        // same-coloured solid lines merge, they do not cross
        let above: Vec<&Vec<Pos2>> = order[..rank]
            .iter()
            .map(|&j| &ls[j])
            .filter(|o| !(o.style == 0 && l.style == 0 && o.colour == l.colour))
            .map(|o| &o.pts)
            .collect();
        let mut at = vec![0.0f32];
        for s in pts.windows(2) {
            at.push(at.last().copied().unwrap_or(0.0) + (s[1] - s[0]).length());
        }
        let total = at.last().copied().unwrap_or(0.0);
        let mut hits: Vec<f32> = Vec::new();
        for (k, s) in pts.windows(2).enumerate() {
            for o in &above {
                for os in o.windows(2) {
                    if let Some(t) = crossing(s[0], s[1], os[0], os[1]) {
                        hits.push(at[k] + (at[k + 1] - at[k]) * t);
                    }
                }
            }
        }
        hits.retain(|h| *h > 16.0 && *h < total - 16.0);
        hits.sort_by(f32::total_cmp);
        let mut spans: Vec<(f32, f32)> = Vec::new();
        for h in hits {
            let (s0, s1) = ((h - HOP).max(0.0), (h + HOP).min(total));
            match spans.last_mut() {
                Some(last) if s0 <= last.1 + 4.0 => last.1 = s1,
                _ => spans.push((s0, s1)),
            }
        }
        let point_at = |d: f32| -> Pos2 {
            for k in 0..pts.len() - 1 {
                if d <= at[k + 1] || k == pts.len() - 2 {
                    let seg = (at[k + 1] - at[k]).max(1e-6);
                    return pts[k] + (pts[k + 1] - pts[k]) * ((d - at[k]) / seg).clamp(0.0, 1.0);
                }
            }
            pts[pts.len() - 1]
        };
        let mut out: Vec<Pos2> = Vec::new();
        let mut span = 0;
        for k in 0..pts.len() {
            while span < spans.len() && spans[span].1 <= at[k] {
                let (s0, s1) = spans[span];
                let (p0, p1) = (point_at(s0), point_at(s1));
                let chord = p1 - p0;
                let clen = chord.length().max(1e-6);
                let dir = chord / clen;
                // up over a level stretch, to the right on an upright one
                let mut nrm = vec2(dir.y, -dir.x);
                if dir.x.abs() >= dir.y.abs() {
                    if nrm.y > 0.0 {
                        nrm = -nrm;
                    }
                } else if nrm.x < 0.0 {
                    nrm = -nrm;
                }
                let h = HOP.min(clen * 0.6);
                for q in 0..=10 {
                    let ang = std::f32::consts::PI * q as f32 / 10.0;
                    out.push(p0 + chord * (0.5 - 0.5 * ang.cos()) + nrm * h * ang.sin());
                }
                span += 1;
            }
            if spans.iter().any(|(s0, s1)| at[k] > *s0 && at[k] < *s1) {
                continue;
            }
            out.push(pts[k]);
        }
        match l.style {
            0 => match l.from {
                // from the colour it comes from into its own over its first ~7 mm
                Some(c0) => {
                    // ~3 mm
                    const FADE: f32 = 12.0;
                    let mix = |t: f32| {
                        let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
                        Color32::from_rgba_unmultiplied(
                            m(c0.r(), l.colour.r()),
                            m(c0.g(), l.colour.g()),
                            m(c0.b(), l.colour.b()),
                            m(c0.a(), l.colour.a()),
                        )
                    };
                    // it runs with the line it forks from until its first corner: in that colour up to there, then
                    // fading into its own
                    // (the distance to the first point where it bends away)
                    let mut fork = 0.0;
                    let mut run = 0.0;
                    for k in 1..out.len().saturating_sub(1) {
                        run += (out[k] - out[k - 1]).length();
                        let (d0, d1) = (out[k] - out[k - 1], out[k + 1] - out[k]);
                        if d0.length() < 1e-3 || d1.length() < 1e-3 {
                            continue;
                        }
                        let (d0, d1) = (d0.normalized(), d1.normalized());
                        if (d0.x * d1.y - d0.y * d1.x).abs() > 0.05 {
                            fork = run;
                            break;
                        }
                    }
                    let mut d = 0.0;
                    let mut k = 0;
                    while k + 1 < out.len() && d < fork + FADE {
                        let len = (out[k + 1] - out[k]).length();
                        // short pieces, each in its share of the fade
                        let pieces = (len / 3.0).ceil().max(1.0) as usize;
                        for q in 0..pieces {
                            let (t0, t1) = (q as f32 / pieces as f32, (q + 1) as f32 / pieces as f32);
                            let (p0, p1) = (out[k] + (out[k + 1] - out[k]) * t0, out[k] + (out[k + 1] - out[k]) * t1);
                            let at = ((d + len * (t0 + t1) / 2.0 - fork) / FADE).clamp(0.0, 1.0);
                            painter.line_segment([p0, p1], Stroke::new(l.width, mix(at)));
                        }
                        d += len;
                        k += 1;
                    }
                    if k + 1 < out.len() {
                        painter.add(Shape::line(out[k..].to_vec(), Stroke::new(l.width, l.colour)));
                    }
                }
                None => {
                    painter.add(Shape::line(out, Stroke::new(l.width, l.colour)));
                }
            },
            1 => painter.extend(Shape::dashed_line(&out, Stroke::new(l.width, l.colour), 5.0, 4.0)),
            _ => painter.extend(Shape::dotted_line(&out, l.colour, 6.0, 1.3)),
        }
    }
}

// ---- the route drawn from the new layout (lg-flowlayout), behind the "routeLayout" setting ----

/// The setting choosing the new layout for the quest route ("new"; else the current one).
pub const NEW_LAYOUT_KEY: &str = "routeLayout";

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
    // the layout, kept while the graph and the sizes stay the same
    let key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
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
            let l = laid(fl::layout(&fg, &fl::Options::default()));
            ui.data_mut(|d| d.insert_temp(id, (key, l.clone())));
            l
        }
        _ => {
            let l = laid(fl::layout_quick(&fg, &fl::Options::default()));
            ui.data_mut(|d| d.insert_temp(id, (key, l.clone())));
            let (g2, ctx, slot) = (fg.clone(), ui.ctx().clone(), done.clone());
            std::thread::spawn(move || {
                let l = fl::layout(&g2, &fl::Options::default());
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
    let lit_node = |v: usize| match hovered {
        None => true,
        Some(gi) if v >= first_goal => v == first_goal + gi,
        Some(gi) => reaches[v].contains(&g.goals[gi].0),
    };
    let lit_edge = |k: usize| lit_node(fg.edges[k].from) && lit_node(fg.edges[k].to);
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
        bundle_box(ui, &painter, p, data, icons, pool, choices_value, rect_of(layout.nodes[i]), i, n, base[n.level] + n.sub as u32 == 0);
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
