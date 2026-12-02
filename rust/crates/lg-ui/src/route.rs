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
            let steps = quest_route::route(&app.missions, &goals, &data.difficulty, &pool(app), now / 1000);
            if steps.is_empty() {
                widgets::muted(ui, "The missions you track load when you log in to the game.");
                return;
            }
            let total: i32 = steps.iter().map(Step::runs).sum();
            widgets::soft(
                ui,
                p,
                &format!(
                    "About {total} dungeon run{} · dungeons in one column are open at the same time, each run counting for every mission it serves",
                    if total == 1 { "" } else { "s" }
                ),
            );
            ui.add_space(12.0);
            egui::ScrollArea::horizontal().id_salt("quest-route").show(ui, |ui| {
                untrack = flow(ui, p, app, icons, &steps);
            });
        })],
    );
    if let Some(k) = untrack {
        asks.push(crate::window::Ask::Set(quest_route::KEY.into(), quest_route::toggled(&value, &k)));
    }
}

/// The columns and their lines; the goal whose cross was clicked.
fn flow(ui: &mut Ui, p: &Palette, app: &App, icons: &mut Icons, steps: &[Step]) -> Option<String> {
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
    // each node's place
    let rects: Vec<Vec<Rect>> = cols
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let x = area.left() + i as f32 * (COL_W + GAP);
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
    jtext::draw(&painter, pos2(area.left(), area.top()), Align2::LEFT_TOP, "NOW", &crate::theme::head(14.0), fixed::GREEN);
    let mut untrack = None;
    for (i, c) in cols.iter().enumerate() {
        for (j, n) in c.iter().enumerate() {
            let r = rects[i][j];
            match n {
                Node::Dungeon(d) => dungeon_node(ui, &painter, p, data, icons, r, d, i),
                Node::Any(lo, hi, runs, mission) => {
                    boxed(&painter, p, r, i == 0);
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
        let x = area.left() + i as f32 * (COL_W + GAP);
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
) {
    boxed(painter, p, r, col == 0);
    let x = r.left() + 10.0;
    if let Some(t) = data.dungeons.portal_by_name.get(&d.name).and_then(|id| icons.object(ui.ctx(), data, *id, ICON as u32)) {
        let ir = Rect::from_center_size(pos2(x + ICON / 2.0, r.center().y), vec2(ICON, ICON) * crate::icons::portal_scale(&d.name));
        painter.image(t.id(), ir, crate::detail::uv(), Color32::WHITE);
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
    let (sub, colr) = if d.missions.len() > 1 {
        (format!("counts for {} missions at once", d.missions.len()), fixed::GREEN)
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
    if !d.instead_of.is_empty() {
        tip += &format!("\nCould also be: {}", d.instead_of.join(", "));
    }
    if let Some(u) = d.under {
        tip += &format!("\nIn under {}:{:02} min", u / 60, u % 60);
    }
    widgets::tip(ui, r, ("route-dungeon", col, d.name.as_str()), &tip);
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
