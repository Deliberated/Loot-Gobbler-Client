//! The Overview's quest route, a box of its own: the dungeons between you and the missions you track (Quests page:
//! click a mission), flowing from left to right as the missions open one after another. Dungeons standing in one
//! column are open at the same time, so each of their runs counts for every mission they serve (see
//! `lg_app::quest_route`); lines join each column to the next, the goals at the end.

use crate::icons::Icons;
use crate::jtext;
use crate::theme::{Palette, fixed};
use crate::widgets::{self, text};
use egui::{Align2, Color32, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};
use lg_app::App;
use lg_app::quest_route::{self, RouteDungeon, Step};

const COL_W: f32 = 232.0;
const GAP: f32 = 52.0;
const NODE_H: f32 = 50.0;
const SMALL_H: f32 = 28.0;
const NODE_GAP: f32 = 8.0;
const ICON: f32 = 30.0;
/// A row of a one-of-several box: a dungeon shown in it.
const CHOICE_ROW: f32 = 34.0;
const CAPTION: f32 = 17.0;
const CLAIM: Color32 = Color32::from_rgb(0xF2, 0xC2, 0x30);

/// One box of the flow.
enum Node<'a> {
    Dungeon(&'a RouteDungeon),
    /// Dungeons of a difficulty no dungeon was found for: low, high, runs, mission.
    Any(f64, f64, i32, &'a str),
    Text(String, Color32),
    Goal(&'a str, &'a str),
}

impl Node<'_> {
    fn height(&self) -> f32 {
        match self {
            // one of several: a row for each dungeon shown
            Node::Dungeon(d) if d.choice.as_ref().is_some_and(|c| c.shown.len() > 1) => {
                d.choice.as_ref().map_or(NODE_H, |c| (c.shown.len() as f32 * CHOICE_ROW + 10.0).max(NODE_H))
            }
            Node::Dungeon(_) | Node::Any(..) | Node::Goal(..) => NODE_H,
            Node::Text(..) => SMALL_H,
        }
    }
}

fn nodes(s: &Step) -> Vec<Node<'_>> {
    let mut out: Vec<Node> = s.dungeons.iter().map(Node::Dungeon).collect();
    out.extend(s.ranges.iter().map(|r| Node::Any(r.low, r.high, r.needed - r.covered, r.mission.as_str())));
    out.extend(s.others.iter().map(|o| Node::Text(o.clone(), fixed::MUTED)));
    out.extend(s.ready.iter().map(|n| Node::Text(format!("{n}: done, opens here"), fixed::GREEN)));
    out.extend(s.to_claim.iter().map(|n| Node::Text(format!("Claim {n}"), CLAIM)));
    out.extend(s.finished.iter().map(|n| Node::Text(format!("{n}: done already"), fixed::GREEN)));
    out
}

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
    let mut untrack: Option<String> = None;
    widgets::row(
        ui,
        p,
        16.0,
        icons,
        vec![Box::new(|ui: &mut Ui, icons: &mut Icons| {
            widgets::heading(ui, p, "Quest route");
            ui.add_space(6.0);
            if goals.is_empty() {
                widgets::muted(
                    ui,
                    "Click a mission under Quests to track it: the dungeons on the way to it flow here, in the order they open.",
                );
                return;
            }
            let data = app.world.data();
            let pool = pool(app);
            let picks = quest_route::choices(props.get(quest_route::CHOICES_KEY).unwrap_or(""));
            let steps = quest_route::route(&app.missions, &goals, &data.difficulty, &pool, &picks, now / 1000);
            if steps.is_empty() {
                widgets::muted(ui, "The missions you track load when you log in to the game.");
                return;
            }
            let total: i32 = steps.iter().map(Step::runs).sum();
            widgets::soft(
                ui,
                p,
                &format!(
                    "You need {total} dungeon{} to complete your goal{}. Click on the dungeons for more information.",
                    if total == 1 { "" } else { "s" },
                    if goals.len() == 1 { "" } else { "s" }
                ),
            );
            ui.add_space(12.0);
            egui::ScrollArea::horizontal().id_salt("quest-route").show(ui, |ui| {
                untrack = flow(ui, p, app, icons, &steps, &pool, props.get(quest_route::CHOICES_KEY).unwrap_or(""));
            });
        })],
    );
    if let Some(k) = untrack {
        asks.push(crate::window::Ask::Set(quest_route::KEY.into(), quest_route::toggled(&value, &k)));
    }
}

/// The columns and their lines; the goal whose cross was clicked.
fn flow(ui: &mut Ui, p: &Palette, app: &App, icons: &mut Icons, steps: &[Step], pool: &[String], choices_value: &str) -> Option<String> {
    let data = app.world.data();
    let mut cols: Vec<Vec<Node>> = steps.iter().map(nodes).collect();
    // the goals at the end
    let goals: Vec<Node> = steps
        .iter()
        .flat_map(|s| s.missions.iter())
        .filter(|(_, _, goal)| *goal)
        .map(|(k, n, _)| Node::Goal(k.as_str(), n.as_str()))
        .collect();
    cols.push(goals);
    // what each column completes, below it
    let captions: Vec<Vec<(String, bool)>> =
        steps.iter().map(|s| s.missions.iter().map(|(_, n, g)| (n.clone(), *g)).collect()).chain(std::iter::once(Vec::new())).collect();
    let col_h = |c: &Vec<Node>| c.iter().map(Node::height).sum::<f32>() + NODE_GAP * c.len().saturating_sub(1) as f32;
    let tallest = cols.iter().map(col_h).fold(0.0, f32::max);
    let caption_h = captions.iter().map(|c| c.len()).max().unwrap_or(0) as f32 * CAPTION + 22.0;
    let top_h = 20.0;
    let w = cols.len() as f32 * COL_W + (cols.len() - 1) as f32 * GAP;
    let (area, _) = ui.allocate_exact_size(vec2(w.max(ui.available_width()), top_h + tallest + caption_h), Sense::hover());
    let painter = ui.painter().clone();
    let mid = area.top() + top_h + tallest / 2.0;
    // the flow in the middle of the box when narrower than it
    let left = area.left() + ((area.width() - w) / 2.0).max(0.0);
    // each node's place
    let rects: Vec<Vec<Rect>> = cols
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let x = left + i as f32 * (COL_W + GAP);
            let mut y = mid - col_h(c) / 2.0;
            c.iter()
                .map(|n| {
                    let r = Rect::from_min_size(pos2(x, y), vec2(COL_W, n.height()));
                    y += n.height() + NODE_GAP;
                    r
                })
                .collect()
        })
        .collect();
    // the lines first (under the boxes): each box of a column to a knot between the columns, the knot to each box
    // of the next
    let line = p.gold.gamma_multiply(0.55);
    for i in 0..cols.len().saturating_sub(1) {
        let (from, to) = (&rects[i], &rects[i + 1]);
        if from.is_empty() || to.is_empty() {
            continue;
        }
        let kx = from[0].right() + GAP / 2.0;
        let ky = mid;
        let knot = pos2(kx, ky);
        for r in from {
            curve(&painter, pos2(r.right(), r.center().y), knot, line);
        }
        for r in to {
            let end = pos2(r.left() - 3.0, r.center().y);
            curve(&painter, knot, end, line);
            arrow(&painter, end, line);
        }
        painter.circle_filled(knot, 4.0, p.gold);
    }
    // the first column: what to do now
    jtext::draw(&painter, pos2(left, area.top()), Align2::LEFT_TOP, "NOW", &crate::theme::head(14.0), fixed::GREEN);
    let mut untrack = None;
    for (i, c) in cols.iter().enumerate() {
        for (j, n) in c.iter().enumerate() {
            let r = rects[i][j];
            match n {
                Node::Dungeon(d) => dungeon_node(ui, &painter, p, data, icons, r, d, i, pool, choices_value),
                Node::Any(lo, hi, runs, mission) => {
                    boxed(&painter, p, r, i == 0);
                    let key = steps.get(i).and_then(|s| s.missions.iter().find(|(_, n, _)| n == mission)).map(|(k, _, _)| k.clone());
                    open_mission(ui, r, ("route-any", i, j), key.as_deref());
                    let dr = Rect::from_center_size(pos2(r.left() + 10.0 + ICON / 2.0, r.center().y), vec2(24.0, 24.0));
                    painter.rect_stroke(dr, 4.0, Stroke::new(1.5, p.gold), StrokeKind::Inside);
                    jtext::draw(&painter, dr.center(), Align2::CENTER_CENTER, &trim(*lo), &text(12.0), p.gold);
                    let tx = r.left() + 10.0 + ICON + 8.0;
                    jtext::draw(
                        &painter,
                        pos2(tx, r.top() + 6.0),
                        Align2::LEFT_TOP,
                        &format!("Difficulty {}–{}", trim(*lo), trim(*hi)),
                        &text(16.0),
                        p.ink,
                    );
                    jtext::draw(
                        &painter,
                        pos2(r.right() - 10.0, r.top() + 6.0),
                        Align2::RIGHT_TOP,
                        &format!("×{runs}"),
                        &crate::theme::head(17.0),
                        p.gold,
                    );
                    let sub = widgets::fit(&painter, &format!("any dungeon · {mission}"), &text(13.0), COL_W - ICON - 28.0);
                    jtext::draw(&painter, pos2(tx, r.top() + 27.0), Align2::LEFT_TOP, &sub, &text(13.0), fixed::MUTED);
                }
                Node::Text(t, col) => {
                    painter.rect_stroke(r, 14.0, Stroke::new(1.0, p.line), StrokeKind::Inside);
                    let f = text(14.0);
                    let tr = jtext::draw(
                        &painter,
                        pos2(r.left() + 12.0, r.center().y),
                        Align2::LEFT_CENTER,
                        &widgets::fit(&painter, t, &f, COL_W - 24.0),
                        &f,
                        *col,
                    );
                    widgets::tip(ui, tr, ("route-text", i, j), t);
                }
                Node::Goal(k, name) => {
                    painter.rect_filled(r, 8.0, p.gold.gamma_multiply(0.16));
                    painter.rect_stroke(r, 8.0, Stroke::new(2.0, p.gold), StrokeKind::Inside);
                    jtext::draw(&painter, pos2(r.left() + 12.0, r.center().y), Align2::LEFT_CENTER, "★", &text(18.0), p.gold);
                    let f = text(16.0);
                    let tr = jtext::draw(
                        &painter,
                        pos2(r.left() + 40.0, r.center().y),
                        Align2::LEFT_CENTER,
                        &widgets::fit(&painter, name, &f, COL_W - 72.0),
                        &f,
                        p.ink,
                    );
                    widgets::tip(ui, tr, ("route-goal", *k), "A mission you track");
                    // its cross: no longer tracked
                    let xr = Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(16.0, 16.0));
                    let resp = ui
                        .interact(xr, ui.scope_id().with(("untrack", *k)), Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("Stop tracking it");
                    let col = if resp.hovered() { p.ink } else { fixed::MUTED };
                    let (a, b) = (xr.shrink(3.0).min, xr.shrink(3.0).max);
                    painter.line_segment([a, b], Stroke::new(1.5, col));
                    painter.line_segment([pos2(a.x, b.y), pos2(b.x, a.y)], Stroke::new(1.5, col));
                    if resp.clicked() {
                        untrack = Some(k.to_string());
                    }
                }
            }
        }
        // below the column: the missions its dungeons complete
        let x = left + i as f32 * (COL_W + GAP);
        let mut y = mid + tallest / 2.0 + 12.0;
        if !captions[i].is_empty() {
            jtext::draw(&painter, pos2(x, y), Align2::LEFT_TOP, "COMPLETES", &crate::theme::head(12.0), fixed::MUTED);
            y += 16.0;
        }
        for (name, goal) in &captions[i] {
            let f = text(14.0);
            let t = if *goal { format!("★ {name}") } else { name.clone() };
            jtext::draw(
                &painter,
                pos2(x, y),
                Align2::LEFT_TOP,
                &widgets::fit(&painter, &t, &f, COL_W),
                &f,
                if *goal { p.gold } else { p.ink_soft },
            );
            y += CAPTION;
        }
    }
    untrack
}

/// A box of the flow (the first column's in gold: to do now).
fn boxed(painter: &egui::Painter, p: &Palette, r: Rect, now: bool) {
    painter.rect_filled(r, 8.0, p.header);
    painter.rect_stroke(r, 8.0, Stroke::new(if now { 1.5 } else { 1.0 }, if now { p.gold } else { p.line }), StrokeKind::Inside);
}

/// A dungeon in a stack's panel: its name, what shows under it (difficulty, progress), whether it is picked (gold),
/// whether it is on the route (else dimmed).
struct Entry {
    name: String,
    note: String,
    picked: bool,
    on: bool,
}

#[allow(clippy::too_many_arguments)]
fn dungeon_node(
    ui: &Ui,
    painter: &egui::Painter,
    p: &Palette,
    data: &lg_gamedata::GameData,
    icons: &mut Icons,
    r: Rect,
    d: &RouteDungeon,
    col: usize,
    pool: &[String],
    choices_value: &str,
) {
    boxed(painter, p, r, col == 0);
    if d.choice.as_ref().is_some_and(|c| c.shown.len() > 1) {
        choice_node(ui, painter, p, data, icons, r, d, col, choices_value);
        return;
    }
    let x = r.left() + 10.0;
    let ir = Rect::from_center_size(pos2(x + ICON / 2.0, r.center().y), vec2(ICON, ICON));
    // a stack of the dungeons it could be: for "any dungeon of a difficulty" every one of that difficulty (the hardest
    // first), for "one of these" its options (picked ones in gold, a click picks); on hover they fold open above it
    let entries: Vec<Entry> = if let Some(c) = &d.choice {
        choice_entries(c)
    } else if let Some((lo, hi)) = d.fills.first() {
        let rating = |n: &str| data.difficulty.get(n).copied().unwrap_or(0.0);
        let mut all: Vec<&String> = pool.iter().filter(|n| rating(n) >= lo - 1e-9 && rating(n) <= hi + 1e-9).collect();
        if !all.contains(&&d.name) {
            all.push(&d.name);
        }
        all.sort_by(|a, b| rating(b).total_cmp(&rating(a)).then(a.cmp(b)));
        all.into_iter().map(|n| Entry { name: n.clone(), note: trim(rating(n)), picked: *n == d.name, on: *n == d.name }).collect()
    } else {
        Vec::new()
    };
    let portal = |icons: &mut Icons, name: &str| {
        data.dungeons.portal_by_name.get(name).and_then(|id| icons.object(ui.ctx(), data, *id, ICON as u32))
    };
    // behind it: the others on the route first (brighter), then the rest
    let mut behind: Vec<&Entry> = entries.iter().filter(|e| e.name != d.name).collect();
    behind.sort_by_key(|e| !e.on);
    for (j, e) in behind.iter().take(2).enumerate().rev() {
        if let Some(t) = portal(icons, &e.name) {
            let o = 4.0 * (j + 1) as f32;
            let tint = if e.on { Color32::from_gray(215) } else { Color32::from_gray(140) };
            painter.image(t.id(), ir.translate(vec2(-o, -o)), crate::detail::uv(), tint);
        }
    }
    if let Some(t) = portal(icons, &d.name) {
        painter.image(t.id(), ir.scale_from_center(crate::icons::portal_scale(&d.name)), crate::detail::uv(), Color32::WHITE);
    }
    let stacked = entries.len() > 1;
    let mut panel_open = false;
    if stacked {
        panel_open = stack_panel(ui, p, data, icons, ir, d, &entries, col, choices_value);
    }
    let tx = x + ICON + 8.0;
    let f = text(16.0);
    jtext::draw(painter, pos2(tx, r.top() + 6.0), Align2::LEFT_TOP, &widgets::fit(painter, &d.name, &f, COL_W - ICON - 70.0), &f, p.ink);
    jtext::draw(
        painter,
        pos2(r.right() - 10.0, r.top() + 6.0),
        Align2::RIGHT_TOP,
        &format!("×{}", d.runs),
        &crate::theme::head(17.0),
        p.gold,
    );
    let difficulty = |lo: f64, hi: f64| format!("difficulty {}–{}", trim(lo), trim(hi));
    let shown_too: Vec<&String> = d.choice.as_ref().map(|c| c.shown.iter().filter(|n| **n != d.name).collect()).unwrap_or_default();
    let (sub, colr) = if d.missions.len() > 1 {
        (format!("counts for {} missions at once", d.missions.len()), fixed::GREEN)
    } else if !shown_too.is_empty() {
        (format!("or {}", shown_too.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")), fixed::GREEN)
    } else if let Some(c) = &d.choice {
        let n = c.options.len() - 1;
        (format!("or {n} other{}: hover to pick", if n == 1 { "" } else { "s" }), fixed::MUTED)
    } else if let Some((lo, hi)) = d.fills.first() {
        (format!("as a dungeon of {}", difficulty(*lo, *hi)), fixed::MUTED)
    } else if !d.instead_of.is_empty() {
        (format!("or {}", d.instead_of.join(", ")), fixed::MUTED)
    } else if let Some(u) = d.under {
        (format!("in under {}:{:02} min", u / 60, u % 60), fixed::MUTED)
    } else {
        (d.missions.first().cloned().unwrap_or_default(), fixed::MUTED)
    };
    let sf = text(13.0);
    jtext::draw(painter, pos2(tx, r.top() + 27.0), Align2::LEFT_TOP, &widgets::fit(painter, &sub, &sf, COL_W - ICON - 28.0), &sf, colr);
    let mut tip = format!("Counts for: {}", d.missions.join(", "));
    for (lo, hi) in &d.fills {
        tip += &format!("\nAs one of the dungeons of {} asked for", difficulty(*lo, *hi));
    }
    if !d.instead_of.is_empty() && d.choice.is_none() {
        tip += &format!("\nCould also be: {}", d.instead_of.join(", "));
    }
    if let Some(u) = d.under {
        tip += &format!("\nIn under {}:{:02} min", u / 60, u % 60);
    }
    tip += "\nClick: the mission it is for";
    // a click: the mission it is for (not while its stack is open)
    if !panel_open {
        open_mission(ui, r, ("route-open", col, d.name.as_str()), d.keys.first().map(String::as_str));
    }
    // (the stack has its own panel: the tip is for the rest of the box)
    let tip_r = if stacked { Rect::from_min_max(pos2(ir.right() + 6.0, r.top()), r.max) } else { r };
    widgets::tip(ui, tip_r, ("route-dungeon", col, d.name.as_str()), &tip);
}

/// The entries of a one-of-several's panel: every option with your progress, the picked ones gold, those shown on the
/// route bright.
fn choice_entries(c: &quest_route::Choice) -> Vec<Entry> {
    c.options
        .iter()
        .map(|(n, left, asked)| Entry {
            name: n.clone(),
            note: format!("{}/{}", asked - left, asked),
            picked: c.picked.contains(n),
            on: c.shown.contains(n),
        })
        .collect()
}

/// One of several dungeons will do, more than one shown: one box, a row for each (the picked ones, else the route's,
/// then greyed any other as far along), its portal, name and your progress; the column of portals opens every option
/// to pick from.
#[allow(clippy::too_many_arguments)]
fn choice_node(
    ui: &Ui,
    painter: &egui::Painter,
    p: &Palette,
    data: &lg_gamedata::GameData,
    icons: &mut Icons,
    r: Rect,
    d: &RouteDungeon,
    col: usize,
    choices_value: &str,
) {
    let Some(c) = &d.choice else { return };
    let x = r.left() + 10.0;
    let top = r.top() + 5.0;
    let column = Rect::from_min_size(pos2(x - 4.0, top), vec2(ICON + 8.0, c.shown.len() as f32 * CHOICE_ROW));
    let tx = x + ICON + 8.0;
    for (k, name) in c.shown.iter().enumerate() {
        let y = top + k as f32 * CHOICE_ROW;
        let mid = y + CHOICE_ROW / 2.0;
        let greyed = !c.base.contains(name);
        if let Some(t) = data.dungeons.portal_by_name.get(name).and_then(|id| icons.object(ui.ctx(), data, *id, ICON as u32)) {
            let ir = Rect::from_center_size(pos2(x + ICON / 2.0, mid), vec2(ICON - 2.0, ICON - 2.0) * crate::icons::portal_scale(name));
            painter.image(t.id(), ir, crate::detail::uv(), if greyed { Color32::from_gray(120) } else { Color32::WHITE });
        }
        let (left, asked) = c.options.iter().find(|(n, ..)| n == name).map_or((0, 0), |(_, l, a)| (*l, *a));
        let f = text(15.0);
        let prog = format!("{}/{}", asked - left, asked);
        let pw = jtext::width(painter, &prog, &crate::theme::head(15.0));
        jtext::draw(
            painter,
            pos2(tx, mid),
            Align2::LEFT_CENTER,
            &widgets::fit(painter, name, &f, COL_W - ICON - 30.0 - pw),
            &f,
            if greyed { fixed::MUTED } else { p.ink },
        );
        jtext::draw(
            painter,
            pos2(r.right() - 10.0, mid),
            Align2::RIGHT_CENTER,
            &prog,
            &crate::theme::head(15.0),
            if greyed { fixed::MUTED } else { p.gold },
        );
    }
    let panel_open = stack_panel(ui, p, data, icons, column, d, &choice_entries(c), col, choices_value);
    let rest = Rect::from_min_max(pos2(column.right() + 2.0, r.top()), r.max);
    if !panel_open {
        open_mission(ui, rest, ("route-open", col, d.name.as_str()), d.keys.first().map(String::as_str));
    }
    let mut tip = format!("Any one of these will do: {}", d.missions.join(", "));
    tip += "
Hover the portals to pick the ones to focus on
Click: the mission it is for";
    widgets::tip(ui, rest, ("route-dungeon", col, d.name.as_str()), &tip);
}

/// A stack's dungeons folded open above it while the mouse is on it (as the fame graph's stacks open): their portals
/// in a grid with what shows under each, the one under the mouse bigger and named below them. For "one of these" a
/// click picks a dungeon to focus on (or no longer). Whether it is open.
#[allow(clippy::too_many_arguments)]
fn stack_panel(
    ui: &Ui,
    p: &Palette,
    data: &lg_gamedata::GameData,
    icons: &mut Icons,
    ir: Rect,
    d: &RouteDungeon,
    entries: &[Entry],
    col: usize,
    choices_value: &str,
) -> bool {
    const CELL: f32 = 46.0;
    const PER_ROW: usize = 6;
    let cols = entries.len().min(PER_ROW);
    let rows = entries.len().div_ceil(PER_ROW);
    let (w, h) = (cols as f32 * CELL + 16.0, rows as f32 * (CELL + 12.0) + 12.0);
    let panel = Rect::from_min_size(pos2(ir.center().x - 20.0, ir.top() - 8.0 - h), vec2(w, h));
    let hover = ui.input(|i| i.pointer.hover_pos());
    let id = ui.scope_id().with(("route-stack", col, d.name.as_str()));
    let was_open: bool = ui.data(|m| m.get_temp(id)).unwrap_or(false);
    let on_stack = hover.is_some_and(|q| ir.expand(6.0).contains(q));
    // open while the mouse is on the icon, on the panel, or crossing the gap between them; closed once it leaves
    let gap = Rect::from_min_max(pos2(ir.left(), panel.bottom() - 2.0), pos2(ir.right(), ir.top() + 2.0));
    let open = on_stack || (was_open && hover.is_some_and(|q| panel.contains(q) || gap.contains(q) || ir.expand(6.0).contains(q)));
    ui.data_mut(|m| m.insert_temp(id, open));
    let t = ui.ctx().animate_bool_with_time(id.with("t"), open, 0.2);
    if t <= 0.0 {
        return false;
    }
    let choice = d.choice.as_ref();
    let mut toggle: Option<String> = None;
    // over everything else (its clicks its own), folding out of the stack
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
            let cell =
                Rect::from_min_size(pos2(area.left() + 8.0 + c * CELL, area.top() + 8.0 + rw * (CELL + 12.0)), vec2(CELL, CELL + 12.0));
            let cell = Rect::from_center_size(cell.center() + (from - cell.center()) * (1.0 - e) * 0.6, cell.size());
            let resp = aui
                .interact(cell, id.with(("cell", k)), if choice.is_some() { Sense::click() } else { Sense::hover() })
                .on_hover_text(&en.name);
            let under = t > 0.99 && resp.hovered();
            if under && choice.is_some() {
                aui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                toggle = Some(en.name.clone());
            }
            let mag = aui.ctx().animate_value_with_time(id.with(("mag", k)), if under { 1.2 } else { 1.0 }, 0.08);
            let icon_c = pos2(cell.center().x, cell.top() + CELL / 2.0);
            if en.picked && choice.is_some() {
                // picked to focus on: a gold ring
                painter.rect_stroke(
                    Rect::from_center_size(icon_c, vec2(CELL - 4.0, CELL - 4.0)),
                    6.0,
                    Stroke::new(2.0, p.gold),
                    StrokeKind::Inside,
                );
            }
            if let Some(tex) = data.dungeons.portal_by_name.get(&en.name).and_then(|pid| icons.object(aui.ctx(), data, *pid, ICON as u32)) {
                let size = ICON * (0.6 + 0.4 * e) * mag * crate::icons::portal_scale(&en.name);
                let tint = if en.on || en.picked { Color32::WHITE } else { Color32::from_gray(170) };
                painter.image(tex.id(), Rect::from_center_size(icon_c, vec2(size, size)), crate::detail::uv(), tint);
            }
            if en.picked && choice.is_none() {
                // the one taken: gold underneath
                painter.rect_filled(Rect::from_min_size(pos2(icon_c.x - 8.0, cell.top() + CELL - 3.0), vec2(16.0, 2.0)), 1.0, p.gold);
            }
            jtext::draw(
                &painter,
                pos2(icon_c.x, cell.top() + CELL),
                Align2::CENTER_TOP,
                &en.note,
                &text(12.0),
                if en.on { p.ink_soft } else { fixed::MUTED },
            );
        }
    });
    if let (Some(name), Some(c)) = (toggle, choice) {
        let value = quest_route::toggled_choice(choices_value, &c.id, &name);
        crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(quest_route::CHOICES_KEY.into(), value));
    }
    ui.ctx().request_repaint();
    true
}

/// A soft S-curve between two points (leaving and arriving level).
fn curve(painter: &egui::Painter, a: Pos2, b: Pos2, color: Color32) {
    let dx = (b.x - a.x) * 0.5;
    let shape = egui::epaint::CubicBezierShape::from_points_stroke(
        [a, pos2(a.x + dx, a.y), pos2(b.x - dx, b.y), b],
        false,
        Color32::TRANSPARENT,
        Stroke::new(2.0, color),
    );
    painter.add(Shape::CubicBezier(shape));
}

fn arrow(painter: &egui::Painter, tip: Pos2, color: Color32) {
    painter.add(Shape::convex_polygon(vec![tip, pos2(tip.x - 8.0, tip.y - 5.0), pos2(tip.x - 8.0, tip.y + 5.0)], color, Stroke::NONE));
}

/// A box clicked: the Quests page opens at the mission it is for.
fn open_mission(ui: &Ui, r: Rect, id: impl std::hash::Hash + std::fmt::Debug, key: Option<&str>) {
    let Some(key) = key else { return };
    let resp = ui.interact(r, ui.scope_id().with(id), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        crate::window::open_later(ui.ctx(), format!("Profile:quests:{key}"));
    }
}
