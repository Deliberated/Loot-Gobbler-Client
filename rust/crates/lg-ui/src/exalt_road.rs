//! The Playbag's "Exaltations" viewpoint: one class's road to its exaltations. Each character of the class adds a
//! stretch to it: first its way to level 20 and 8/8 (what a class has to do again with every new character), then
//! along its fame the exaltations the class gained while it was played.

use crate::theme::Palette;
use crate::widgets::{self, text};
use egui::{Align2, Color32, Rect, Sense, Stroke, Ui, pos2, vec2};
use lg_app::App;
use lg_app::characters::Char;
use lg_app::levelling::{Kind, Mark, STATS};

/// The setting keeping the class shown (its type; unset: the class played last).
const CLASS_KEY: &str = "exaltClass";
/// The share of a character's stretch its way to 20 and 8/8 takes; the rest is its exaltations.
const PREP: f32 = 0.35;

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

/// Whether the Gobbler tracked a character for the levelling (and so the exaltations).
fn tracked(app: &App, c: &Char) -> bool {
    app.levelling.of(c.char_id).next().is_some() || app.levelling.played_of(c.char_id) > 0
}

/// Whether a character has all 8 stats at its class's most.
fn eight(app: &App, c: &Char) -> bool {
    let base = c.base_stats.clone().unwrap_or_default();
    app.world.data().class(c.class_type).is_some_and(|k| base.len() >= 8 && (0..8).all(|s| base[s] >= k.max_stats[s]))
}

/// How many of the 8 stats are at their most.
fn maxed(app: &App, c: &Char) -> usize {
    let base = c.base_stats.clone().unwrap_or_default();
    app.world.data().class(c.class_type).map_or(0, |k| (0..8.min(base.len())).filter(|&s| base[s] >= k.max_stats[s]).count())
}

pub fn section(ui: &mut Ui, p: &Palette, app: &App, props: &lg_app::properties::Properties, icons: &mut crate::icons::Icons) {
    let data = app.world.data();
    // the classes with a character tracked, the one played last first
    let mut classes: Vec<(i32, &Char)> = Vec::new();
    for c in app.characters.all().filter(|c| c.level > 0 && tracked(app, c)) {
        match classes.iter_mut().find(|(k, _)| *k == c.class_type) {
            Some((_, latest)) if c.last_played > latest.last_played => *latest = c,
            Some(_) => {}
            None => classes.push((c.class_type, c)),
        }
    }
    classes.sort_by_key(|(_, c)| std::cmp::Reverse(c.last_played));
    if classes.is_empty() {
        widgets::muted(ui, "Play a character to see its class here.");
        return;
    }
    let saved = props.get(CLASS_KEY).and_then(|v| v.parse::<i32>().ok());
    let on = saved.filter(|k| classes.iter().any(|(c, _)| c == k)).unwrap_or(classes[0].0);
    let f = text(19.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        for (k, c) in &classes {
            let total = lg_app::exalt_store::total(app.exalts.progress(*k).map(Vec::as_slice));
            // the class's own face, not a character's skin and dyes (and never as dead)
            let face = Char { skin: 0, tex1: 0, tex2: 0, alive: true, ..(*c).clone() };
            if crate::loot_road::char_chip(ui, p, icons, data, Some(&face), &format!("{total} of 40 exalts"), *k == on, &f) {
                crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(CLASS_KEY.into(), k.to_string()));
            }
        }
    });
    ui.add_space(14.0);
    road(ui, p, app, icons, on);
}

/// A sign above the bar: an exaltation (its stat's pot, its level), where along it.
struct Sign {
    x: f32,
    stat: usize,
    level: i32,
    tip: String,
}

fn road(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, class: i32) {
    let data = app.world.data();
    // the class's characters, the oldest first: each a stretch of the bar
    let mut chars: Vec<&Char> = app.characters.all().filter(|c| c.class_type == class && c.level > 0 && tracked(app, c)).collect();
    chars.sort_by_key(|c| c.char_id);
    let small = text(14.0);
    let f = text(16.0);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 140.0), Sense::hover());
    let painter = ui.painter().clone();
    let (left, right) = (r.left() + 20.0, r.right() - 200.0);
    let bar_y = r.top() + 80.0;
    let gap = 10.0;
    let each = ((right - left) - gap * (chars.len().saturating_sub(1)) as f32) / chars.len().max(1) as f32;
    let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let mut signs: Vec<Sign> = Vec::new();
    let mut any = false;
    for (k, c) in chars.iter().enumerate() {
        let x0 = left + k as f32 * (each + gap);
        let x1 = x0 + each;
        let xp = x0 + each * PREP;
        let marks: Vec<&Mark> = app.levelling.of(c.char_id).collect();
        // its way to 20 (the first half of it) and 8/8 (the second), filled as far as it got
        let twenty = c.level >= 20;
        let done = eight(app, c);
        let prep_fill = if done {
            1.0
        } else if twenty {
            0.5 + 0.5 * maxed(app, c) as f32 / 8.0
        } else {
            0.5 * c.level as f32 / 20.0
        };
        let track = Rect::from_min_max(pos2(x0, bar_y - 5.0), pos2(x1, bar_y + 5.0));
        painter.rect_filled(track, 5.0, p.header);
        let prep = Rect::from_min_max(track.min, pos2(x0 + (xp - x0) * prep_fill, track.max.y));
        painter.rect_filled(prep, 5.0, p.gold.gamma_multiply(0.45));
        // then its exaltations along its fame, from where it became 8/8 (or where it was first watched) to now
        let from = if done {
            marks.iter().filter(|m| matches!(m.kind, Kind::Stat(..))).map(|m| m.fame).max().or(marks.iter().map(|m| m.fame).min()).unwrap_or(0)
        } else {
            c.fame
        };
        let to = marks.iter().map(|m| m.fame).chain([c.fame]).max().unwrap_or(0).max(from);
        let x_of = |fame: i64| xp + (x1 - xp) * ((fame - from) as f32 / (to - from).max(1) as f32).clamp(0.0, 1.0);
        if done {
            painter.rect_filled(Rect::from_min_max(pos2(xp, track.min.y), track.max), 5.0, p.gold.gamma_multiply(0.85));
        }
        painter.rect_stroke(track, 5.0, Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
        // the steps: level 20 halfway along its way, 8/8 at its end
        let step = |x: f32, label: &str, lit: bool, tip: &str, id: (&str, i32)| {
            let c = pos2(x, bar_y);
            let rad = if label.len() > 2 { 13.0 } else { 11.0 };
            painter.circle(c, rad, if lit { p.gold } else { p.header }, Stroke::new(1.5, p.gold));
            crate::jtext::draw(&painter, c, Align2::CENTER_CENTER, label, &text(12.0), if lit { p.on_accent } else { p.gold });
            widgets::quick_tip(ui, Rect::from_center_size(c, vec2(2.0 * rad, 2.0 * rad)), id, tip);
        };
        step(x0 + (xp - x0) * 0.5, "20", twenty, if twenty { "Level 20" } else { "Level 20: not yet" }, ("exalt-20", c.char_id));
        let eight_tip = if done { "8/8".to_string() } else { format!("8/8: {} of 8 stats at their most", maxed(app, c)) };
        step(xp, "8/8", done, &eight_tip, ("exalt-88", c.char_id));
        // the character, at the start of its stretch
        if let Some(t) = icons.skin(ui.ctx(), data, if c.skin > 0 { c.skin } else { c.class_type }, c.tex1, c.tex2, 28) {
            let fr = Rect::from_center_size(pos2(x0 + 12.0, bar_y + 28.0), vec2(28.0, 28.0));
            if !c.alive {
                crate::playbag::halo(&painter, fr, 0.6);
            }
            painter.image(t.id(), fr, full, if c.alive { Color32::WHITE } else { Color32::from_white_alpha(170) });
            let state = if c.alive { "" } else { ", dead" };
            widgets::quick_tip(ui, fr, ("exalt-char", c.char_id), &format!("{}, {} fame{state}", c.class_name, thousands(c.fame)));
        }
        // its exaltations
        for m in &marks {
            let Kind::Exalt(s, l) = m.kind else { continue };
            any = true;
            let place = if m.from.trim().is_empty() { String::new() } else { format!(" in {}", m.from) };
            let tip = format!(
                "{} exaltation {l} of 5{place}\nat {} fame, {}",
                STATS[s],
                thousands(m.fame),
                app.zone.local_date_time(m.at)
            );
            signs.push(Sign { x: x_of(m.fame), stat: s, level: l, tip });
        }
    }
    // the exaltations above the bar: each its stat's pot with its level, those close together piled with their count
    signs.sort_by(|a, b| a.x.total_cmp(&b.x));
    let mut piles: Vec<Vec<&Sign>> = Vec::new();
    for g in &signs {
        match piles.last_mut() {
            Some(pile) if g.x - pile[0].x < 22.0 => pile.push(g),
            _ => piles.push(vec![g]),
        }
    }
    for (k, pile) in piles.iter().enumerate() {
        let c = pos2(pile[0].x, bar_y - 26.0);
        for back in (1..pile.len().min(3)).rev() {
            let g = pile[back];
            if let Some(t) = lg_app::levelling::pot_item(data, g.stat, false).and_then(|id| icons.object(ui.ctx(), data, id, 20)) {
                let at = c + vec2(3.0 * back as f32, -3.0 * back as f32);
                painter.image(t.id(), Rect::from_center_size(at, vec2(20.0, 20.0)), full, Color32::from_white_alpha(140));
            }
        }
        let g = pile[0];
        if let Some(t) = lg_app::levelling::pot_item(data, g.stat, false).and_then(|id| icons.object(ui.ctx(), data, id, 20)) {
            painter.image(t.id(), Rect::from_center_size(c, vec2(20.0, 20.0)), full, Color32::WHITE);
        }
        // the level gained, or how many piled
        let (badge, fill) = if pile.len() > 1 { (pile.len().to_string(), p.gold) } else { (g.level.to_string(), p.header) };
        let bc = c + vec2(11.0, 8.0);
        painter.circle(bc, 7.0, fill, Stroke::new(1.0, p.gold));
        crate::jtext::draw(&painter, bc, Align2::CENTER_CENTER, &badge, &text(11.0), if pile.len() > 1 { p.on_accent } else { p.gold });
        let tip: Vec<&str> = pile.iter().map(|g| g.tip.as_str()).collect();
        widgets::quick_tip(ui, Rect::from_center_size(c, vec2(24.0, 24.0)), ("exalt-sign", k), &tip.join("\n\n"));
    }
    let total = lg_app::exalt_store::total(app.exalts.progress(class).map(Vec::as_slice));
    crate::jtext::draw(&painter, pos2(right + 16.0, bar_y), Align2::LEFT_CENTER, &format!("{total} of 40 exalts"), &f, p.gold);
    if !any {
        let note = "Exaltations are written down from now on, while you play an 8/8 character of this class.";
        crate::jtext::draw(&painter, pos2(left, r.bottom() - 10.0), Align2::LEFT_CENTER, note, &small, p.ink_muted);
    }
}
