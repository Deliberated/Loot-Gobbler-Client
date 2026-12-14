//! The Playbag's "Levelling and 8/8" viewpoint: one character's way along its fame, with where it reached level 20,
//! the stat pots it drank (the one maxing a stat in gold mist, the last one of 8/8 flagged) and the pots it got in
//! trades.

use crate::theme::Palette;
use crate::widgets::{self, text};
use egui::{Align2, Color32, Rect, Sense, Stroke, Ui, pos2, vec2};
use lg_app::App;
use lg_app::levelling::{Kind, STATS};

/// The setting keeping the character shown (its id; unset: the one played last).
const CHAR_KEY: &str = "levellingChar";
/// The setting keeping whether every character's chip shows.
const ALL_KEY: &str = "levellingAll";
/// The chips shown before "+N more".
const CHIPS: usize = 12;
const ICON: f32 = 26.0;
const ROAD_H: f32 = 300.0;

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

/// How much one pot of a stat gives.
fn per_pot(stat: usize) -> i32 {
    if stat < 2 { 5 } else { 1 }
}

pub fn section(ui: &mut Ui, p: &Palette, app: &App, props: &lg_app::properties::Properties, icons: &mut crate::icons::Icons) {
    let data = app.world.data();
    let mut chars: Vec<&lg_app::characters::Char> = app.characters.all().filter(|c| c.level > 0).collect();
    chars.sort_by_key(|c| std::cmp::Reverse(c.fame));
    if chars.is_empty() {
        widgets::muted(ui, "Play a character to see it here.");
        return;
    }
    let picked = props.get(CHAR_KEY).and_then(|v| v.parse::<i32>().ok());
    let on = picked
        .filter(|id| chars.iter().any(|c| c.char_id == *id))
        .or(Some(app.characters.current_char_id).filter(|id| chars.iter().any(|c| c.char_id == *id)))
        .unwrap_or(chars[0].char_id);
    let all = props.get(ALL_KEY) == Some("true");
    let f = text(19.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        let shown: Vec<_> = chars.iter().enumerate().filter(|(i, c)| all || *i < CHIPS || c.char_id == on).map(|(_, c)| *c).collect();
        let more = chars.len() - shown.len();
        for c in shown {
            if crate::loot_road::char_chip(ui, p, icons, data, Some(c), &format!("{} fame", thousands(c.fame)), c.char_id == on, &f) {
                crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(CHAR_KEY.into(), c.char_id.to_string()));
            }
        }
        if more > 0 || all {
            let label = if all { "Fewer".to_string() } else { format!("+{more} more") };
            if crate::loot_road::chip(ui, p, &label, &f) {
                crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(ALL_KEY.into(), (!all).to_string()));
            }
        }
    });
    let Some(c) = app.characters.get(on) else { return };
    ui.add_space(14.0);
    level_road(ui, p, app, c);
    ui.add_space(14.0);
    stats_row(ui, p, app, icons, c);
    ui.add_space(10.0);
    road(ui, p, app, icons, c);
    ui.add_space(6.0);
    legend(ui, p);
}

/// "1h 05m", "12 min", "40 s".
fn duration(ms: i64) -> String {
    let s = ms.max(0) / 1000;
    match s {
        s if s >= 3600 => format!("{}h {:02}m", s / 3600, s % 3600 / 60),
        s if s >= 60 => format!("{} min", s / 60),
        s => format!("{s} s"),
    }
}

/// The way from level 1 to 20 along the time played: a stop at each level reached, the gaps as long as the play
/// between them (each stop given room for its number).
fn level_road(ui: &mut Ui, p: &Palette, app: &App, c: &lg_app::characters::Char) {
    let levels: Vec<&lg_app::levelling::Mark> =
        app.levelling.of(c.char_id).filter(|m| matches!(m.kind, Kind::Level(l) if l <= 20)).collect();
    let f = text(16.0);
    let small = text(14.0);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 84.0), Sense::hover());
    let painter = ui.painter();
    crate::jtext::draw(painter, pos2(r.left(), r.top() + 10.0), Align2::LEFT_CENTER, "Levelling up", &f, p.ink);
    if levels.is_empty() {
        let why = if c.level >= 20 {
            "Level 20 was reached before the Gobbler wrote level-ups down: a new character shows each level here."
        } else {
            "The Gobbler writes each level-up down from now on, while you play this character."
        };
        crate::jtext::draw(painter, pos2(r.left(), r.top() + 46.0), Align2::LEFT_CENTER, why, &small, p.ink_muted);
        return;
    }
    // the time played up to a moment (the breaks between plays left out)
    let sessions = lg_app::characters::Characters::sessions(c, 0);
    let played = |t: i64| -> i64 { sessions.iter().map(|s| (t.min(s.end) - s.start).max(0)).sum() };
    // level 1: the character's first reading, if before the first level-up recorded
    let first_at = c.samples.first().map(|s| s.t).filter(|t| *t < levels[0].at);
    let mut stops: Vec<(i32, i64, i64)> = Vec::new(); // level, time played, fame
    if let (Some(t), Kind::Level(l)) = (first_at, levels[0].kind)
        && l == 2
    {
        stops.push((1, played(t), 0));
    }
    for m in &levels {
        if let Kind::Level(l) = m.kind {
            stops.push((l, played(m.at), m.fame));
        }
    }
    let (left, right) = (r.left() + 30.0, r.right() - 280.0);
    let line_y = r.top() + 46.0;
    let t0 = stops[0].1;
    let span = (stops.last().map_or(0, |s| s.1) - t0).max(1) as f32;
    // by time played, each stop at least this far from the one before, then the whole fitted in
    const GAP: f32 = 30.0;
    let mut xs: Vec<f32> = Vec::new();
    for s in &stops {
        let x = (s.1 - t0) as f32 / span * (right - left);
        xs.push(xs.last().map_or(x, |&prev| x.max(prev + GAP)));
    }
    let wide = xs.last().copied().unwrap_or(0.0).max(1.0);
    let xs: Vec<f32> = xs.iter().map(|x| left + x / wide.max(right - left) * (right - left)).collect();
    let end = *xs.last().unwrap_or(&left);
    painter.line_segment([pos2(left, line_y), pos2(end, line_y)], Stroke::new(3.0, p.gold.gamma_multiply(0.7)));
    let reached = stops.last().map_or(0, |s| s.0);
    for (k, (&(l, t, fame), &x)) in stops.iter().zip(xs.iter()).enumerate() {
        let twenty = l >= 20;
        let rad = if twenty { 13.0 } else { 10.0 };
        painter.circle(pos2(x, line_y), rad, if twenty { p.gold } else { p.header }, Stroke::new(1.5, p.gold));
        crate::jtext::draw(
            painter,
            pos2(x, line_y),
            Align2::CENTER_CENTER,
            &l.to_string(),
            &small,
            if twenty { p.on_accent } else { p.gold },
        );
        let tip = format!("Level {l} after {} played, at {} fame", duration(t - t0), thousands(fame));
        widgets::quick_tip(ui, Rect::from_center_size(pos2(x, line_y), vec2(rad * 2.0, rad * 2.0)), ("level-stop", k), &tip);
    }
    let total = stops.last().map_or(0, |s| s.1) - t0;
    let said = if reached >= 20 {
        format!("level 20 in {} played", duration(total))
    } else {
        format!("level {reached} so far, {} played", duration(total))
    };
    crate::jtext::draw(painter, pos2(end + 20.0, line_y), Align2::LEFT_CENTER, &said, &f, p.gold);
}

/// The 8 stats as they are now: maxed in gold, else how many pots are left.
fn stats_row(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, c: &lg_app::characters::Char) {
    let data = app.world.data();
    let Some(max) = data.class(c.class_type).map(|k| k.max_stats) else { return };
    let base = c.base_stats.clone().unwrap_or_default();
    let w = ui.available_width();
    let cell = (w / 8.0).floor();
    let (r, _) = ui.allocate_exact_size(vec2(w, 54.0), Sense::hover());
    let painter = ui.painter();
    let f = text(16.0);
    let small = text(14.0);
    for s in 0..8 {
        let cr = Rect::from_min_size(pos2(r.left() + s as f32 * cell, r.top()), vec2(cell - 8.0, 54.0));
        let now = base.get(s).copied();
        let maxed = now.is_some_and(|n| n >= max[s]);
        painter.rect_filled(cr, 10.0, if maxed { p.gold.gamma_multiply(0.18) } else { p.header });
        painter.rect_stroke(cr, 10.0, Stroke::new(1.0, if maxed { p.gold } else { p.line }), egui::StrokeKind::Inside);
        let ir = Rect::from_center_size(pos2(cr.left() + 8.0 + ICON / 2.0, cr.center().y), vec2(ICON, ICON));
        if let Some(t) = lg_app::levelling::pot_item(data, s, false).and_then(|id| icons.object(ui.ctx(), data, id, ICON as u32)) {
            painter.image(t.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        let x = ir.right() + 8.0;
        crate::jtext::draw(painter, pos2(x, cr.center().y - 9.0), Align2::LEFT_CENTER, STATS[s], &f, if maxed { p.gold } else { p.ink });
        let under = match now {
            None => "not seen yet".to_string(),
            Some(_) if maxed => "maxed".to_string(),
            Some(n) => {
                let left = (max[s] - n + per_pot(s) - 1) / per_pot(s);
                format!("{left} {} to go", if left == 1 { "pot" } else { "pots" })
            }
        };
        crate::jtext::draw(painter, pos2(x, cr.center().y + 10.0), Align2::LEFT_CENTER, &under, &small, p.ink_muted);
        if let Some(n) = now {
            widgets::quick_tip(ui, cr, ("levelling-stat", s), &format!("{}: {n} of {}", STATS[s], max[s]));
        }
    }
}

/// The character's fame as a road from 0 to now: level 20 on it, the pots drunk above it and the pots traded below.
fn road(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, c: &lg_app::characters::Char) {
    let data = app.world.data();
    let max = data.class(c.class_type).map(|k| k.max_stats);
    let marks: Vec<&lg_app::levelling::Mark> = app.levelling.of(c.char_id).collect();
    let end = marks.iter().map(|m| m.fame).chain([c.fame]).max().unwrap_or(0).max(1);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, ROAD_H), Sense::hover());
    let painter = ui.painter();
    let (left, right) = (r.left() + 30.0, r.right() - 170.0);
    let line_y = r.top() + 130.0;
    let x_of = |fame: i64| left + (right - left) * (fame.clamp(0, end) as f32 / end as f32);
    let small = text(14.0);
    let f = text(16.0);
    // the road and its fame
    painter.line_segment([pos2(left, line_y), pos2(right, line_y)], Stroke::new(3.0, p.gold));
    painter.circle_filled(pos2(left, line_y), 5.0, p.gold);
    painter.circle_stroke(pos2(right, line_y), 6.0, Stroke::new(2.0, p.gold));
    crate::jtext::draw(painter, pos2(right + 14.0, line_y), Align2::LEFT_CENTER, &format!("{} fame", thousands(c.fame)), &f, p.gold);
    if marks.is_empty() {
        crate::jtext::draw(
            painter,
            pos2((left + right) / 2.0, line_y - 50.0),
            Align2::CENTER_CENTER,
            "Nothing recorded yet: the Gobbler writes down levels and pots from now on, while you play this character.",
            &f,
            p.ink_muted,
        );
        return;
    }
    // level 20: a gold post on the road
    if let Some(m) = marks.iter().find(|m| matches!(m.kind, Kind::Level(l) if l >= 20)) {
        let x = x_of(m.fame);
        painter.line_segment([pos2(x, line_y - 14.0), pos2(x, line_y + 14.0)], Stroke::new(3.0, p.gold));
        let lr = Rect::from_center_size(pos2(x, line_y + 30.0), vec2(74.0, 22.0));
        painter.rect_filled(lr, 11.0, p.gold);
        crate::jtext::draw(painter, lr.center(), Align2::CENTER_CENTER, "Level 20", &small, p.on_accent);
        widgets::quick_tip(
            ui,
            lr.union(Rect::from_center_size(pos2(x, line_y), vec2(10.0, 28.0))),
            ("levelling-20", c.char_id),
            &format!("Level 20 at {} fame, {}", thousands(m.fame), app.zone.local_date_time(m.at)),
        );
    }
    // the pots drunk, above the road: piled up where they come close
    let mut piles: Vec<(f32, Vec<&lg_app::levelling::Mark>)> = Vec::new();
    for m in marks.iter().filter(|m| matches!(m.kind, Kind::Stat(..))) {
        let x = x_of(m.fame);
        match piles.last_mut() {
            Some((px, v)) if x - *px < ICON + 2.0 => v.push(m),
            _ => piles.push((x, vec![m])),
        }
    }
    // the stats maxed so far, for the pot that made 8/8
    let mut maxed = [false; 8];
    if let Some(mx) = max {
        // stats maxed before the first pot recorded count as maxed already
        for (s, done) in maxed.iter_mut().enumerate() {
            let first = marks.iter().find_map(|m| match m.kind {
                Kind::Stat(st, from, ..) if st == s => Some(from),
                _ => None,
            });
            *done = first.is_some_and(|f| f >= mx[s])
                || (first.is_none() && c.base_stats.as_ref().and_then(|b| b.get(s)).is_some_and(|v| *v >= mx[s]));
        }
    }
    const SHOWN: usize = 4;
    for (k, (x, pile)) in piles.iter().enumerate() {
        for (j, m) in pile.iter().enumerate() {
            let Kind::Stat(s, from, to, greater) = m.kind else { continue };
            let maxing = max.is_some_and(|mx| to >= mx[s] && from < mx[s]);
            let eight = maxing && !maxed[s] && {
                maxed[s] = true;
                maxed.iter().all(|d| *d)
            };
            if j >= SHOWN {
                continue;
            }
            let cy = line_y - 22.0 - j as f32 * (ICON + 2.0);
            let ir = Rect::from_center_size(pos2(*x, cy), vec2(ICON, ICON));
            if maxing {
                widgets::golden_mist(painter, ir.center(), ICON * 0.6);
            }
            if let Some(t) = lg_app::levelling::pot_item(data, s, greater > 0).and_then(|id| icons.object(ui.ctx(), data, id, ICON as u32))
            {
                painter.image(t.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            if eight {
                let fx = ir.right() - 1.0;
                painter.line_segment([pos2(fx, ir.top() - 8.0), pos2(fx, ir.top() + 2.0)], Stroke::new(1.5, p.gold));
                painter.add(egui::Shape::convex_polygon(
                    vec![pos2(fx, ir.top() - 8.0), pos2(fx + 8.0, ir.top() - 5.5), pos2(fx, ir.top() - 3.0)],
                    p.gold,
                    Stroke::NONE,
                ));
                crate::jtext::draw(painter, pos2(fx + 10.0, ir.top() - 6.0), Align2::LEFT_CENTER, "8/8", &small, p.gold);
            }
            // a greater pot gives twice a pot's
            let plain = ((to - from - greater * 2 * per_pot(s)).max(0) + per_pot(s) - 1) / per_pot(s);
            let what = match (plain, greater) {
                (0, 1) => format!("Greater Potion of {}", STATS[s]),
                (1, 0) => format!("Potion of {}", STATS[s]),
                (n, 0) => format!("{n} pots of {}", STATS[s]),
                (0, g) => format!("{g} greater pots of {}", STATS[s]),
                (n, g) => format!("{} pots of {} ({g} greater)", n + g, STATS[s]),
            };
            let tail = if eight {
                ", and 8/8"
            } else if maxing {
                ", maxed"
            } else {
                ""
            };
            widgets::quick_tip(
                ui,
                ir,
                ("levelling-pot", k, j),
                &format!("{what}: {from} to {to}{tail}\nat {} fame, {}", thousands(m.fame), app.zone.local_date_time(m.at)),
            );
        }
        if pile.len() > SHOWN {
            let top = line_y - 22.0 - SHOWN as f32 * (ICON + 2.0);
            crate::jtext::draw(painter, pos2(*x, top + 6.0), Align2::CENTER_CENTER, &format!("+{}", pile.len() - SHOWN), &small, p.gold);
        }
        if !pile.is_empty() {
            painter.line_segment([pos2(*x, line_y - 8.0), pos2(*x, line_y - 3.0)], Stroke::new(1.0, p.gold.gamma_multiply(0.6)));
        }
    }
    // the pots got in trades, below the road
    // each in the first of three rows with room for it (its picture and count)
    let mut ends = [f32::NEG_INFINITY; 3];
    for (k, m) in marks.iter().enumerate() {
        let Kind::Traded(s, n, greater) = m.kind else { continue };
        let x = x_of(m.fame);
        // all greater: the greater pot's picture; some: said beside it
        let label = if greater > 0 && greater < n { format!("×{n} ({greater} greater)") } else { format!("×{n}") };
        let lw = painter.layout_no_wrap(label.clone(), small.clone(), p.ink_soft).size().x;
        let row = ends
            .iter()
            .position(|e| x - ICON / 2.0 > *e + 4.0)
            .unwrap_or_else(|| ends.iter().enumerate().min_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |(i, _)| i));
        ends[row] = x + ICON / 2.0 + 3.0 + lw;
        let cy = line_y + 66.0 + row as f32 * (ICON + 4.0);
        let ir = Rect::from_center_size(pos2(x, cy), vec2(ICON, ICON));
        painter.line_segment([pos2(x, line_y + 3.0), pos2(x, ir.top())], Stroke::new(1.0, p.ink_muted));
        if let Some(t) = lg_app::levelling::pot_item(data, s, greater == n).and_then(|id| icons.object(ui.ctx(), data, id, ICON as u32)) {
            painter.image(t.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        crate::jtext::draw(painter, pos2(ir.right() + 3.0, cy), Align2::LEFT_CENTER, &label, &small, p.ink_soft);
        widgets::quick_tip(
            ui,
            ir,
            ("levelling-trade", k),
            &format!(
                "Got {n} {}{} of {} in a trade\nat {} fame, {}",
                if greater == n { "greater " } else { "" },
                if n == 1 { "pot" } else { "pots" },
                STATS[s],
                thousands(m.fame),
                app.zone.local_date_time(m.at)
            ),
        );
    }
}

fn legend(ui: &mut Ui, p: &Palette) {
    let f = text(15.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(18.0, 6.0);
        for t in [
            "Above the road: the pots drunk, at the fame you had then",
            "Gold mist: the pot that maxed a stat",
            "Below: level 20 and the pots got in trades (×how many)",
        ] {
            ui.label(egui::RichText::new(t).font(f.clone()).color(p.ink_muted));
        }
    });
}
