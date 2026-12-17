//! The Playbag's "Exaltations" viewpoint: one class's exaltations as one line over the time played with it, rising
//! only with each exaltation gained. Each character of the class is a stretch of it; where it is known, the way a new
//! character has to go first (level 20 and 8/8) is shaded, the line flat there; a dead one's face wears a halo.
//!
//! The exaltations come from the dungeon visits (the game reports the progress in them) and from the levelling log
//! (written while a character of the class is played); a class's stat reaches each of its 5 exaltations only once,
//! so the two never count one twice. What the class had before either is where the line starts.

use crate::theme::Palette;
use crate::widgets::{self, text};
use egui::{Align2, Color32, Rect, Sense, Stroke, Ui, pos2, vec2};
use lg_app::App;
use lg_app::characters::Char;
use lg_app::levelling::{GAME_ORDER, Kind, STATS};

/// The setting keeping the class shown (its type; unset: the class played last).
const CLASS_KEY: &str = "exaltClass";

fn thousands(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if n < 0 { format!("-{out}") } else { out }
}

fn total(app: &App, class: i32) -> i32 {
    lg_app::exalt_store::total(app.exalts.progress(class).map(Vec::as_slice))
}

pub fn section(ui: &mut Ui, p: &Palette, app: &App, props: &lg_app::properties::Properties, icons: &mut crate::icons::Icons) {
    let data = app.world.data();
    // the classes with exaltations or a character played
    let mut classes: Vec<(i32, i64)> = Vec::new();
    for c in app.characters.all().filter(|c| c.level > 0) {
        match classes.iter_mut().find(|(k, _)| *k == c.class_type) {
            Some((_, last)) => *last = (*last).max(c.last_played),
            None => classes.push((c.class_type, c.last_played)),
        }
    }
    for k in app.exalts.progress.keys() {
        if !classes.iter().any(|(c, _)| c == k) {
            classes.push((*k, 0));
        }
    }
    classes.retain(|(k, _)| {
        total(app, *k) > 0 || app.characters.all().any(|c| c.class_type == *k && app.levelling.of(c.char_id).next().is_some())
    });
    // the class in focus first, then the most exaltations first (the one played last first among equals)
    let in_focus = crate::focus::focused_char_any(app, props).map(|c| c.class_type);
    classes.sort_by_key(|(k, last)| (Some(*k) != in_focus, std::cmp::Reverse(total(app, *k)), std::cmp::Reverse(*last)));
    if classes.is_empty() {
        widgets::muted(ui, "No exaltations yet: play an 8/8 character to see its class here.");
        return;
    }
    // a new character in focus picks its class, until another chip is clicked (that one stays until the focus changes)
    let focus = crate::focus::focused_char_any(app, props).map(|c| c.class_type);
    let seen_id = egui::Id::unique("exalt-focus-seen");
    let (seen, clicked): (Option<Option<i32>>, bool) = ui.data(|d| d.get_temp(seen_id)).unwrap_or((None, false));
    let clicked = if seen != Some(focus) {
        ui.data_mut(|d| d.insert_temp(seen_id, (Some(focus), false)));
        if let Some(k) = focus {
            crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(CLASS_KEY.into(), k.to_string()));
        }
        false
    } else {
        clicked
    };
    let saved = props.get(CLASS_KEY).and_then(|v| v.parse::<i32>().ok());
    let picked = if focus.is_some() && !clicked { focus } else { saved };
    let on = picked.filter(|k| classes.iter().any(|(c, _)| c == k)).unwrap_or(classes[0].0);
    let f = text(19.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        for (k, _) in &classes {
            // the class's own face, not a character's skin and dyes
            let name = data.class(*k).map_or("Character".to_string(), |c| c.name.clone());
            let face = Char { class_type: *k, class_name: name, alive: true, ..Default::default() };
            if crate::loot_road::char_chip(ui, p, icons, data, Some(&face), &format!("{} of 40 exalts", total(app, *k)), *k == on, &f) {
                crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(CLASS_KEY.into(), k.to_string()));
                ui.data_mut(|d| d.insert_temp(seen_id, (Some(focus), true)));
            }
        }
    });
    ui.add_space(14.0);
    gantt(ui, p, app, icons, on);
    ui.add_space(18.0);
    graph(ui, p, app, icons, on);
}

/// An exaltation gained: when, which stat (into [`STATS`]), its level (1 to 5).
struct Step {
    t: i64,
    stat: usize,
    level: i32,
    /// The character that reached it.
    owner: Option<i32>,
}

/// The class's dungeon visits: when (start, end) and by which character; worked out once per class and number of
/// visits (telling a visit's character goes through every character's fame readings).
fn visits(ui: &Ui, app: &App, class: i32) -> std::sync::Arc<Vec<(usize, i64, i64, Option<i32>)>> {
    let id = egui::Id::unique("exalt-visits").with((class, app.dungeon_visits.visits.len(), app.characters.all().count()));
    if let Some(v) = ui.data(|d| d.get_temp::<std::sync::Arc<Vec<(usize, i64, i64, Option<i32>)>>>(id)) {
        return v;
    }
    let v: Vec<(usize, i64, i64, Option<i32>)> = app
        .dungeon_visits
        .visits
        .iter()
        .enumerate()
        .filter(|(_, v)| v.look.as_ref().is_some_and(|l| l.class_type == class) || v.exalts.iter().any(|e| e.class_type == class))
        .map(|(i, v)| (i, v.start, v.start + v.duration_ms.max(1), v.character(&app.characters)))
        .collect();
    let v = std::sync::Arc::new(v);
    ui.data_mut(|d| d.insert_temp(id, v.clone()));
    v
}

/// A class's exaltations recorded, oldest first.
fn steps(app: &App, class: i32, visits: &[(usize, i64, i64, Option<i32>)]) -> Vec<Step> {
    let mut out: Vec<Step> = Vec::new();
    for &(i, _, end, owner) in visits {
        let v = &app.dungeon_visits.visits[i];
        for e in v.exalts.iter().filter(|e| e.class_type == class) {
            let Some(&stat) = usize::try_from(e.stat).ok().and_then(|s| GAME_ORDER.get(s)) else { continue };
            let (from, to) = (lg_app::exalt_store::level(e.before), lg_app::exalt_store::level(e.after));
            for level in from + 1..=to {
                out.push(Step { t: end, stat, level, owner });
            }
        }
    }
    for c in app.characters.all().filter(|c| c.class_type == class) {
        for m in app.levelling.of(c.char_id) {
            if let Kind::Exalt(stat, level) = m.kind {
                out.push(Step { t: m.at, stat, level, owner: Some(c.char_id) });
            }
        }
    }
    out.sort_by_key(|s| s.t);
    // each stat's level once (the first report of it)
    let mut seen = std::collections::HashSet::new();
    out.retain(|s| seen.insert((s.stat, s.level)));
    out
}

/// Each stat's exaltation gains (by [`GAME_ORDER`] row): when, progress before and after, where, the visit's start;
/// oldest first.
type Gains = Vec<Vec<(i64, i32, i32, String, i64)>>;

fn gains_of(app: &App, class: i32, visits: &[(usize, i64, i64, Option<i32>)]) -> Gains {
    let mut gains: Gains = vec![Vec::new(); 8];
    for &(i, _, end, _) in visits {
        let v = &app.dungeon_visits.visits[i];
        for e in v.exalts.iter().filter(|e| e.class_type == class && e.after > e.before) {
            if let Some(g) = usize::try_from(e.stat).ok().and_then(|s| gains.get_mut(s)) {
                g.push((end, e.before, e.after, v.dungeon.clone(), v.start));
            }
        }
    }
    for g in &mut gains {
        g.sort_by_key(|x| x.0);
    }
    gains
}

/// The charts' common axis: every exaltation gained, one after another as they came (all stats), so it grows with
/// each one. `start[row][k]`: where gain k of that row starts; `ends`: (when, how many gained by then), in order.
struct Axis {
    start: Vec<Vec<i32>>,
    ends: Vec<(i64, i32)>,
    total: i32,
}

impl Axis {
    fn of(gains: &Gains) -> Axis {
        let max = lg_app::exalt_store::THRESHOLDS[4];
        let mut order: Vec<(i64, usize, usize)> =
            gains.iter().enumerate().flat_map(|(row, g)| g.iter().enumerate().map(move |(k, x)| (x.0, row, k))).collect();
        order.sort();
        let mut start: Vec<Vec<i32>> = gains.iter().map(|g| vec![0; g.len()]).collect();
        let mut ends = Vec::new();
        let mut total = 0;
        for &(t, row, k) in &order {
            start[row][k] = total;
            let x = &gains[row][k];
            total += (x.2.min(max) - x.1.min(max)).max(0);
            ends.push((t, total));
        }
        Axis { start, ends, total }
    }

    /// How far along at a moment: all gained by then.
    fn at(&self, t: i64) -> i32 {
        self.ends.iter().take_while(|e| e.0 <= t).last().map_or(0, |e| e.1)
    }

    fn span(&self) -> f32 {
        self.total.max(1) as f32
    }
}

/// The exaltation pointed at in the line chart (its stat, when): the bar of its gain blinks in the Gantt chart.
fn pointed_id(class: i32) -> egui::Id {
    egui::Id::unique(("exalt-pointed", class))
}

/// Both charts' left and right edge.
fn edges(r: Rect) -> (f32, f32) {
    (r.left() + 150.0, r.right() - 330.0)
}

fn graph(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, class: i32) {
    let data = app.world.data();
    let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let small = text(13.0);
    let f = text(16.0);
    let visits = visits(ui, app, class);
    let steps = steps(app, class, &visits);
    let axis = Axis::of(&gains_of(app, class, &visits));
    let now_total = total(app, class);
    let start = (now_total - steps.len() as i32).max(0);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 330.0), Sense::hover());
    let painter = ui.painter().clone();
    let (left, right) = edges(r);
    let (top, bottom) = (r.top() + 52.0, r.bottom() - 30.0);
    // the same across as the chart above: the exaltations as they came
    let x_at = |t: i64| left + (right - left) * (axis.at(t) as f32 / axis.span()).clamp(0.0, 1.0);
    let y_of = |n: i32| bottom - (bottom - top) * n as f32 / 40.0;
    // the grid: 0 to 40, every 10
    for n in [0, 10, 20, 30, 40] {
        let y = y_of(n);
        painter.line_segment([pos2(left, y), pos2(right, y)], Stroke::new(1.0, p.line.gamma_multiply(if n == 0 { 1.0 } else { 0.5 })));
        crate::jtext::draw(&painter, pos2(left - 10.0, y), Align2::RIGHT_CENTER, &n.to_string(), &small, p.ink_muted);
    }
    // the characters: each from its first play to its last, the oldest first
    let mut chars: Vec<(&Char, i64, i64)> = Vec::new();
    for c in app.characters.all().filter(|c| c.class_type == class && c.level > 0) {
        let mut first = i64::MAX;
        let mut last = i64::MIN;
        for &(_, a, b, owner) in visits.iter() {
            if owner == Some(c.char_id) {
                first = first.min(a);
                last = last.max(b);
            }
        }
        for s in lg_app::characters::Characters::sessions(c, 0) {
            first = first.min(s.start);
            last = last.max(s.end);
        }
        for m in app.levelling.of(c.char_id) {
            first = first.min(m.at);
            last = last.max(m.at);
        }
        if first <= last {
            chars.push((c, first, last));
        }
    }
    // the eras: each stretch of the axis up to an exaltation belongs to the character that gained it (the one that
    // played the dungeon it came in); neighbouring stretches of the same character joined
    let owner_of: std::collections::HashMap<i64, i32> =
        visits.iter().filter_map(|&(i, _, _, o)| Some((app.dungeon_visits.visits[i].start, o?))).collect();
    let mut ends: Vec<(i64, i32)> =
        gains_of(app, class, &visits).iter().flatten().filter_map(|(end, _, _, _, start)| Some((*end, *owner_of.get(start)?))).collect();
    ends.sort();
    let mut eras: Vec<(f32, f32, i32)> = Vec::new();
    let mut from = left;
    for (end, id) in ends {
        let x = x_at(end);
        match eras.last_mut() {
            Some(e) if e.2 == id => e.1 = x,
            _ => eras.push((from, x, id)),
        }
        from = x;
    }
    eras.retain(|e| e.1 - e.0 > 0.5);
    // each character's own shade of the fill, by when it first had an era
    let mut shade_of: Vec<i32> = Vec::new();
    for e in &eras {
        if !shade_of.contains(&e.2) {
            shade_of.push(e.2);
        }
    }
    let last_of: std::collections::HashMap<i32, i64> = chars.iter().map(|(c, _, l)| (c.char_id, *l)).collect();
    // the characters below, each under its era nearest its last play (else at its start) with its fame under it;
    // those too close to stand side by side stacked (the fame theirs summed), the stack showing them all pointed at
    let anchor = |c: &Char, first: i64| eras.iter().rev().find(|e| e.2 == c.char_id).map_or(x_at(first), |e| (e.0 + e.1) / 2.0 - 15.0);
    // only the characters that gained exaltations stand there
    let mut placed: Vec<(f32, &Char)> =
        chars.iter().filter(|(c, _, _)| shade_of.contains(&c.char_id)).map(|(c, first, _)| (anchor(c, *first), *c)).collect();
    placed.sort_by(|a, b| a.0.total_cmp(&b.0));
    const SLOT: f32 = 58.0;
    let mut groups: Vec<(f32, Vec<&Char>)> = Vec::new();
    for (at, c) in placed {
        match groups.last_mut() {
            Some((gx, g)) if at - *gx < SLOT => g.push(c),
            _ => groups.push((at, vec![c])),
        }
    }
    // the characters pointed at (a face, a stack, a line in a stack's box): their eras lit
    let mut lit: Vec<i32> = Vec::new();
    // the faces are drawn after the area's fill, so a lit era never covers its own character
    let mut faces: Vec<(&Char, Rect)> = Vec::new();
    for (gx, g) in &groups {
        let cx = (gx + 15.0).clamp(left + 15.0, right - 15.0);
        // the stack: up to three faces, each a little behind and above the one before, the newest in front
        let shown: Vec<&&Char> = g.iter().rev().take(3).collect();
        let mut stack = Rect::NOTHING;
        for (k, c) in shown.iter().enumerate().rev() {
            let back = k as f32;
            let fr = Rect::from_center_size(pos2(cx + back * 9.0, bottom - 19.0 - back * 4.0), vec2(30.0, 30.0));
            faces.push((**c, fr));
            stack = stack.union(fr);
        }
        let fame: i64 = g.iter().map(|c| c.fame).sum();
        let label = format!("{} fame", thousands(fame));
        crate::jtext::draw(&painter, pos2(cx, bottom + 4.0), Align2::CENTER_TOP, &label, &small, p.ink_soft);
        if g.len() > 1 {
            crate::jtext::draw(&painter, stack.right_top() + vec2(2.0, 0.0), Align2::LEFT_TOP, &format!("{}", g.len()), &small, p.gold);
        }
        if ui.rect_contains_pointer(stack) {
            lit.extend(g.iter().map(|c| c.char_id));
        }
        if g.len() == 1 {
            let c = g[0];
            widgets::quick_tip(ui, stack, ("exalt-char", c.char_id), &format!("{}, {} fame", c.class_name, thousands(c.fame)));
            // a click: the character in the Characters tab (among the living or in the graveyard)
            if ui
                .interact(stack, ui.scope_id().with(("exalt-char-open", c.char_id)), Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                crate::window::open_later(ui.ctx(), format!("Characters:{}", c.char_id));
            }
            continue;
        }
        // a stack pointed at: a box with each of them above it, open while the pointer is on the stack or the box;
        // a click on one opens it in the Characters tab
        let box_id = egui::Id::unique(("exalt-char-stack", class, g[0].char_id));
        let last: Option<Rect> = ui.ctx().data(|d| d.get_temp(box_id)).flatten();
        let on = ui.rect_contains_pointer(stack.expand(2.0))
            || last.is_some_and(|b| ui.ctx().pointer_hover_pos().is_some_and(|q| b.expand(6.0).contains(q)));
        let t = ui.ctx().animate_bool_with_time(box_id.with("t"), on, 0.14);
        if t <= 0.0 {
            ui.ctx().data_mut(|d| d.insert_temp::<Option<Rect>>(box_id, None));
            continue;
        }
        let row = 36.0;
        let bw = 250.0;
        let bh = 10.0 + row * g.len() as f32;
        let bx = (cx - bw / 2.0).clamp(r.left() + 4.0, r.right() - bw - 4.0);
        let br = Rect::from_min_size(pos2(bx, stack.top() - 4.0 - bh), vec2(bw, bh));
        let layer = egui::LayerId::new(egui::Order::Foreground, box_id);
        let fg = ui.ctx().layer_painter(layer);
        fg.rect(br, 4.0, p.paper.gamma_multiply(t), Stroke::new(1.5, p.gold.gamma_multiply(t)), egui::StrokeKind::Inside);
        for (k, c) in g.iter().enumerate() {
            let rr = Rect::from_min_size(pos2(br.left() + 5.0, br.top() + 5.0 + k as f32 * row), vec2(bw - 10.0, row));
            let hit = ui.ctx().pointer_hover_pos().is_some_and(|q| rr.contains(q));
            if hit {
                lit = vec![c.char_id];
            }
            if hit {
                fg.rect_filled(rr, 3.0, p.gold.gamma_multiply(0.25 * t));
            }
            let fr = Rect::from_min_size(rr.left_top() + vec2(3.0, 3.0), vec2(30.0, 30.0));
            if let Some(tx) = icons.skin(ui.ctx(), data, if c.skin > 0 { c.skin } else { c.class_type }, c.tex1, c.tex2, 30) {
                if !c.alive {
                    crate::playbag::halo(&fg, fr, 0.6 * t);
                }
                fg.image(tx.id(), fr, full, Color32::WHITE.gamma_multiply(if c.alive { t } else { 0.67 * t }));
            }
            let words = format!("{}, {} fame", c.class_name, thousands(c.fame));
            crate::jtext::draw(
                &fg,
                pos2(fr.right() + 8.0, rr.center().y),
                Align2::LEFT_CENTER,
                &words,
                &text(17.0),
                p.ink.gamma_multiply(t),
            );
            if hit && t > 0.9 {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                if ui.input(|i| i.pointer.primary_clicked()) {
                    crate::window::open_later(ui.ctx(), format!("Characters:{}", c.char_id));
                }
            }
        }
        ui.ctx().data_mut(|d| d.insert_temp::<Option<Rect>>(box_id, Some(br)));
        ui.ctx().request_repaint();
    }
    // the line: flat but for a step up at each exaltation; the area under it lightly filled
    let mut pts: Vec<egui::Pos2> = vec![pos2(left, y_of(start))];
    let mut n = start;
    let mut tops: Vec<(egui::Pos2, &Step)> = Vec::new();
    for s in &steps {
        let x = x_at(s.t);
        pts.push(pos2(x, y_of(n)));
        n += 1;
        pts.push(pos2(x, y_of(n)));
        tops.push((pos2(x, y_of(n)), s));
    }
    pts.push(pos2(right, y_of(n)));
    // an era pointed at lights its character too
    let area = Rect::from_min_max(pos2(left, top), pos2(right, bottom));
    let mut pointed_era: Option<(f32, f32, i32)> = None;
    if lit.is_empty()
        && let Some(q) = ui.ctx().pointer_hover_pos().filter(|q| area.contains(*q) && ui.rect_contains_pointer(area))
        && let Some(e) = eras.iter().find(|e| q.x >= e.0 && q.x < e.1)
    {
        lit.push(e.2);
        pointed_era = Some(*e);
    }
    // a dead character's place of death (its gravestone): where it was last seen
    let death_x = |id: i32| {
        chars
            .iter()
            .find(|(c, _, _)| c.char_id == id && !c.alive)
            .and_then(|(c, _, _)| last_of.get(&c.char_id))
            .map(|last| x_at(*last).clamp(left + 12.0, right - 12.0))
    };
    // the fill: each era its character's shade (a little lighter or darker gold), lit while the character is pointed
    // at; outside the eras (and, one lit, in the others') the plain fill
    let plain = p.gold.gamma_multiply(0.12);
    let shade = |id: i32| {
        if !lit.is_empty() && !lit.contains(&id) {
            return plain;
        }
        let k = shade_of.iter().position(|x| *x == id).unwrap_or(0);
        let base = match k % 4 {
            0 => p.gold,
            1 => p.gold.lerp_to_gamma(Color32::WHITE, 0.3),
            2 => p.gold.lerp_to_gamma(Color32::BLACK, 0.3),
            _ => p.gold.lerp_to_gamma(Color32::from_rgb(0xE0, 0x80, 0x30), 0.4),
        };
        base.gamma_multiply(if lit.is_empty() { 0.26 } else { 0.5 })
    };
    // the stretches along the axis, each its colour (the gaps between eras plain), and from one to the next a soft
    // blend of the two colours
    let mut parts: Vec<(f32, f32, Color32)> = Vec::new();
    let mut at = left;
    for e in &eras {
        if e.0 > at + 0.1 {
            parts.push((at, e.0, plain));
        }
        parts.push((e.0.max(at), e.1, shade(e.2)));
        at = e.1;
    }
    if at < right - 0.1 {
        parts.push((at, right, plain));
    }
    let mut keys: Vec<(f32, Color32)> = vec![(left, parts.first().map_or(plain, |q| q.2))];
    for w in parts.windows(2) {
        let fade = 12.0f32.min((w[0].1 - w[0].0) / 2.0).min((w[1].1 - w[1].0) / 2.0).max(0.0);
        keys.push((w[0].1 - fade, w[0].2));
        keys.push((w[0].1 + fade, w[1].2));
    }
    keys.push((right, parts.last().map_or(plain, |q| q.2)));
    let colour_at = |x: f32| {
        let k = keys.partition_point(|q| q.0 <= x);
        if k == 0 {
            return keys[0].1;
        }
        if k >= keys.len() {
            return keys[keys.len() - 1].1;
        }
        let (a, b) = (keys[k - 1], keys[k]);
        let t = if b.0 - a.0 > 0.01 { (x - a.0) / (b.0 - a.0) } else { 1.0 };
        let mix = |u: u8, v: u8| (u as f32 + (v as f32 - u as f32) * t).round() as u8;
        Color32::from_rgba_premultiplied(mix(a.1.r(), b.1.r()), mix(a.1.g(), b.1.g()), mix(a.1.b(), b.1.b()), mix(a.1.a(), b.1.a()))
    };
    for wnd in pts.windows(2) {
        let (a, b) = (wnd[0], wnd[1]);
        if b.x - a.x <= 0.1 {
            continue;
        }
        let mut xs: Vec<f32> = vec![a.x, b.x];
        xs.extend(keys.iter().map(|q| q.0).filter(|x| *x > a.x && *x < b.x));
        xs.sort_by(f32::total_cmp);
        let mut mesh = egui::Mesh::default();
        for w in xs.windows(2) {
            let (ca, cb) = (colour_at(w[0]), colour_at(w[1]));
            let i = mesh.vertices.len() as u32;
            mesh.colored_vertex(pos2(w[0], a.y), ca);
            mesh.colored_vertex(pos2(w[1], a.y), cb);
            mesh.colored_vertex(pos2(w[1], bottom), cb);
            mesh.colored_vertex(pos2(w[0], bottom), ca);
            mesh.add_triangle(i, i + 1, i + 2);
            mesh.add_triangle(i, i + 2, i + 3);
        }
        painter.add(mesh);
    }
    // a dead character pointed at: a gravestone where it was last seen
    for id in &lit {
        if let Some(gx) = death_x(*id)
            && let Some(t) = crate::battles::grave_icon(ui.ctx())
        {
            let size = t.size_vec2();
            let h = 26.0;
            let w = h * size.x / size.y.max(1.0);
            painter.image(t.id(), Rect::from_min_size(pos2(gx - w / 2.0, bottom - 40.0 - h), vec2(w, h)), full, Color32::WHITE);
        }
    }
    // the faces over the fill; a lit one glowing and drawn at full strength, so it stands out
    // a lit one drawn last, in front of the others in its stack
    faces.sort_by_key(|(c, _)| lit.contains(&c.char_id));
    for (c, fr) in &faces {
        let on = lit.contains(&c.char_id);
        if on {
            crate::radar::mist(&painter, fr.center(), 30.0, p.gold, 1.0);
        }
        if let Some(t) = icons.skin(ui.ctx(), data, if c.skin > 0 { c.skin } else { c.class_type }, c.tex1, c.tex2, 30) {
            if !c.alive {
                crate::playbag::halo(&painter, *fr, 0.6);
            }
            let tint = if c.alive || on { Color32::WHITE } else { Color32::from_white_alpha(170) };
            painter.image(t.id(), *fr, full, tint);
        }
    }
    // the lit characters' exaltations, stat by stat ("+3 (4%)" of the 75 and its pot), over the era pointed at (a
    // face pointed at: its latest era, where it stands)
    if let Some(era) = pointed_era.or_else(|| eras.iter().rev().find(|e| lit.contains(&e.2)).copied()) {
        let max = lg_app::exalt_store::THRESHOLDS[4];
        let mut sums = [0i32; 8];
        for (stat, g) in gains_of(app, class, &visits).iter().enumerate() {
            for (_, before, after, _, start) in g {
                if owner_of.get(start).is_some_and(|o| lit.contains(o)) {
                    sums[stat] += (after.min(&max) - before.min(&max)).max(0);
                }
            }
        }
        // the sums are by Gantt row (the game's order): each its stat, for the pot
        let parts: Vec<(usize, i32)> =
            sums.iter().enumerate().filter(|(_, n)| **n > 0).filter_map(|(row, n)| Some((*GAME_ORDER.get(row)?, *n))).collect();
        if !parts.is_empty() {
            let f = text(16.0);
            const CELL: f32 = 80.0;
            let per = (((era.1 - era.0) / CELL).floor() as usize).clamp(2, 4).min(parts.len());
            let lines = parts.len().div_ceil(per);
            let (bw, bh) = (per as f32 * CELL + 8.0, lines as f32 * 26.0 + 8.0);
            // over the segment pointed at; a character pointed at: over its face (a dead one's above its gravestone)
            let face = faces.iter().find(|(c, _)| c.char_id == era.2).map(|(_, r)| *r);
            let (x, above) = match (death_x(era.2), face) {
                // a segment pointed at with the character's death in it: above the gravestone, centred on the character
                (Some(gx), fr) if pointed_era.is_some() && gx >= era.0 - 12.0 && gx <= era.1 + 12.0 => {
                    (fr.map_or(gx, |fr| fr.center().x), bottom - 40.0 - 26.0 - 8.0)
                }
                // another segment pointed at: over that segment
                _ if pointed_era.is_some() => ((era.0 + era.1) / 2.0, bottom - 60.0),
                (Some(gx), fr) => (fr.map_or(gx, |fr| fr.center().x), bottom - 40.0 - 26.0 - 8.0),
                (None, Some(fr)) => (fr.center().x, fr.top() - 8.0),
                (None, None) => ((era.0 + era.1) / 2.0, bottom - 60.0),
            };
            // centred on it, reaching past the chart's ends where need be
            let cx = x.clamp(r.left() + bw / 2.0, r.right() - bw / 2.0);
            let panel = Rect::from_min_size(pos2(cx - bw / 2.0, (above - bh).max(top)), vec2(bw, bh));
            painter.rect(panel, 4.0, p.paper.gamma_multiply(0.85), Stroke::new(1.0, p.gold.gamma_multiply(0.6)), egui::StrokeKind::Inside);
            for (k, (stat, n)) in parts.iter().enumerate() {
                let at = panel.left_top() + vec2(4.0 + (k % per) as f32 * CELL, 4.0 + (k / per) as f32 * 26.0);
                let pct = (*n as f32 / max as f32 * 100.0).round() as i32;
                crate::jtext::draw(&painter, at + vec2(46.0, 13.0), Align2::RIGHT_CENTER, &format!("+{pct}%"), &f, p.ink);
                if let Some(t) = lg_app::levelling::pot_item(data, *stat, false).and_then(|id| icons.object(ui.ctx(), data, id, 24)) {
                    painter.image(t.id(), Rect::from_min_size(at + vec2(49.0, 1.0), vec2(24.0, 24.0)), full, Color32::WHITE);
                }
            }
        }
    }
    // which character gained each exaltation: the one that played the dungeon it came in
    painter.add(egui::Shape::line(pts, Stroke::new(2.5, p.gold)));
    // each step its stat's pot, where there is room; pointed at, its dungeon blinks in the chart above
    let mut last_x = f32::NEG_INFINITY;
    let mut pointed: Option<(usize, i64)> = None;
    for (pt, s) in &tops {
        let ir = Rect::from_center_size(*pt + vec2(0.0, -20.0), vec2(32.0, 32.0));
        // a character lit: its exaltations glow, the others fade
        let mine = s.owner.is_some_and(|o| lit.contains(&o));
        let tint = if lit.is_empty() || mine { Color32::WHITE } else { Color32::from_white_alpha(70) };
        if pt.x - last_x >= 30.0 || mine {
            if let Some(t) = lg_app::levelling::pot_item(data, s.stat, false).and_then(|id| icons.object(ui.ctx(), data, id, 32)) {
                painter.image(t.id(), ir, full, tint);
            }
            // its level of 5 above it: as the stats' names, green once at 5
            let colour = if s.level >= 5 { Color32::from_rgb(0x5C, 0xD6, 0x5C) } else { p.ink_soft };
            crate::jtext::draw(
                &painter,
                pos2(ir.center().x, ir.top() - 2.0),
                Align2::CENTER_BOTTOM,
                &format!("{}/5", s.level),
                &text(15.0),
                colour,
            );
            last_x = pt.x;
        }
        if ui.rect_contains_pointer(ir) {
            pointed = Some((s.stat, s.t));
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(pointed_id(class), pointed));
    // the characters lit, for the Gantt chart above (next frame): their gains lit there too
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(("exalt-lit", class)), lit.clone()));
    // the stats they finished exalting (their level 5 step): gold in the Gantt chart's labels
    let finished: Vec<usize> = steps.iter().filter(|s| s.level >= 5 && s.owner.is_some_and(|o| lit.contains(&o))).map(|s| s.stat).collect();
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(("exalt-lit-finished", class)), finished));
    // and their eras' stretches, the Gantt chart's tracks golden there
    let lit_eras: Vec<(f32, f32)> = eras.iter().filter(|e| lit.contains(&e.2)).map(|e| (e.0, e.1)).collect();
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(("exalt-lit-eras", class)), lit_eras));
    let end = pos2(right, y_of(n));
    painter.circle(end, 6.0, p.gold, Stroke::new(1.5, p.header));
    let label = if now_total >= 40 { "40 of 40: fully exalted".to_string() } else { format!("{now_total} of 40 exalts") };
    crate::jtext::draw(&painter, pos2(right + 16.0, end.y), Align2::LEFT_CENTER, &label, &f, p.gold);
    if steps.is_empty() {
        let note = "No exaltation recorded yet for this class: they show up here as the game reports them.";
        crate::jtext::draw(&painter, pos2(left, bottom + 54.0), Align2::LEFT_CENTER, note, &small, p.ink_muted);
    }
}

/// Every single exaltation gain of a class, stat by stat, as a Gantt chart over the time played with it: a row per
/// stat, a bar per exaltation level (from the first progress toward it to reaching it; the one under way open to
/// now), and a tick for each gain the game reported in a dungeon.
fn gantt(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, class: i32) {
    use lg_app::exalt_store::THRESHOLDS;
    let data = app.world.data();
    let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let small = text(16.0);
    let visits = visits(ui, app, class);
    let gains = gains_of(app, class, &visits);
    let now: Vec<i32> = app.exalts.progress(class).cloned().unwrap_or_default();
    let row_h = 34.0;
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 34.0 + 8.0 * row_h + 6.0), Sense::hover());
    let painter = ui.painter().clone();
    let (left, right) = edges(r);
    let top = r.top() + 30.0;
    crate::jtext::draw(&painter, pos2(r.left(), r.top() + 8.0), Align2::LEFT_CENTER, "Every exaltation, stat by stat", &text(19.0), p.ink);
    let max = THRESHOLDS[4];
    let mut hovered: Vec<(Rect, i32, String, f32, i64, (usize, usize), bool)> = Vec::new();
    // the label open last frame (which bar, where): the pointer may move onto it
    let open_id = egui::Id::unique(("exalt-gain-open", class));
    let open: Option<((usize, usize), Rect)> = ui.ctx().data(|d| d.get_temp(open_id)).flatten();
    let mut open_now: Option<((usize, usize), Rect)> = None;
    // the exaltation pointed at in the line chart below (last frame)
    let pointed: Option<(usize, i64)> = ui.ctx().data(|d| d.get_temp(pointed_id(class))).flatten();
    let wave = (ui.input(|i| i.time) * 5.0).sin() as f32 * 0.5 + 0.5;
    // the characters lit in the line chart below (last frame): the gains of the others faded
    let lit: Vec<i32> = ui.ctx().data(|d| d.get_temp(egui::Id::unique(("exalt-lit", class)))).unwrap_or_default();
    let lit_eras: Vec<(f32, f32)> = ui.ctx().data(|d| d.get_temp(egui::Id::unique(("exalt-lit-eras", class)))).unwrap_or_default();
    let lit_finished: Vec<usize> = ui.ctx().data(|d| d.get_temp(egui::Id::unique(("exalt-lit-finished", class)))).unwrap_or_default();
    let owner_of: std::collections::HashMap<i64, i32> =
        visits.iter().filter_map(|&(i, _, _, o)| Some((app.dungeon_visits.visits[i].start, o?))).collect();
    // across: every exaltation gained, one after another as they came (all stats): the axis grows with each one
    let axis = Axis::of(&gains);
    let span = axis.span();
    let x_at = |n: i32| left + (right - left) * (n as f32 / span);
    for (row, g) in gains.iter().enumerate() {
        let Some(&stat) = GAME_ORDER.get(row) else { continue };
        let y = top + row as f32 * row_h;
        let track = Rect::from_min_max(pos2(left, y + 6.0), pos2(right, y + row_h - 6.0));
        painter.rect_filled(track, 3.0, p.header.gamma_multiply(0.6));
        // the lit character's eras: the track golden there
        for &(x0, x1) in &lit_eras {
            // fading in and out at the era's edges, as in the chart below
            let fade = 12.0f32.min((x1 - x0) / 2.0).max(0.5);
            let (a, b) = (x0.max(track.left()), x1.min(track.right()));
            let (y0, y1) = (track.top(), track.bottom());
            let colour = p.gold.gamma_multiply(0.35);
            let xs = [a, (x0 + fade).clamp(a, b), (x1 - fade).clamp(a, b), b];
            let alpha = |x: f32| ((x - x0) / fade).min((x1 - x) / fade).clamp(0.0, 1.0);
            let mut mesh = egui::Mesh::default();
            for w in xs.windows(2) {
                if w[1] - w[0] <= 0.0 {
                    continue;
                }
                let (ca, cb) = (colour.gamma_multiply(alpha(w[0])), colour.gamma_multiply(alpha(w[1])));
                let i = mesh.vertices.len() as u32;
                mesh.colored_vertex(pos2(w[0], y0), ca);
                mesh.colored_vertex(pos2(w[1], y0), cb);
                mesh.colored_vertex(pos2(w[1], y1), cb);
                mesh.colored_vertex(pos2(w[0], y1), ca);
                mesh.add_triangle(i, i + 1, i + 2);
                mesh.add_triangle(i, i + 2, i + 3);
            }
            painter.add(mesh);
        }
        // the stat: its pot and name
        if let Some(t) = lg_app::levelling::pot_item(data, stat, false).and_then(|id| icons.object(ui.ctx(), data, id, 22)) {
            painter.image(t.id(), Rect::from_center_size(pos2(r.left() + 11.0, track.center().y), vec2(22.0, 22.0)), full, Color32::WHITE);
        }
        crate::jtext::draw(&painter, pos2(r.left() + 28.0, track.center().y), Align2::LEFT_CENTER, STATS[stat], &small, p.ink_soft);
        let have = now.get(row).copied().unwrap_or_else(|| g.last().map_or(0, |x| x.2));
        // a bar for each dungeon an exaltation came in, in the pot's colour, as wide as what it gave
        let colour = POT_COLOURS[stat];
        // the gain of the exaltation pointed at in the line chart below: the one closest in time
        let blink = pointed
            .filter(|(st, _)| *st == stat)
            .and_then(|(_, t)| g.iter().enumerate().min_by_key(|(_, x)| (x.0 - t).abs()).map(|(k, _)| k));
        for (k, (_, before, after, place, start)) in g.iter().enumerate() {
            let gain = (after.min(&max) - before.min(&max)).max(0);
            if gain == 0 {
                continue;
            }
            let (x0, x1) = (x_at(axis.start[row][k]), x_at(axis.start[row][k] + gain));
            let bar = Rect::from_min_max(pos2(x0, track.top() + 2.0), pos2((x1 - 1.0).max(x0 + 2.0), track.bottom() - 2.0));
            // another character lit: this bar and its label faded
            let faded = !lit.is_empty() && !owner_of.get(start).is_some_and(|o| lit.contains(o));
            if blink == Some(k) {
                // blinking softly (a bright colour towards dark, a dark one towards light), a gold frame snug on it
                let bright = 0.299 * colour.r() as f32 + 0.587 * colour.g() as f32 + 0.114 * colour.b() as f32 > 150.0;
                let lit = if bright {
                    colour.lerp_to_gamma(Color32::BLACK, 0.35 * wave)
                } else {
                    colour.lerp_to_gamma(Color32::WHITE, 0.45 * wave)
                };
                let framed = bar.expand(2.0);
                painter.rect_filled(framed, 3.0, lit);
                painter.rect_stroke(framed, 3.0, Stroke::new(2.0, p.gold.gamma_multiply(0.4 + 0.6 * wave)), egui::StrokeKind::Inside);
                ui.ctx().request_repaint();
            } else if !faded {
                painter.rect_filled(bar, 2.0, colour);
                if !lit.is_empty() {
                    painter.rect_stroke(bar.expand(1.0), 2.0, Stroke::new(1.5, p.gold), egui::StrokeKind::Inside);
                }
            } else {
                painter.rect_filled(bar, 2.0, colour.gamma_multiply(0.25));
            }
            if bar.width() > 26.0 {
                crate::jtext::draw(
                    &painter,
                    bar.center(),
                    Align2::CENTER_CENTER,
                    &format!("+{gain}"),
                    &text(14.0),
                    Color32::WHITE.gamma_multiply(if faded { 0.3 } else { 1.0 }),
                );
            }
            // pointed at: its label rises in (and fades out once left); it stays while the pointer is on it, a click
            // on it opens the dungeon in Battles
            let key = (row, k);
            let on_label = open.is_some_and(|(o, r)| o == key && ui.rect_contains_pointer(r.expand(4.0)));
            let on = ui.rect_contains_pointer(bar.expand2(vec2(1.0, 2.0))) || on_label;
            let t = ui.ctx().animate_bool_with_time(egui::Id::unique(("exalt-gain-hover", class, row, k)), on, 0.16);
            if t > 0.0 {
                hovered.push((bar, gain, place.clone(), t, *start, key, on));
            }
        }
        // gold once full, else as the stat's name; a character lit: what it gained of the 75
        let mine: i32 =
            g.iter().filter(|x| owner_of.get(&x.4).is_some_and(|o| lit.contains(o))).map(|x| (x.2.min(max) - x.1.min(max)).max(0)).sum();
        let (label, ink) = if lit.is_empty() {
            (format!("{} / {max}", have.min(max)), if have >= max { p.gold } else { p.ink_soft })
        } else {
            // gold where this character finished the stat (its gain reaching the 75)
            let finished = lit_finished.contains(&stat);
            (
                format!("+{mine} / {max}"),
                if finished {
                    p.gold
                } else if mine > 0 {
                    p.ink_soft
                } else {
                    p.ink_muted
                },
            )
        };
        crate::jtext::draw(&painter, pos2(right + 16.0, track.center().y), Align2::LEFT_CENTER, &label, &small, ink);
        // the dungeons it came from, the most first: their portals after it
        let mut from: Vec<(&str, i32)> = Vec::new();
        for (_, before, after, place, _) in g {
            let gain = (after.min(&max) - before.min(&max)).max(0);
            if gain == 0 || place.trim().is_empty() {
                continue;
            }
            match from.iter_mut().find(|f| f.0 == place.as_str()) {
                Some(f) => f.1 += gain,
                None => from.push((place.as_str(), gain)),
            }
        }
        from.sort_by_key(|f| std::cmp::Reverse(f.1));
        let mut x = right + 76.0;
        for (place, n) in from {
            if x + 22.0 > r.right() {
                break;
            }
            let Some(pid) = crate::fame_bonuses::portal_id(data, place) else { continue };
            let ir = Rect::from_center_size(pos2(x + 11.0, track.center().y), vec2(22.0, 22.0));
            // (cut to its pixels and grown as the others, a small sprite too)
            icons.draw_portal(ui.ctx(), &painter, data, pid, ir, Color32::WHITE);
            widgets::quick_tip(ui, ir, ("exalt-from", class, row, place), &format!("{place}: +{n}"));
            x += 25.0;
        }
    }
    // the bar pointed at: "+x in" and its dungeon's portal above it, rising in
    for (bar, gain, place, t, start, key, on) in hovered {
        let k = 0.8 + 0.2 * t;
        let f = text(19.0 * k);
        let words = if place.trim().is_empty() { format!("+{gain}") } else { format!("+{gain} in") };
        let tw = painter.layout_no_wrap(words.clone(), f.clone(), p.ink).size().x;
        let icon = 32.0 * k;
        let portal = crate::fame_bonuses::portal_id(data, &place);
        let w = 16.0 * k + tw + if portal.is_some() { icon + 6.0 * k } else { 0.0 };
        let h = 40.0 * k;
        let cx = bar.center().x.clamp(left + w / 2.0, right - w / 2.0);
        let boxr = Rect::from_center_size(pos2(cx, bar.top() - 4.0 - h / 2.0 - 8.0 * (1.0 - t)), vec2(w, h));
        if on {
            open_now = Some((key, boxr));
            if ui.rect_contains_pointer(boxr) {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                if ui.input(|i| i.pointer.primary_clicked()) {
                    crate::window::open_later(ui.ctx(), format!("Battles:visit:{start}"));
                }
            }
        }
        painter.rect_filled(boxr, 5.0, p.paper.gamma_multiply(t));
        painter.rect_stroke(boxr, 5.0, Stroke::new(1.5, p.gold.gamma_multiply(0.8 * t)), egui::StrokeKind::Inside);
        crate::jtext::draw(
            &painter,
            pos2(boxr.left() + 8.0 * k, boxr.center().y),
            Align2::LEFT_CENTER,
            &words,
            &f,
            p.ink.gamma_multiply(t),
        );
        if let Some(pid) = portal {
            let at = pos2(boxr.left() + 8.0 * k + tw + 3.0 * k + icon / 2.0, boxr.center().y);
            icons.draw_portal(
                ui.ctx(),
                &painter,
                data,
                pid,
                Rect::from_center_size(at, vec2(icon, icon)),
                Color32::WHITE.gamma_multiply(t),
            );
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(open_id, open_now));
}

/// The potions' colours, by [`STATS`]: Life, Mana, Attack, Defense, Speed, Dexterity, Vitality, Wisdom.
const POT_COLOURS: [Color32; 8] = [
    Color32::from_rgb(0x2F, 0xC8, 0xD0),
    Color32::from_rgb(0xE6, 0xC2, 0x3A),
    Color32::from_rgb(0xA8, 0x4F, 0xD8),
    Color32::from_rgb(0x6E, 0x72, 0x7E),
    Color32::from_rgb(0x3F, 0xB8, 0x4E),
    Color32::from_rgb(0xF0, 0x8A, 0x2E),
    Color32::from_rgb(0xD8, 0x3A, 0x34),
    Color32::from_rgb(0x4E, 0x6C, 0xE8),
];
