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
use lg_app::quest_route::{self, BonusTask, RangeTask, RouteDungeon, Step};

const COL_W: f32 = 232.0;
const GAP: f32 = 52.0;
const NODE_H: f32 = 50.0;
/// A goal's box: its rewards, the points below.
const GOAL_H: f32 = 58.0;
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
    /// Dungeons of a difficulty: those still lacking (no dungeon found for them), or (none lacking) met by the runs of
    /// dungeons the route takes for other missions.
    Range(&'a RangeTask),
    Text(String, Color32),
    /// A goal: its key, name and height (as tall as its rewards need).
    Goal(&'a str, &'a str, f32),
    /// A fame bonus's dungeons still to do (those the route runs anyway count where they are).
    Bonus(&'a BonusTask),
    /// A line passing through a column, to a box further on.
    Pass,
}

impl Node<'_> {
    fn height(&self) -> f32 {
        match self {
            // one of several: a row for each dungeon shown
            Node::Dungeon(d) if d.choice.as_ref().is_some_and(|c| c.shown.len() > 1) => {
                d.choice.as_ref().map_or(NODE_H, |c| (c.shown.len() as f32 * CHOICE_ROW + 10.0).max(NODE_H))
            }
            Node::Dungeon(_) | Node::Range(..) | Node::Bonus(..) => NODE_H,
            Node::Goal(_, _, h) => *h,
            Node::Text(..) => SMALL_H,
            Node::Pass => 2.0,
        }
    }
}

/// A step's boxes, each with the missions ("season:mission") it leads on to. A difficulty asked for gets a box of
/// its own where it lacks runs, or where the runs meeting it are another mission's (the dungeon then leads on only
/// to that other mission; a dotted line shows the runs counting).
fn nodes(s: &Step) -> Vec<(Node<'_>, Vec<String>)> {
    let key = |name: &str| s.missions.iter().find(|(_, n, _)| n == name).map(|(k, _, _)| k.clone());
    let owns = |m: &str| s.dungeons.iter().any(|d| d.missions.first().is_some_and(|f| f == m));
    let ranges: Vec<&RangeTask> = s.ranges.iter().filter(|r| r.covered < r.needed || !owns(&r.mission)).collect();
    let own_box: Vec<String> = ranges.iter().filter_map(|r| key(&r.mission)).collect();
    let mut out: Vec<(Node, Vec<String>)> =
        s.dungeons.iter().map(|d| (Node::Dungeon(d), d.keys.iter().filter(|k| !own_box.contains(k)).cloned().collect())).collect();
    out.extend(ranges.into_iter().map(|r| (Node::Range(r), key(&r.mission).into_iter().collect())));
    out.extend(s.bonuses.iter().map(|b| (Node::Bonus(b), vec![b.key.clone()])));
    out.extend(s.others.iter().map(|(t, m)| (Node::Text(t.clone(), fixed::MUTED), key(m).into_iter().collect())));
    out.extend(s.ready.iter().map(|n| (Node::Text(format!("{n}: done, opens here"), fixed::GREEN), key(n).into_iter().collect())));
    out.extend(s.to_claim.iter().map(|n| (Node::Text(format!("Claim {n}"), CLAIM), key(n).into_iter().collect())));
    out.extend(s.finished.iter().map(|n| (Node::Text(format!("{n}: done already"), fixed::GREEN), key(n).into_iter().collect())));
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
    let bonus_value = props.get(lg_app::fame_bonus::KEY).unwrap_or("").to_string();
    let bonuses = crate::fame_bonuses::route_bonuses(app, props);
    let mut untrack: Option<String> = None;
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
            let steps = quest_route::route(&app.missions, &goals, &data.difficulty, &pool, &picks, &bonuses, now / 1000);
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
                    if goals.len() + bonuses.len() == 1 { "" } else { "s" }
                ),
            );
            ui.add_space(12.0);
            egui::ScrollArea::horizontal().id_salt("quest-route").show(ui, |ui| {
                let rewards = goal_rewards(app, &steps, now / 1000);
                untrack = flow(ui, p, app, icons, &steps, &pool, props.get(quest_route::CHOICES_KEY).unwrap_or(""), &rewards);
            });
        })],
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

/// The columns, the boxes in lanes (a box sits level with the one it follows, so missions open side by side run in
/// lanes of their own), and their lines; the goal whose cross was clicked.
#[allow(clippy::too_many_arguments)]
fn flow(
    ui: &mut Ui,
    p: &Palette,
    app: &App,
    icons: &mut Icons,
    steps: &[Step],
    pool: &[String],
    choices_value: &str,
    rewards: &std::collections::HashMap<String, GoalReward>,
) -> Option<String> {
    let data = app.world.data();
    let last = steps.len();
    // every box with its column and the missions ("season:mission") it serves; the goals at the end
    let mut node: Vec<Node> = Vec::new();
    let mut serves: Vec<Vec<String>> = Vec::new();
    let mut col_of: Vec<usize> = Vec::new();
    let mut ids: Vec<Vec<usize>> = Vec::new();
    for (c, s) in steps.iter().enumerate() {
        let mut here = Vec::new();
        for (n, k) in nodes(s) {
            here.push(node.len());
            node.push(n);
            serves.push(k);
            col_of.push(c);
        }
        ids.push(here);
    }
    let mut here = Vec::new();
    for (k, n, _) in steps.iter().flat_map(|s| s.missions.iter()).filter(|m| m.2) {
        here.push(node.len());
        node.push(Node::Goal(k.as_str(), n.as_str(), goal_height(rewards.get(k))));
        serves.push(vec![k.clone()]);
        col_of.push(last);
    }
    ids.push(here);
    let cols = ids.len();
    // the lines: from a box to the boxes of the missions waiting for one it serves (the next column), to a goal from
    // the boxes serving it (a box with nothing found: from the whole column before)
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for c in 1..cols {
        for &b in &ids[c] {
            let from: Vec<usize> = if c == last {
                let g = &serves[b][0];
                ids[..last].iter().flatten().copied().filter(|&a| serves[a].contains(g)).collect()
            } else {
                let after = &steps[c].after;
                ids[c - 1]
                    .iter()
                    .copied()
                    .filter(|&a| serves[b].iter().any(|k| after.get(k).is_some_and(|q| serves[a].contains(q))))
                    .collect()
            };
            let from = if from.is_empty() { ids[c - 1].clone() } else { from };
            edges.extend(from.into_iter().map(|a| (a, b)));
        }
    }
    // a line passing columns: through a gap of its own in each (one per box it leaves)
    let mut passes: std::collections::HashMap<(usize, usize), usize> = std::collections::HashMap::new();
    let mut segs: Vec<(usize, usize)> = Vec::new();
    for (a, b) in edges {
        let mut prev = a;
        #[allow(clippy::needless_range_loop)]
        for cc in col_of[a] + 1..col_of[b] {
            let d = *passes.entry((a, cc)).or_insert_with(|| {
                node.push(Node::Pass);
                serves.push(Vec::new());
                col_of.push(cc);
                ids[cc].push(node.len() - 1);
                node.len() - 1
            });
            if !segs.contains(&(prev, d)) {
                segs.push((prev, d));
            }
            prev = d;
        }
        if !segs.contains(&(prev, b)) {
            segs.push((prev, b));
        }
    }
    // the places: each box level with the boxes it follows, pushed apart where they would overlap
    let n = node.len();
    let h: Vec<f32> = node.iter().map(Node::height).collect();
    let mut cy = vec![0.0f32; n];
    let mut order = ids.clone();
    for list in order.iter_mut() {
        let want = |i: usize| {
            let ps: Vec<f32> = segs.iter().filter(|s| s.1 == i).map(|s| cy[s.0]).collect();
            (!ps.is_empty()).then(|| ps.iter().sum::<f32>() / ps.len() as f32)
        };
        let wants: Vec<(usize, Option<f32>)> = list.iter().map(|&i| (i, want(i))).collect();
        let mut sorted = wants.clone();
        sorted.sort_by(|a, b| a.1.unwrap_or(f32::MAX).total_cmp(&b.1.unwrap_or(f32::MAX)));
        let mut bottom: Option<f32> = None;
        for (i, w) in &sorted {
            let below = bottom.map(|b| b + NODE_GAP);
            let top = match (w, below) {
                (Some(w), Some(b)) => (w - h[*i] / 2.0).max(b),
                (Some(w), None) => w - h[*i] / 2.0,
                (None, Some(b)) => b,
                (None, None) => 0.0,
            };
            cy[*i] = top + h[*i] / 2.0;
            bottom = Some(top + h[*i]);
        }
        // the column as a whole as near as it gets to where its boxes want to be
        let off: Vec<f32> = sorted.iter().filter_map(|(i, w)| w.map(|w| w - cy[*i])).collect();
        if !off.is_empty() {
            let shift = off.iter().sum::<f32>() / off.len() as f32;
            for (i, _) in &sorted {
                cy[*i] += shift;
            }
        }
        *list = sorted.into_iter().map(|(i, _)| i).collect();
    }
    let lo = (0..n).map(|i| cy[i] - h[i] / 2.0).fold(f32::MAX, f32::min);
    let hi = (0..n).map(|i| cy[i] + h[i] / 2.0).fold(f32::MIN, f32::max);
    let tallest = (hi - lo).max(NODE_H);
    // what each column completes, below it
    let captions: Vec<Vec<(String, bool)>> =
        steps.iter().map(|s| s.missions.iter().map(|(_, n, g)| (n.clone(), *g)).collect()).chain(std::iter::once(Vec::new())).collect();
    let caption_h = captions.iter().map(|c| c.len()).max().unwrap_or(0) as f32 * CAPTION + 22.0;
    let top_h = 20.0;
    let w = cols as f32 * COL_W + (cols - 1) as f32 * GAP;
    let (area, _) = ui.allocate_exact_size(vec2(w.max(ui.available_width()), top_h + tallest + caption_h), Sense::hover());
    let painter = ui.painter().clone();
    // the flow in the middle of the box when narrower than it
    let left = area.left() + ((area.width() - w) / 2.0).max(0.0);
    let y0 = area.top() + top_h - lo;
    let rects: Vec<Rect> = (0..n)
        .map(|i| Rect::from_center_size(pos2(left + col_of[i] as f32 * (COL_W + GAP) + COL_W / 2.0, y0 + cy[i]), vec2(COL_W, h[i])))
        .collect();
    // the lines first (under the boxes): boxes leaving for the same boxes join in a knot between the columns
    let line = p.gold.gamma_multiply(0.55);
    let is_pass = |i: usize| matches!(node[i], Node::Pass);
    let start = |i: usize| pos2(rects[i].right(), rects[i].center().y);
    let end =
        |i: usize| if is_pass(i) { pos2(rects[i].left(), rects[i].center().y) } else { pos2(rects[i].left() - 3.0, rects[i].center().y) };
    let mut done: Vec<usize> = Vec::new();
    for &(_, b) in &segs {
        if done.contains(&b) {
            continue;
        }
        let from: Vec<usize> = segs.iter().filter(|s| s.1 == b).map(|s| s.0).collect();
        // every box with these same boxes before it
        let group: Vec<usize> = ids[col_of[b]]
            .iter()
            .copied()
            .filter(|&t| {
                let mut f: Vec<usize> = segs.iter().filter(|s| s.1 == t).map(|s| s.0).collect();
                let mut g = from.clone();
                f.sort_unstable();
                g.sort_unstable();
                f == g
            })
            .collect();
        done.extend(&group);
        if from.len() == 1 {
            for &t in &group {
                curve(&painter, start(from[0]), end(t), line);
            }
        } else {
            let kx = rects[from[0]].right() + GAP / 2.0;
            let ky = from.iter().map(|&a| rects[a].center().y).sum::<f32>() / from.len() as f32;
            let knot = pos2(kx, ky);
            for &a in &from {
                curve(&painter, start(a), knot, line);
            }
            for &t in &group {
                curve(&painter, knot, end(t), line);
            }
            painter.circle_filled(knot, 4.0, p.gold);
        }
        for &t in &group {
            if !is_pass(t) {
                arrow(&painter, end(t), line);
            }
        }
    }
    for i in (0..n).filter(|&i| is_pass(i)) {
        let r = rects[i];
        painter.line_segment([pos2(r.left(), r.center().y), pos2(r.right(), r.center().y)], Stroke::new(2.0, line));
    }
    // dashed: from a fame bonus to the dungeons of its set the route runs further on (their runs count for it there)
    for b in 0..n {
        let Node::Bonus(bt) = &node[b] else { continue };
        for d in 0..n {
            let Node::Dungeon(dd) = &node[d] else { continue };
            if col_of[d] <= col_of[b] || !dd.keys.contains(&bt.key) {
                continue;
            }
            let (a, z) = (rects[b], rects[d]);
            let from = pos2(a.right(), a.top() + a.height() * 0.78);
            let to = pos2(z.left() - 3.0, z.top() + z.height() * 0.78);
            let dx = (to.x - from.x) * 0.5;
            let pts: Vec<Pos2> = (0..=32)
                .map(|i| {
                    let t = i as f32 / 32.0;
                    let u = 1.0 - t;
                    let (c1, c2) = (pos2(from.x + dx, from.y), pos2(to.x - dx, to.y));
                    (from.to_vec2() * (u * u * u)
                        + c1.to_vec2() * (3.0 * u * u * t)
                        + c2.to_vec2() * (3.0 * u * t * t)
                        + to.to_vec2() * (t * t * t))
                        .to_pos2()
                })
                .collect();
            painter.extend(Shape::dashed_line(&pts, Stroke::new(1.5, line), 5.0, 4.0));
            arrow(&painter, to, line);
        }
    }
    // dotted: the runs of a box that count for a difficulty another mission asks for (in the same column)
    let rating = |name: &str| data.difficulty.get(name).copied();
    for col in &ids {
        for &t in col {
            let Node::Range(task) = &node[t] else { continue };
            if task.covered <= 0 {
                continue;
            }
            let within = |r: f64| r >= task.low - 1e-9 && r <= task.high + 1e-9;
            for &s in col {
                let counts = match &node[s] {
                    Node::Dungeon(d) => rating(&d.name).is_some_and(within),
                    Node::Range(o) => s != t && o.mission != task.mission && within(o.low) && within(o.high),
                    _ => false,
                };
                if counts {
                    let (a, b) = (rects[s], rects[t]);
                    let from = pos2(a.right(), a.top() + a.height() * if b.center().y > a.center().y { 0.72 } else { 0.28 });
                    let to = pos2(b.right() + 2.0, b.top() + b.height() * if b.center().y > a.center().y { 0.28 } else { 0.72 });
                    dotted(&painter, from, to, line);
                }
            }
        }
    }
    // the first column: what to do now
    jtext::draw(&painter, pos2(left, area.top()), Align2::LEFT_TOP, "NOW", &crate::theme::head(14.0), fixed::GREEN);
    let mut untrack = None;
    for i in 0..n {
        let r = rects[i];
        let c = col_of[i];
        let key_of = |mission: &str| steps.get(c).and_then(|s| s.missions.iter().find(|(_, n, _)| n == mission)).map(|(k, _, _)| k.clone());
        match &node[i] {
            Node::Pass => {}
            Node::Bonus(b) => bonus_node(ui, &painter, p, data, icons, r, b, c),
            Node::Dungeon(d) => dungeon_node(ui, &painter, p, data, icons, r, d, c, pool, choices_value),
            Node::Range(t) => {
                boxed(&painter, p, r, c == 0);
                // a stack of the dungeons of that difficulty (the hardest first; in front one the step runs anyway,
                // else the one you run most), all of them on hover
                let rating = |n: &str| data.difficulty.get(n).copied().unwrap_or(0.0);
                let fits = |n: &str| data.difficulty.get(n).is_some_and(|v| *v >= t.low - 1e-9 && *v <= t.high + 1e-9);
                let front: Option<String> = steps
                    .get(c)
                    .and_then(|s| s.dungeons.iter().find(|d| fits(&d.name)).map(|d| d.name.clone()))
                    .or_else(|| pool.iter().find(|n| fits(n)).cloned());
                let mut entries: Vec<Entry> = pool
                    .iter()
                    .filter(|n| fits(n))
                    .map(|n| {
                        let on = front.as_ref() == Some(n);
                        Entry { name: n.clone(), note: trim(rating(n)), picked: on, on, diff: None }
                    })
                    .collect();
                entries.sort_by(|a, b| rating(&b.name).total_cmp(&rating(&a.name)).then(a.name.cmp(&b.name)));
                let ir = Rect::from_center_size(pos2(r.left() + 10.0 + ICON / 2.0, r.center().y), vec2(ICON, ICON));
                let portal = |icons: &mut Icons, name: &str| {
                    data.dungeons.portal_by_name.get(name).and_then(|id| icons.object(ui.ctx(), data, *id, ICON as u32))
                };
                let behind: Vec<&Entry> = entries.iter().filter(|e| Some(&e.name) != front.as_ref()).take(2).collect();
                for (j, e) in behind.iter().enumerate().rev() {
                    if let Some(tx) = portal(icons, &e.name) {
                        let o = 4.0 * (j + 1) as f32;
                        painter.image(tx.id(), ir.translate(vec2(-o, -o)), crate::detail::uv(), Color32::from_gray(140));
                    }
                }
                if let Some(f) = &front
                    && let Some(tx) = portal(icons, f)
                {
                    painter.image(tx.id(), ir.scale_from_center(crate::icons::portal_scale(f)), crate::detail::uv(), Color32::WHITE);
                }
                let shown = RouteDungeon {
                    name: format!("difficulty {}-{} {}", trim(t.low), trim(t.high), t.mission),
                    runs: t.needed,
                    missions: vec![t.mission.clone()],
                    keys: Vec::new(),
                    instead_of: Vec::new(),
                    under: None,
                    fills: Vec::new(),
                    choice: None,
                    alt_of: None,
                };
                let panel_open = entries.len() > 1 && stack_panel(ui, p, data, icons, ir, &shown, &entries, c, "");
                if !panel_open {
                    open_mission(ui, r, ("route-any", c, i), key_of(&t.mission).as_deref());
                }
                let tx = r.left() + 10.0 + ICON + 8.0;
                jtext::draw(
                    &painter,
                    pos2(tx, r.top() + 6.0),
                    Align2::LEFT_TOP,
                    &format!("Difficulty {}–{}", trim(t.low), trim(t.high)),
                    &text(16.0),
                    p.ink,
                );
                let left_runs = t.needed - t.covered;
                // still lacking runs: those to do; else met by the runs dotted into it
                let (runs, run_col, sub, sub_col) = if left_runs > 0 {
                    (left_runs, p.gold, format!("any dungeon · {}", t.mission), fixed::MUTED)
                } else {
                    (t.needed, fixed::MUTED, t.mission.clone(), fixed::GREEN)
                };
                jtext::draw(
                    &painter,
                    pos2(r.right() - 10.0, r.top() + 6.0),
                    Align2::RIGHT_TOP,
                    &format!("×{runs}"),
                    &crate::theme::head(17.0),
                    run_col,
                );
                let sub = widgets::fit(&painter, &sub, &text(13.0), COL_W - ICON - 28.0);
                jtext::draw(&painter, pos2(tx, r.top() + 27.0), Align2::LEFT_TOP, &sub, &text(13.0), sub_col);
                let mut tip = format!("{}: {} dungeons of difficulty {}–{}", t.mission, t.needed, trim(t.low), trim(t.high));
                if t.covered > 0 {
                    tip += &format!("\n{} of them from runs the route has anyway (dotted lines)", t.covered);
                }
                tip += "\nClick: the mission it is for";
                widgets::tip(ui, Rect::from_min_max(pos2(ir.right() + 6.0, r.top()), r.max), ("route-range", c, i), &tip);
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
                widgets::tip(ui, tr, ("route-text", c, i), t);
            }
            Node::Goal(k, name, _) => {
                goal_node(ui, &painter, p, app, icons, r, k, name, rewards.get(*k));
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
    // below each column: the missions its dungeons complete
    for (c, caps) in captions.iter().enumerate() {
        let x = left + c as f32 * (COL_W + GAP);
        let mut y = area.top() + top_h + tallest + 12.0;
        if !caps.is_empty() {
            jtext::draw(&painter, pos2(x, y), Align2::LEFT_TOP, "COMPLETES", &crate::theme::head(12.0), fixed::MUTED);
            y += 16.0;
        }
        for (name, goal) in caps {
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

/// A fame bonus's box: its dungeons left in a stack (hover: all of them), its name, how many.
#[allow(clippy::too_many_arguments)]
fn bonus_node(
    ui: &Ui,
    painter: &egui::Painter,
    p: &Palette,
    data: &lg_gamedata::GameData,
    icons: &mut Icons,
    r: Rect,
    b: &BonusTask,
    col: usize,
) {
    boxed(painter, p, r, col == 0);
    let x = r.left() + 10.0;
    let ir = Rect::from_center_size(pos2(x + ICON / 2.0, r.center().y), vec2(ICON, ICON));
    let rating = |n: &str| data.difficulty.get(n).copied().unwrap_or(0.0);
    let mut entries: Vec<Entry> =
        b.dungeons.iter().map(|n| Entry { name: n.clone(), note: trim(rating(n)), picked: false, on: true, diff: None }).collect();
    entries.sort_by(|a, b| rating(&b.name).total_cmp(&rating(&a.name)).then(a.name.cmp(&b.name)));
    let portal = |icons: &mut Icons, name: &str| {
        crate::fame_bonuses::portal_id(data, name).and_then(|id| icons.object(ui.ctx(), data, id, ICON as u32))
    };
    for (j, e) in entries.iter().skip(1).take(2).enumerate().rev() {
        if let Some(t) = portal(icons, &e.name) {
            let o = 4.0 * (j + 1) as f32;
            painter.image(t.id(), ir.translate(vec2(-o, -o)), crate::detail::uv(), Color32::from_gray(200));
        }
    }
    if let Some(e) = entries.first()
        && let Some(t) = portal(icons, &e.name)
    {
        painter.image(t.id(), ir.scale_from_center(crate::icons::portal_scale(&e.name)), crate::detail::uv(), Color32::WHITE);
    }
    let shown = RouteDungeon {
        name: b.name.clone(),
        runs: b.dungeons.len() as i32,
        missions: vec![b.name.clone()],
        keys: vec![b.key.clone()],
        instead_of: Vec::new(),
        under: None,
        fills: Vec::new(),
        choice: None,
        alt_of: None,
    };
    let panel_open = entries.len() > 1 && stack_panel(ui, p, data, icons, ir, &shown, &entries, col, "");
    let tx = x + ICON + 8.0;
    let f = text(16.0);
    jtext::draw(painter, pos2(tx, r.top() + 6.0), Align2::LEFT_TOP, &widgets::fit(painter, &b.name, &f, COL_W - ICON - 70.0), &f, p.ink);
    jtext::draw(
        painter,
        pos2(r.right() - 10.0, r.top() + 6.0),
        Align2::RIGHT_TOP,
        &format!("×{}", b.dungeons.len()),
        &crate::theme::head(17.0),
        p.gold,
    );
    let sub = "fame bonus · each once".to_string();
    let sf = text(13.0);
    jtext::draw(
        painter,
        pos2(tx, r.top() + 27.0),
        Align2::LEFT_TOP,
        &widgets::fit(painter, &sub, &sf, COL_W - ICON - 28.0),
        &sf,
        fixed::MUTED,
    );
    if !panel_open {
        open_mission(ui, r, ("route-bonus", col, b.name.as_str()), Some(&b.key));
    }
    let rest = Rect::from_min_max(pos2(ir.right() + 6.0, r.top()), r.max);
    let tip = format!("{}: complete each once on this character\n{}\nClick: the fame bonus", b.name, b.dungeons.join(", "));
    widgets::tip(ui, rest, ("route-bonus-tip", col, b.name.as_str()), &tip);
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
    /// Its difficulty, shown under the rest (the options of a one-of-several).
    diff: Option<f64>,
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
        choice_entries(c, data)
    } else if let Some((lo, hi)) = d.fills.first() {
        let rating = |n: &str| data.difficulty.get(n).copied().unwrap_or(0.0);
        let mut all: Vec<&String> = pool.iter().filter(|n| rating(n) >= lo - 1e-9 && rating(n) <= hi + 1e-9).collect();
        if !all.contains(&&d.name) {
            all.push(&d.name);
        }
        all.sort_by(|a, b| rating(b).total_cmp(&rating(a)).then(a.cmp(b)));
        all.into_iter()
            .map(|n| Entry { name: n.clone(), note: trim(rating(n)), picked: *n == d.name, on: *n == d.name, diff: None })
            .collect()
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
        (format!("counts for {}", d.missions.join(" + ")), fixed::MUTED)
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
fn choice_entries(c: &quest_route::Choice, data: &lg_gamedata::GameData) -> Vec<Entry> {
    c.options
        .iter()
        .map(|(n, left, asked)| Entry {
            name: n.clone(),
            note: format!("{}/{}", asked - left, asked),
            picked: c.picked.contains(n),
            on: c.shown.contains(n),
            diff: data.difficulty.get(n).copied().filter(|d| *d > 0.0),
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
    let panel_open = stack_panel(ui, p, data, icons, column, d, &choice_entries(c, data), col, choices_value);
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
    // a line more under each for the difficulties
    let row_h = CELL + 12.0 + if entries.iter().any(|e| e.diff.is_some()) { 16.0 } else { 0.0 };
    let (w, h) = (cols as f32 * CELL + 16.0, rows as f32 * row_h + 12.0);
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
            let cell = Rect::from_min_size(pos2(area.left() + 8.0 + c * CELL, area.top() + 8.0 + rw * row_h), vec2(CELL, row_h));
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
            if let Some(dv) = en.diff {
                // its difficulty, in a small frame as the route's difficulty boxes
                let dr = Rect::from_center_size(pos2(icon_c.x, cell.top() + CELL + 21.0), vec2(30.0, 14.0));
                painter.rect_stroke(dr, 3.0, Stroke::new(1.0, p.gold.gamma_multiply(if en.on { 0.9 } else { 0.5 })), StrokeKind::Inside);
                jtext::draw(
                    &painter,
                    dr.center(),
                    Align2::CENTER_CENTER,
                    &trim(dv),
                    &text(11.0),
                    if en.on { p.gold } else { fixed::MUTED },
                );
            }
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

/// A dashed line bowing out to the right of a column, an arrow pointing back into the box at its end.
fn dotted(painter: &egui::Painter, a: Pos2, b: Pos2, color: Color32) {
    let bow = 22.0 + ((b.y - a.y).abs() * 0.08).min(12.0);
    let (c1, c2) = (pos2(a.x + bow, a.y), pos2(b.x + bow, b.y));
    let pts: Vec<Pos2> = (0..=24)
        .map(|i| {
            let t = i as f32 / 24.0;
            let u = 1.0 - t;
            (a.to_vec2() * (u * u * u) + c1.to_vec2() * (3.0 * u * u * t) + c2.to_vec2() * (3.0 * u * t * t) + b.to_vec2() * (t * t * t))
                .to_pos2()
        })
        .collect();
    painter.extend(Shape::dashed_line(&pts, Stroke::new(2.0, color), 5.0, 4.0));
    painter.add(Shape::convex_polygon(vec![b, pos2(b.x + 8.0, b.y - 5.0), pos2(b.x + 8.0, b.y + 5.0)], color, Stroke::NONE));
}

fn arrow(painter: &egui::Painter, tip: Pos2, color: Color32) {
    painter.add(Shape::convex_polygon(vec![tip, pos2(tip.x - 8.0, tip.y - 5.0), pos2(tip.x - 8.0, tip.y + 5.0)], color, Stroke::NONE));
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
fn goal_rewards(app: &App, steps: &[Step], now_s: i64) -> std::collections::HashMap<String, GoalReward> {
    let views = app.missions.views(now_s);
    let by: std::collections::HashMap<String, &lg_app::missions::Mission> =
        views.iter().flat_map(|(s, l)| l.iter().map(move |v| (format!("{}:{}", s.id, v.mission.id), v.mission))).collect();
    let after: std::collections::HashMap<&String, &String> = steps.iter().flat_map(|s| s.after.iter()).collect();
    let finished: Vec<&String> = steps.iter().flat_map(|s| s.finished.iter()).collect();
    let name_of: std::collections::HashMap<&String, &String> =
        steps.iter().flat_map(|s| s.missions.iter().map(|(k, n, _)| (k, n))).collect();
    let goals: Vec<&String> = steps.iter().flat_map(|s| s.missions.iter()).filter(|m| m.2).map(|m| &m.0).collect();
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
            let done = name_of.get(k).is_some_and(|n| finished.contains(n));
            if !other_goal
                && !done
                && taken.insert(k.clone())
                && let Some(m) = by.get(k)
            {
                add_rewards(&mut r, m, k);
                r.missions.push(name_of.get(k).map_or_else(|| k.clone(), |n| n.to_string()));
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
fn parse_bonus(t: &str) -> (f64, i64) {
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

#[cfg(test)]
mod tests {
    #[test]
    fn reads_a_fame_bonus() {
        assert_eq!(super::parse_bonus("+7.5%, +3,000 Fame"), (7.5, 3000));
        assert_eq!(super::parse_bonus("+25%, +10,000 Fame"), (25.0, 10000));
        assert_eq!(super::parse_bonus("+2.5%, +100 Fame"), (2.5, 100));
    }
}
