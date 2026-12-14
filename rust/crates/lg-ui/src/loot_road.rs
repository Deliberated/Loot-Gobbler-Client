//! The loot road (the Playbag's "Farming loot" viewpoint): one character at a time, or all of them together (as far
//! as the focus lets them in), its dungeons whose loot was kept as branches of a horizontal tree through its runs,
//! every drop above the run it came in (kept ones framed, with where they went), and at each branch's end why it
//! stopped.

use crate::theme::{Palette, fixed};
use crate::widgets::{self, text};
use egui::{Align2, Color32, Rect, Sense, Stroke, Ui, pos2, vec2};
use lg_app::App;
use lg_app::loot_road::{Branch, End, Road};

/// The setting keeping the character shown (its id, or `ALL`).
const CHAR_KEY: &str = "lootRoadChar";
/// Every character together.
const ALL: &str = "all";
/// The setting keeping whether the dungeons with nothing kept get branches too.
const SINGLES_KEY: &str = "lootRoadSingles";
/// The setting keeping whether every character's chip shows (else the ones played last).
const ALL_KEY: &str = "lootRoadAll";
/// The characters' chips shown before "+N more".
const CHIPS: usize = 12;
/// The picker chips: their height and the faces in them.
const CHIP_H: f32 = 40.0;
const FACE: f32 = 30.0;
/// The dungeon names' column.
const NAMES_W: f32 = 170.0;
/// How far right of the one it is entered from a sub-dungeon's portal sits.
const INDENT: f32 = 24.0;
/// The extra room before a dungeon that starts a chain of its own.
const CHAIN_GAP: f32 = 14.0;
/// Room right of the last run for the branches' end words.
const END_W: f32 = 380.0;
/// Runs narrower than this get no circles of their own (only the branch's first and last do).
const MIN_STEP: f32 = 7.0;
const ROW_H: f32 = 40.0;
/// Where the character's line runs, from the top.
const LINE_Y: f32 = 18.0;
const ICON: f32 = 26.0;
const PORTAL: f32 = 20.0;

/// The colour of a branch, by how it ended.
fn colour(p: &Palette, end: End) -> Color32 {
    match end {
        End::Got { .. } => p.gold,
        End::Going => fixed::GREEN,
        End::Nothing => crate::radar::mix(p.ink_muted, fixed::RED, 0.3),
        End::Once => p.ink_muted,
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", n, if n == 1 { one } else { many })
}

/// The words at a branch's end.
fn end_words(app: &App, end: End) -> String {
    let name = |id: i32| app.world.data().items.item(id).map_or(format!("Item {id}"), |i| i.name.clone());
    match end {
        End::Got { item, after: 0 } => format!("stopped: got {}", name(item)),
        End::Got { item, after } => format!("got {}, then {} more", name(item), plural(after, "run", "runs")),
        End::Going => "still farming".into(),
        End::Nothing => "stopped, nothing new".into(),
        End::Once => "just once".into(),
    }
}

/// The section: the character picker, the road, the legend.
pub fn section(ui: &mut Ui, p: &Palette, app: &App, props: &lg_app::properties::Properties, icons: &mut crate::icons::Icons) {
    let roads = &app.loot_roads.roads;
    if roads.is_empty() {
        widgets::muted(ui, "Run some dungeons with a character to see its loot road here.");
        return;
    }
    let scope = Scope::of(app, props);
    // the characters by how many dungeons they ran, the most first (the latest played first among equals)
    let mut mine: Vec<&Road> = roads.iter().filter(|r| scope.chars.as_ref().is_none_or(|c| c.contains(&r.char_id))).collect();
    mine.sort_by_key(|r| std::cmp::Reverse(r.runs));
    // a character in focus: only its road; else every character together unless one is picked (and still among
    // those the focus lets in)
    let picked = scope.char_id.or_else(|| props.get(CHAR_KEY).and_then(|v| v.parse::<i32>().ok()));
    let chosen = picked.and_then(|id| mine.iter().copied().find(|r| r.char_id == id));
    let merged;
    let road: &Road = match chosen {
        Some(r) => r,
        None => {
            merged = app.merged_loot_road(&scope.key, &|v, c| scope.keeps(v, c));
            &merged
        }
    };
    let singles = props.get(SINGLES_KEY) == Some("true");
    let all = props.get(ALL_KEY) == Some("true");
    pickers(ui, p, app, icons, &mine, chosen.map(|r| r.char_id), singles, all, scope.char_id.is_some());
    if road.runs == 0 {
        ui.add_space(10.0);
        widgets::muted(ui, "No dungeons run in the focus.");
        return;
    }
    ui.add_space(10.0);
    let n = road.runs.max(1);
    let room = ui.available_width();
    // every run in the window's width, however many
    let step = ((room - NAMES_W - END_W) / n as f32).max(0.1);
    draw(ui, p, app, icons, road, singles, step, room);
    ui.add_space(6.0);
    legend(ui, p);
}

/// What the focus lets into the road of every character together: a character's runs, a period's, or those with a
/// player; else all.
struct Scope {
    /// Names it, for the road's cache.
    key: String,
    /// The characters it lets in (None: all).
    chars: Option<std::collections::HashSet<i32>>,
    char_id: Option<i32>,
    period: Option<crate::focus::Period>,
    /// The runs with the player in focus (by their start).
    with: Option<std::collections::HashSet<i64>>,
}

impl Scope {
    fn of(app: &App, props: &lg_app::properties::Properties) -> Scope {
        let mut s = Scope { key: String::new(), chars: None, char_id: None, period: None, with: None };
        if let Some(c) = crate::focus::focused_char(app, props) {
            s.key = format!("char:{}", c.char_id);
            s.char_id = Some(c.char_id);
        } else if let Some(per) = crate::focus::focused_period(props) {
            s.key = format!("period:{}", per.text());
            s.period = Some(per);
        } else if let Some(m) = crate::focus::focused_mate(props) {
            let key = m.to_lowercase();
            s.key = format!("mate:{key}");
            s.with = Some(
                app.dps_history
                    .runs
                    .iter()
                    .filter(|r| r.bosses.iter().flat_map(|b| &b.players).any(|pl| !pl.me && pl.name.to_lowercase() == key))
                    .map(|r| r.start)
                    .collect(),
            );
        } else {
            return s;
        }
        // the characters with any run let in
        let vs = &app.dungeon_visits;
        let ids = vs
            .visits
            .iter()
            .filter(|v| !v.hidden)
            .chain(vs.current.as_ref())
            .filter_map(|v| v.character(&app.characters).filter(|&c| s.keeps(v, c)));
        s.chars = Some(ids.collect());
        s
    }

    fn keeps(&self, v: &lg_app::dungeon_visits::Visit, char_id: i32) -> bool {
        self.char_id.is_none_or(|c| c == char_id)
            && self.period.is_none_or(|p| p.holds(v.start))
            && self.with.as_ref().is_none_or(|w| w.contains(&v.run_start))
    }
}

/// Every character together, then the characters as chips (class picture, class, runs), and the switch for the
/// dungeons with nothing kept.
#[allow(clippy::too_many_arguments)]
fn pickers(
    ui: &mut Ui,
    p: &Palette,
    app: &App,
    icons: &mut crate::icons::Icons,
    roads: &[&Road],
    on: Option<i32>,
    singles: bool,
    all: bool,
    focused: bool,
) {
    let data = app.world.data();
    let f = text(19.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        // every character together: the latest ones' pictures overlapping
        // with a character in focus: every character's runs, and a click ends the focus
        {
            let everyone: Vec<&Road> = if focused { app.loot_roads.roads.iter().collect() } else { roads.to_vec() };
            let runs: usize = everyone.iter().map(|r| r.runs).sum();
            let label = format!("All characters - {}", plural(runs, "run", "runs"));
            let faces: Vec<_> = everyone
                .iter()
                .take(3)
                .filter_map(|r| app.characters.get(r.char_id))
                .filter_map(|c| icons.skin(ui.ctx(), data, if c.skin > 0 { c.skin } else { c.class_type }, c.tex1, c.tex2, FACE as u32))
                .collect();
            let fw = FACE + 14.0 * faces.len().saturating_sub(1) as f32;
            let tw = ui.painter().layout_no_wrap(label.clone(), f.clone(), p.ink).size().x;
            let (rect, resp) = ui.allocate_exact_size(vec2(tw + fw + 32.0, CHIP_H), Sense::click());
            let lit = on.is_none();
            let hover = resp.hovered() && !lit;
            let painter = ui.painter();
            painter.rect_filled(
                rect,
                CHIP_H / 2.0,
                if lit {
                    p.gold
                } else if hover {
                    p.gold.gamma_multiply(0.15)
                } else {
                    p.header
                },
            );
            painter.rect_stroke(rect, CHIP_H / 2.0, Stroke::new(1.0, if lit { p.gold } else { p.line }), egui::StrokeKind::Inside);
            for (i, t) in faces.iter().enumerate().rev() {
                let r = Rect::from_min_size(pos2(rect.left() + 12.0 + 14.0 * i as f32, rect.center().y - FACE / 2.0), vec2(FACE, FACE));
                painter.image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            let ink = if lit { p.on_accent } else { p.ink_soft };
            crate::jtext::draw(painter, pos2(rect.left() + fw + 20.0, rect.center().y), Align2::LEFT_CENTER, &label, &f, ink);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !lit {
                if focused {
                    crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(crate::focus::KEY.into(), String::new()));
                }
                crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(CHAR_KEY.into(), ALL.into()));
            }
        }
        // the living characters, then the dead ones, each the most runs first (and the one shown even if not among the
        // first chips), a line between the groups
        let alive = |r: &&Road| app.characters.get(r.char_id).is_some_and(|c| c.alive);
        let ordered: Vec<&Road> = roads.iter().copied().filter(alive).chain(roads.iter().copied().filter(|r| !alive(r))).collect();
        let shown: Vec<&Road> =
            ordered.iter().enumerate().filter(|(i, r)| all || *i < CHIPS || Some(r.char_id) == on).map(|(_, r)| *r).collect();
        let more = roads.len() - shown.len();
        // the group of the chip before: 0 every character together, 1 living, 2 dead
        let mut group: Option<u8> = Some(0);
        for r in shown {
            let g = if alive(&r) { 1 } else { 2 };
            if group.is_some_and(|before| before != g) {
                separator(ui, p);
            }
            group = Some(g);
            let c = app.characters.get(r.char_id);
            let lit = Some(r.char_id) == on;
            if char_chip(ui, p, icons, data, c, &plural(r.runs, "run", "runs"), lit, &f) {
                crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(CHAR_KEY.into(), r.char_id.to_string()));
            }
        }
        // the rest of the characters, or fewer again
        // only when there are more than the chips shown at first
        if roads.len() > CHIPS && (more > 0 || all) {
            let label = if all { "Fewer".to_string() } else { format!("+{more} more") };
            if chip(ui, p, &label, &f) {
                crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(ALL_KEY.into(), (!all).to_string()));
            }
        }
        // the switch for the dungeons with nothing kept
        let label = if singles { "Hide dungeons with nothing kept" } else { "Show dungeons with nothing kept" };
        if chip(ui, p, label, &f) {
            crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(SINGLES_KEY.into(), (!singles).to_string()));
        }
    });
}

/// An outlined chip with words; true when clicked.
/// A character's chip: its picture (a halo when dead), class and `what` ("Druid - 12 runs"), gold when `lit`. True
/// when clicked while not lit.
#[allow(clippy::too_many_arguments)]
pub(crate) fn char_chip(
    ui: &mut Ui,
    p: &Palette,
    icons: &mut crate::icons::Icons,
    data: &lg_gamedata::GameData,
    c: Option<&lg_app::characters::Char>,
    what: &str,
    lit: bool,
    f: &egui::FontId,
) -> bool {
    let name = c.map_or("Character".to_string(), |c| c.class_name.clone());
    let dead = c.is_some_and(|c| !c.alive);
    let label = format!("{name} - {what}");
    let tex = c.and_then(|c| icons.skin(ui.ctx(), data, if c.skin > 0 { c.skin } else { c.class_type }, c.tex1, c.tex2, FACE as u32));
    let tw = ui.painter().layout_no_wrap(label.clone(), f.clone(), p.ink).size().x;
    let (rect, resp) = ui.allocate_exact_size(vec2(tw + FACE + 34.0, CHIP_H), Sense::click());
    let hover = resp.hovered() && !lit;
    let painter = ui.painter();
    let ground = if lit {
        p.gold
    } else if hover {
        p.gold.gamma_multiply(0.15)
    } else {
        p.header
    };
    painter.rect_filled(rect, CHIP_H / 2.0, ground);
    painter.rect_stroke(rect, CHIP_H / 2.0, Stroke::new(1.0, if lit { p.gold } else { p.line }), egui::StrokeKind::Inside);
    if let Some(t) = &tex {
        let r = Rect::from_center_size(pos2(rect.left() + 12.0 + FACE / 2.0, rect.center().y + 2.0), vec2(FACE, FACE));
        if dead {
            crate::playbag::halo(painter, r, 0.6);
        }
        painter.image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    let ink = if lit {
        p.on_accent
    } else if dead {
        p.ink_muted
    } else {
        p.ink_soft
    };
    crate::jtext::draw(painter, pos2(rect.left() + FACE + 20.0, rect.center().y), Align2::LEFT_CENTER, &label, f, ink);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !lit
}

/// A thin upright line between groups of chips.
pub(crate) fn separator(ui: &mut Ui, p: &Palette) {
    let (r, _) = ui.allocate_exact_size(vec2(9.0, CHIP_H), Sense::hover());
    ui.painter().line_segment([pos2(r.center().x, r.top() + 4.0), pos2(r.center().x, r.bottom() - 4.0)], Stroke::new(1.5, p.line));
}

pub(crate) fn chip(ui: &mut Ui, p: &Palette, label: &str, f: &egui::FontId) -> bool {
    let tw = ui.painter().layout_no_wrap(label.into(), f.clone(), p.ink).size().x;
    let (rect, resp) = ui.allocate_exact_size(vec2(tw + 28.0, CHIP_H), Sense::click());
    let painter = ui.painter();
    let hover = resp.hovered();
    painter.rect_stroke(rect, CHIP_H / 2.0, Stroke::new(1.0, if hover { p.gold } else { p.line }), egui::StrokeKind::Inside);
    crate::jtext::draw(painter, rect.center(), Align2::CENTER_CENTER, label, f, if hover { p.gold_hover } else { p.ink_muted });
    resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// The road itself.
#[allow(clippy::too_many_arguments)]
fn draw(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, road: &Road, singles: bool, step: f32, width: f32) {
    let data = app.world.data();
    // the dungeons with nothing kept as branches too, if asked
    let extra: Vec<&Branch> = if singles { road.others.iter().collect() } else { Vec::new() };
    // those go in by their first run, between the roots (a root and its sub-dungeons stay together)
    let mut rows: Vec<&Branch> = Vec::new();
    let mut pending: Vec<&Branch> = extra;
    for b in &road.branches {
        if b.depth == 0 {
            while pending.first().is_some_and(|s| s.runs[0] < b.runs[0]) {
                rows.push(pending.remove(0));
            }
        }
        rows.push(b);
    }
    rows.extend(pending);
    // each forge's result goes in a row of its own right under the lowest branch its drops came from
    let row_of = |bi: usize| rows.iter().position(|b| std::ptr::eq(*b, &road.branches[bi]));
    let anchors: Vec<usize> =
        road.crafts.iter().map(|c| c.from.iter().filter_map(|&(bi, _)| row_of(bi)).max().unwrap_or(rows.len().saturating_sub(1))).collect();
    let forge_after: std::collections::BTreeSet<usize> = anchors.iter().copied().collect();
    // more room before each chain (a dungeon not entered from one above it) than between a chain's own rows
    let starts_before = |k: usize| rows[..k].iter().skip(1).filter(|b| b.depth == 0).count() + usize::from(k > 0 && rows[k].depth == 0);
    let chain_room = |k: usize| starts_before(k) as f32 * CHAIN_GAP;
    let height = LINE_Y + 28.0 + (rows.len() + forge_after.len()) as f32 * ROW_H + rows.len().checked_sub(1).map_or(0.0, chain_room) + 24.0;
    let (r, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let painter = ui.painter_at(r);
    let x = |run: usize| r.left() + NAMES_W + (run as f32 + 0.5) * step;
    let line_y = r.top() + LINE_Y;
    let f = text(18.0);
    let small = text(15.0);
    // the character's line, its runs' start dates under it at each new day
    let last_x = x(road.runs.saturating_sub(1));
    painter.line_segment([pos2(r.left() + NAMES_W - 6.0, line_y), pos2(last_x + 10.0, line_y)], Stroke::new(4.0, p.ink_soft));
    let who = match road.char_id {
        0 => "Your".to_string(),
        id => format!("{}'s", app.characters.get(id).map_or("Character".to_string(), |c| c.class_name.clone())),
    };
    crate::jtext::draw(&painter, pos2(r.left() + NAMES_W - 16.0, line_y), Align2::RIGHT_CENTER, &format!("{who} runs"), &f, p.ink_soft);
    if !singles {
        for b in &road.others {
            let tip = format!("{}, {}: nothing of its loot kept", b.dungeon, plural(b.runs.len(), "run", "runs"));
            for &run in &b.runs {
                let c = pos2(x(run), line_y);
                painter.circle_filled(c, 3.0, p.ink_muted);
                widgets::quick_tip(ui, Rect::from_center_size(c, vec2(8.0, 12.0)), ("other", run), &tip);
            }
        }
    }
    // where each row is, for the forks
    let mut ys: Vec<f32> = Vec::new();
    let index_of = |b: &Branch| road.branches.iter().position(|o| std::ptr::eq(o, b));
    let mut y_of_branch: Vec<Option<f32>> = vec![None; road.branches.len()];
    // where each branch's portal sits in the names' column, for its sub-dungeons' elbows: (centre, half its height)
    let mut portal_at: Vec<Option<(egui::Pos2, f32)>> = vec![None; road.branches.len()];
    for (k, b) in rows.iter().enumerate() {
        let below = forge_after.range(..k).count();
        let y = line_y + 28.0 + (k + below) as f32 * ROW_H + chain_room(k) + ROW_H / 2.0 + 6.0;
        ys.push(y);
        if let Some(i) = index_of(b) {
            y_of_branch[i] = Some(y);
        }
    }
    // where each drop's picture is, for the forge's lines: (branch, drop) -> its rectangle
    let mut drop_at: std::collections::HashMap<(usize, usize), Rect> = std::collections::HashMap::new();
    for (k, b) in rows.iter().enumerate() {
        let y = ys[k];
        let bi = index_of(b);
        let col = colour(p, b.end);
        let x0 = x(b.runs[0]);
        let x1 = x(*b.runs.last().expect("a run"));
        // the fork: off the parent's branch, else a mark on the character's line and dots over to the name
        match b.parent.and_then(|i| y_of_branch[i]) {
            Some(py) => {
                let fx = x0 - 14.0;
                let pts = vec![pos2(fx, py), pos2(fx, y - 6.0), pos2(fx + 2.0, y - 1.5), pos2(fx + 6.0, y), pos2(x0, y)];
                painter.add(egui::Shape::line(pts, Stroke::new(2.5, col)));
            }
            None => {
                painter.circle_filled(pos2(x0, line_y), 4.5, col);
                let mut dx = r.left() + NAMES_W - 6.0;
                while dx < x0 - 8.0 {
                    painter.circle_filled(pos2(dx, y), 0.9, p.line);
                    dx += 7.0;
                }
            }
        }
        // no name: its portal and how often; a sub-dungeon's under the middle of the one it is entered from, an elbow
        // leading over to it (the name in the portal's tooltip)
        let parent_at = b.parent.and_then(|i| portal_at[i]);
        let cx = match parent_at {
            Some((pc, _)) => pc.x + INDENT,
            None => r.left() + 8.0 + PORTAL / 2.0,
        };
        let pid = crate::fame_bonuses::portal_id(data, &b.dungeon);
        let (tex, s) = match pid.and_then(|id| icons.portal(ui.ctx(), data, id, PORTAL)) {
            Some((t, k)) => (Some(t), PORTAL * k),
            None => (None, PORTAL),
        };
        let pr = Rect::from_center_size(pos2(cx, y), vec2(s, s));
        if let Some((pc, half)) = parent_at {
            painter.add(egui::Shape::line(
                vec![pos2(pc.x, pc.y + half + 3.0), pos2(pc.x, y), pos2(pr.left() - 3.0, y)],
                Stroke::new(1.5, p.ink_muted),
            ));
        }
        if let Some(t) = tex {
            painter.image(t.id(), pr, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        if let Some(bi) = bi {
            portal_at[bi] = Some((pr.center(), s / 2.0));
        }
        let count_r = crate::jtext::draw(
            &painter,
            pos2(pr.right() + 4.0, y + 1.0),
            Align2::LEFT_CENTER,
            &format!("×{}", b.runs.len()),
            &small,
            p.ink_muted,
        );
        widgets::quick_tip(ui, pr.union(count_r), ("road-name", k), &format!("{}: {}", b.dungeon, plural(b.runs.len(), "run", "runs")));
        // the branch through its runs
        painter.line_segment([pos2(x0, y), pos2(x1, y)], Stroke::new(if b.runs.len() > 1 { 4.0 } else { 2.0 }, col));
        for (j, &run) in b.runs.iter().enumerate() {
            if step >= MIN_STEP || j == 0 || j + 1 == b.runs.len() {
                painter.circle(pos2(x(run), y), 3.5, p.header, Stroke::new(2.0, col));
            }
        }
        widgets::tip(ui, Rect::from_min_max(pos2(x0 - 4.0, y - 6.0), pos2(x1 + 4.0, y + 6.0)), ("branch", k), &branch_tip(app, b));
        // the drops above their runs; those that would overlap in one stack (opened by hovering it)
        let mut stacks: Vec<(f32, Vec<usize>)> = Vec::new();
        for (di, d) in b.drops.iter().enumerate() {
            match stacks.last_mut() {
                Some((sx, list)) if x(d.run) < *sx + ICON + 2.0 => list.push(di),
                _ => stacks.push((x(d.run), vec![di])),
            }
        }
        for (sx, list) in &stacks {
            let ir = Rect::from_center_size(pos2(*sx, y - ICON / 2.0 - 7.0), vec2(ICON, ICON));
            if let Some(bi) = bi {
                for &di in list {
                    drop_at.insert((bi, di), ir);
                }
            }
            let stop_of = |d: &lg_app::loot_road::Drop| matches!(b.end, End::Got { item, .. } if item == d.item) && d.new;
            // in front: the one that ended it, else an equipped one, else a kept one, else the latest
            let front = list
                .iter()
                .copied()
                .find(|&di| stop_of(&b.drops[di]))
                .or_else(|| list.iter().copied().find(|&di| b.drops[di].worn.is_some()))
                .or_else(|| list.iter().copied().find(|&di| b.drops[di].kept()))
                .unwrap_or(list[list.len() - 1]);
            if list.len() > 1 {
                // the mist when any of it was equipped, then up to two more behind, greyed
                if list.iter().any(|&di| b.drops[di].kept()) {
                    widgets::golden_mist(&painter, ir.center() - vec2(2.0, 2.0), ICON * 0.6);
                }
                for (n, &di) in list.iter().filter(|&&di| di != front).take(2).enumerate().collect::<Vec<_>>().into_iter().rev() {
                    let br = ir.translate(-vec2(3.0, 3.0) * (n + 1) as f32);
                    if let Some(t) = icons.object(ui.ctx(), data, b.drops[di].item, ICON as u32) {
                        painter.image(t.id(), br.shrink(1.0), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::from_gray(120));
                    }
                }
            }
            draw_drop(ui, &painter, p, app, icons, ir, &b.drops[front], stop_of(&b.drops[front]), list.len() == 1);
            if list.len() > 1 {
                // how many, in the top left corner
                let c = ir.left_top() + vec2(-3.0, -3.0);
                painter.circle(c, 7.5, p.gold, Stroke::new(1.0, p.header));
                crate::jtext::draw(&painter, c + vec2(0.0, 0.5), Align2::CENTER_CENTER, &list.len().to_string(), &text(12.0), p.on_accent);
                let entries: Vec<(&lg_app::loot_road::Drop, bool, Vec<Vec<(String, Option<Color32>, bool)>>)> =
                    list.iter().map(|&di| (&b.drops[di], stop_of(&b.drops[di]), drop_lines(app, p, road, b, &b.drops[di]))).collect();
                drop_stack_panel(ui, p, app, icons, ir.expand(6.0), ("loot-stack", k, *sx as i32), &entries);
            } else {
                let d = &b.drops[front];
                widgets::rich_tip(ui, ir, ("drop", k, d.run, d.item, d.at), &drop_lines(app, p, road, b, d));
                widgets::item_link(ui, data, ir, d.item);
            }
        }
        // why it ended
        let words = end_words(app, b.end);
        let mut ex = x1 + 14.0;
        if b.end == End::Going {
            painter.add(egui::Shape::convex_polygon(
                vec![pos2(x1 + 8.0, y - 5.0), pos2(x1 + 15.0, y), pos2(x1 + 8.0, y + 5.0)],
                col,
                Stroke::NONE,
            ));
            ex += 8.0;
        }
        crate::jtext::draw(&painter, pos2(ex, y), Align2::LEFT_CENTER, &words, &f, col);
    }
    // the forge's rows: what it made, under the drops that went in, with lines from them
    for &after in &forge_after {
        let y = ys[after] + ROW_H;
        crate::jtext::draw(&painter, pos2(r.left() + NAMES_W - 16.0, y), Align2::RIGHT_CENTER, "Forged", &small, p.gold);
    }
    {
        // each as an equation: what went in (each with its dungeon's portal) + ... = what it made, its result under the
        // last of its drops; side by side where several come close
        const SIGN: f32 = 18.0;
        let mut taken: Vec<(usize, f32, f32)> = Vec::new();
        let name = |id: i32| data.items.item(id).map_or(format!("Item {id}"), |i| i.name.clone());
        for (k, c) in road.crafts.iter().enumerate() {
            let after = anchors[k];
            let y = ys[after] + ROW_H;
            // what went in: the road's drops (with their dungeon and picture there), then any other
            let mut parts: Vec<(i32, Option<&str>, Option<Rect>)> = c
                .from
                .iter()
                .map(|&(bi, di)| {
                    (road.branches[bi].drops[di].item, Some(road.branches[bi].dungeon.as_str()), drop_at.get(&(bi, di)).copied())
                })
                .collect();
            parts.extend(c.others.iter().map(|&i| (i, None, None)));
            let width = parts.len() as f32 * ICON + parts.len() as f32 * SIGN + ICON;
            let mut rx = c.from.iter().filter_map(|f| drop_at.get(f)).map(|dr| dr.center().x).fold(f32::NAN, f32::max);
            if rx.is_nan() {
                rx = x(c.run);
            }
            let mut left = (rx + ICON / 2.0 - width).max(r.left() + NAMES_W);
            while let Some(&(_, _, right)) = taken.iter().find(|&&(a, l, rr)| a == after && left < rr + 8.0 && left + width > l - 8.0) {
                left = right + 12.0;
            }
            taken.push((after, left, left + width));
            let mut at_x = left;
            for (j, &(item, dungeon, from)) in parts.iter().enumerate() {
                let pr = Rect::from_min_size(pos2(at_x, y - ICON / 2.0), vec2(ICON, ICON));
                // a line from its drop on the road
                if let Some(dr) = from {
                    let a = dr.center_bottom() + vec2(0.0, 2.0);
                    let b = pr.center_top() - vec2(0.0, 2.0);
                    let mid = (a.y + b.y) / 2.0;
                    painter.add(egui::epaint::CubicBezierShape::from_points_stroke(
                        [a, pos2(a.x, mid), pos2(b.x, mid), b],
                        false,
                        Color32::TRANSPARENT,
                        Stroke::new(1.5, p.gold.gamma_multiply(0.5)),
                    ));
                }
                if let Some(t) = icons.object(ui.ctx(), data, item, ICON as u32) {
                    let tint = if dungeon.is_some() { Color32::WHITE } else { Color32::from_white_alpha(150) };
                    painter.image(t.id(), pr.shrink(1.0), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
                }
                // the dungeon it came from, small in the corner
                let pid = dungeon.and_then(|d| crate::fame_bonuses::portal_id(data, d));
                if let Some((t, kk)) = pid.and_then(|id| icons.portal(ui.ctx(), data, id, 14.0)) {
                    let c0 = pr.left_bottom() + vec2(1.0, -1.0);
                    painter.circle(c0, 9.0, p.header, Stroke::new(1.0, p.line));
                    painter.image(
                        t.id(),
                        Rect::from_center_size(c0, vec2(14.0, 14.0) * kk),
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                let mut tip = widgets::item_tip_lines(data, item, None, "");
                tip.push(vec![(
                    match dungeon {
                        Some(d) => format!("Dropped in {d}"),
                        None => "Not from this road (from the vault, or not watched)".to_string(),
                    },
                    Some(p.ink_soft),
                    false,
                )]);
                widgets::rich_tip(ui, pr, ("craft-in", k, j), &tip);
                at_x += ICON;
                let sign = if j + 1 == parts.len() { "=" } else { "+" };
                crate::jtext::draw(&painter, pos2(at_x + SIGN / 2.0, y), Align2::CENTER_CENTER, sign, &f, p.gold);
                at_x += SIGN;
            }
            let ir = Rect::from_min_size(pos2(at_x, y - ICON / 2.0), vec2(ICON, ICON));
            widgets::golden_mist(&painter, ir.center(), ICON * 0.6);
            // one of several: the first, faded, with a question mark
            let shown = if c.made > 0 { c.made } else { c.options.first().copied().unwrap_or(0) };
            if let Some(t) = icons.object(ui.ctx(), data, shown, ICON as u32) {
                let tint = if c.made > 0 { Color32::WHITE } else { Color32::from_white_alpha(90) };
                painter.image(t.id(), ir.shrink(1.0), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
            }
            if c.made < 0 {
                badge(&painter, p, ir, "?");
            }
            let mut lines = if c.made > 0 {
                widgets::item_tip_lines(data, c.made, None, "")
            } else {
                vec![
                    vec![("Made one of these:".to_string(), Some(p.gold), false)],
                    vec![(
                        {
                            // the same item can be made by several recipes (and a shiny one): each name once
                            let mut names: Vec<String> = c.options.iter().map(|&i| name(i)).collect();
                            names.dedup();
                            names.sort();
                            names.dedup();
                            names.join(", ")
                        },
                        Some(p.ink_soft),
                        false,
                    )],
                    vec![("(which one is known for what you forge from now on)".to_string(), Some(p.ink_muted), false)],
                ]
            };
            let mut made_of: Vec<String> = c.from.iter().map(|&(bi, di)| name(road.branches[bi].drops[di].item)).collect();
            made_of.extend(c.others.iter().map(|&i| name(i)));
            let when = app.zone.local_date_time(c.at);
            lines.push(vec![(
                format!("Forged {} from {}", when[..when.len().min(16)].replace('T', " "), made_of.join(" + ")),
                Some(p.gold),
                false,
            )]);
            if c.char_id > 0 && c.char_id != road.char_id {
                let by = app.characters.get(c.char_id).map_or("another character".to_string(), |o| format!("your {}", o.class_name));
                lines.push(vec![(format!("by {by}"), Some(p.ink_soft), false)]);
            }
            widgets::rich_tip(ui, ir, ("craft", k, c.at), &lines);
            if c.made > 0 {
                widgets::item_link(ui, data, ir, c.made);
            }
        }
    }
    if !singles && !road.others.is_empty() {
        let t = format!("+ {} with nothing kept: the dots on the runs' line", plural(road.others.len(), "dungeon", "dungeons"));
        crate::jtext::draw(&painter, pos2(r.left() + NAMES_W, r.bottom() - 10.0), Align2::LEFT_CENTER, &t, &small, p.ink_muted);
    }
}

/// One drop's picture: the golden mist behind it when kept, the item, where it was kept in the
/// corner, and the flag when it ended the branch.
#[allow(clippy::too_many_arguments)]
fn draw_drop(
    ui: &Ui,
    painter: &egui::Painter,
    p: &Palette,
    app: &App,
    icons: &mut crate::icons::Icons,
    ir: Rect,
    d: &lg_app::loot_road::Drop,
    stop: bool,
    mist: bool,
) {
    let kept = d.kept();
    // kept: the golden mist behind it (no box, no tile behind any)
    if kept && mist {
        widgets::golden_mist(painter, ir.center(), ir.width() * 0.6);
    }
    if let Some(t) = icons.object(ui.ctx(), app.world.data(), d.item, ir.width() as u32) {
        painter.image(t.id(), ir.shrink(1.0), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
    if kept {
        keep_mark(ui, painter, p, app, icons, ir, d);
    }
    if stop {
        // the flag on the loot that ended it
        let fx = ir.right() - 1.0;
        painter.line_segment([pos2(fx, ir.top() - 8.0), pos2(fx, ir.top() + 2.0)], Stroke::new(1.5, p.gold));
        painter.add(egui::Shape::convex_polygon(
            vec![pos2(fx, ir.top() - 8.0), pos2(fx + 8.0, ir.top() - 5.5), pos2(fx, ir.top() - 3.0)],
            p.gold,
            Stroke::NONE,
        ));
    }
}

/// A drop's tooltip: the item, which run brought it, whose (all characters together), how it was kept.
fn drop_lines(app: &App, p: &Palette, road: &Road, b: &Branch, d: &lg_app::loot_road::Drop) -> Vec<Vec<(String, Option<Color32>, bool)>> {
    let mut lines = widgets::item_tip_lines(app.world.data(), d.item, None, "");
    let when = app.zone.local_date_time(d.at);
    lines.push(vec![(
        format!("{} run {} of {}, {}", b.dungeon, position(b, d.run), b.runs.len(), when[..when.len().min(16)].replace('T', " ")),
        Some(p.ink_soft),
        false,
    )]);
    if road.char_id == 0
        && let Some(c) = app.characters.get(d.by)
    {
        lines.push(vec![(format!("Run by your {}", c.class_name), Some(p.ink_soft), false)]);
    }
    for k in keep_words(app, d) {
        lines.push(vec![(k, Some(p.gold), false)]);
    }
    if !d.new {
        lines.push(vec![("Not the first from here".into(), Some(p.ink_muted), false)]);
    }
    lines
}

/// A stack's drops folded open above it while the mouse is on it (as the route's stacks open): each drop as on the
/// road, its tooltip on hover, clicked: its item. Open while the mouse is on the stack, the panel, or crossing the gap
/// between them.
#[allow(clippy::type_complexity)]
fn drop_stack_panel(
    ui: &Ui,
    p: &Palette,
    app: &App,
    icons: &mut crate::icons::Icons,
    ir: Rect,
    salt: impl std::hash::Hash + std::fmt::Debug,
    entries: &[(&lg_app::loot_road::Drop, bool, Vec<Vec<(String, Option<Color32>, bool)>>)],
) {
    const CELL: f32 = 42.0;
    const BIG: f32 = 32.0;
    // as the fame graph's: centred over the stack (kept inside what is seen), in up to three rows (as wide as fits),
    // the last row centred, a little above the stack
    let n = entries.len();
    let bounds = ui.clip_rect();
    let fit = (((bounds.width() - 16.0) / CELL).floor() as usize).max(1);
    let cols = n.min(fit).max(n.div_ceil(3)).min(fit);
    let rows = n.div_ceil(cols);
    let (w, h) = (cols as f32 * CELL + 12.0, rows as f32 * CELL + 10.0);
    let cx = ir.center().x.clamp(bounds.left() + w / 2.0, (bounds.right() - w / 2.0).max(bounds.left() + w / 2.0));
    // clear of the stack and its corner marks
    let bottom = ir.top() - 4.0;
    let panel = Rect::from_min_max(pos2(cx - w / 2.0, bottom - h), pos2(cx + w / 2.0, bottom));
    let cell_of = |k: usize| {
        let row = k / cols;
        let in_row = if (row + 1) * cols > n { n - row * cols } else { cols };
        let left = panel.center().x - in_row as f32 * CELL / 2.0;
        Rect::from_min_size(pos2(left + (k % cols) as f32 * CELL, panel.top() + 5.0 + row as f32 * CELL), vec2(CELL, CELL))
    };
    let hover = ui.input(|i| i.pointer.hover_pos());
    let id = ui.scope_id().with(salt);
    let was_open: bool = ui.data(|m| m.get_temp(id)).unwrap_or(false);
    // only where the stack is seen: not scrolled away, nor under another window
    let seen = |q: egui::Pos2| ui.clip_rect().contains(q) && ui.ctx().layer_id_at(q) == Some(ui.layer_id());
    let on_stack = hover.is_some_and(|q| ir.contains(q) && seen(q));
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
        let e = 1.0 - (1.0 - t) * (1.0 - t);
        let from = ir.center();
        let grown = Rect::from_center_size(
            area.center() + (from - area.center()) * (1.0 - e) * 0.6,
            vec2(area.width() * (0.5 + 0.5 * e), area.height() * (0.5 + 0.5 * e)),
        );
        // solid: nothing of the road under it shows through
        let ground = Color32::from_rgb(p.header.r(), p.header.g(), p.header.b());
        painter.rect(grown, 6.0, ground, Stroke::new(1.0, p.gold.gamma_multiply(0.6)), egui::StrokeKind::Inside);
        for (k, (d, stop, lines)) in entries.iter().enumerate() {
            let home = cell_of(k);
            // from near the stack out to its cell
            let cell = Rect::from_center_size(home.center() + (from - home.center()) * (1.0 - e) * 0.6, home.size());
            let under = t > 0.99 && hover.is_some_and(|q| home.contains(q));
            let mag = aui.ctx().animate_value_with_time(id.with(("mag", k)), if under { 1.15 } else { 1.0 }, 0.08);
            let size = BIG * (0.6 + 0.4 * e) * mag;
            let pic = Rect::from_center_size(cell.center(), vec2(size, size));
            draw_drop(aui, &painter, p, app, icons, pic, d, *stop, true);
            if t > 0.99 {
                widgets::rich_tip(aui, home, ("loot-stack-drop", k, d.item, d.at), lines);
                widgets::item_link(aui, app.world.data(), home, d.item);
            }
        }
    });
    ui.ctx().request_repaint();
}

/// How a drop was kept, in its corner: the character that equipped it, else the vault chest it went to, else F for
/// the forge (whose line shows what it made).
fn keep_mark(
    ui: &Ui,
    painter: &egui::Painter,
    p: &Palette,
    app: &App,
    icons: &mut crate::icons::Icons,
    ir: Rect,
    d: &lg_app::loot_road::Drop,
) {
    const MARK: f32 = 18.0;
    let data = app.world.data();
    let tex = if let Some(id) = d.worn.or(d.held) {
        app.characters
            .get(id)
            .and_then(|c| icons.skin(ui.ctx(), data, if c.skin > 0 { c.skin } else { c.class_type }, c.tex1, c.tex2, MARK as u32))
    } else if let Some(s) = &d.vault {
        crate::inventory::chest_look(icons, ui.ctx(), data, &s.chest, s.seasonal, MARK as u32)
    } else {
        None
    };
    let Some(t) = tex else {
        badge(
            painter,
            p,
            ir,
            if d.worn.is_some() {
                "E"
            } else if d.held.is_some() {
                "I"
            } else if d.vault.is_some() {
                "V"
            } else {
                "F"
            },
        );
        return;
    };
    let c = ir.right_bottom() + vec2(-2.0, -2.0);
    painter.circle(c, MARK / 2.0 + 1.0, p.header, Stroke::new(1.5, p.gold));
    painter.image(t.id(), Rect::from_center_size(c, vec2(MARK, MARK)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
}

/// Every way a drop was kept, for its tooltip.
fn keep_words(app: &App, d: &lg_app::loot_road::Drop) -> Vec<String> {
    let mut v = Vec::new();
    if let Some(id) = d.worn {
        let who = app.characters.get(id).map_or("a character".to_string(), |c| format!("your {}", c.class_name));
        v.push(format!("Equipped afterwards by {who}"));
    }
    if let Some(id) = d.held {
        let who = app.characters.get(id).map_or("a character".to_string(), |c| format!("your {}", c.class_name));
        v.push(format!("In the inventory of {who}"));
    }
    if let Some(s) = &d.vault {
        v.push(format!("In the {}vault: {}", if s.seasonal { "seasonal " } else { "" }, s.chest));
    }
    match d.forged {
        Some(m) if m > 0 => {
            v.push(format!("Forged into {}", app.world.data().items.item(m).map_or(format!("Item {m}"), |i| i.name.clone())))
        }
        Some(-1) => v.push("Forged into something (see the forge's row)".to_string()),
        Some(_) => v.push("Dismantled in the forge".to_string()),
        None => {}
    }
    v
}

/// A small letter in the drop's corner.
fn badge(painter: &egui::Painter, p: &Palette, ir: Rect, letter: &str) {
    let c = ir.right_bottom() + vec2(-1.0, -1.0);
    painter.circle(c, 6.5, p.gold, Stroke::new(1.0, p.header));
    crate::jtext::draw(painter, c + vec2(0.0, 0.5), Align2::CENTER_CENTER, letter, &text(12.0), p.on_accent);
}

/// Which of the branch's runs `run` is (1: its first).
fn position(b: &Branch, run: usize) -> usize {
    b.runs.iter().position(|&r| r == run).map_or(0, |i| i + 1)
}

fn branch_tip(app: &App, b: &Branch) -> String {
    let day = |t: i64| {
        let s = app.zone.local_date_time(t);
        s[..s.len().min(10)].to_string()
    };
    let mut t = format!("{}: {}", b.dungeon, plural(b.runs.len(), "run", "runs"));
    if let (Some(f), Some(l)) = (b.starts.first(), b.starts.last()) {
        t += &if day(*f) == day(*l) { format!(", {}", day(*f)) } else { format!(", {} to {}", day(*f), day(*l)) };
    }
    let kept = b.drops.iter().filter(|d| d.kept()).count();
    t += &format!("\n{}", plural(b.drops.len(), "drop", "drops"));
    if kept > 0 {
        t += &format!(", {kept} kept");
    }
    t
}

fn legend(ui: &mut Ui, p: &Palette) {
    let f = text(16.0);
    let items = [
        (p.gold, "farmed until the loot (flag)"),
        (colour(p, End::Nothing), "stopped without new loot"),
        (fixed::GREEN, "still farming"),
        (p.ink_muted, "once"),
    ];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 18.0;
        for (c, t) in items {
            let tw = ui.painter().layout_no_wrap(t.into(), f.clone(), c).size().x;
            let (r, _) = ui.allocate_exact_size(vec2(tw + 24.0, 20.0), Sense::hover());
            ui.painter().line_segment([pos2(r.left(), r.center().y), pos2(r.left() + 16.0, r.center().y)], Stroke::new(3.0, c));
            crate::jtext::draw(ui.painter(), pos2(r.left() + 22.0, r.center().y), Align2::LEFT_CENTER, t, &f, c);
        }
        let t = "kept (golden mist): the corner shows who equipped it or the vault chest it went to; F forged";
        let tw = ui.painter().layout_no_wrap(t.into(), f.clone(), p.ink_soft).size().x;
        let (r, _) = ui.allocate_exact_size(vec2(tw + 28.0, 20.0), Sense::hover());
        widgets::golden_mist(ui.painter(), pos2(r.left() + 8.0, r.center().y), 6.0);
        crate::jtext::draw(ui.painter(), pos2(r.left() + 24.0, r.center().y), Align2::LEFT_CENTER, t, &f, p.ink_soft);
    });
}
