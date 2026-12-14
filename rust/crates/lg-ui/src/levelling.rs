//! The Playbag's "Levelling and 8/8" viewpoint: one character's way as a bar with a slider (its level-ups while below
//! 20; from 20 on, along its fame, the stat pots it drank and the ones it got in trades), and below it the 8 stats'
//! pots drunk up to the slider.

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
    // the living ones by when last played (the latest first), the dead ones by fame
    chars.sort_by_key(|c| std::cmp::Reverse(if c.alive { (1, c.last_played) } else { (0, c.fame) }));
    if chars.is_empty() {
        widgets::muted(ui, "Play a character to see it here.");
        return;
    }
    // a new character in focus is picked: while the pick saved is still the one from before it came into focus (another
    // picked afterwards stays until the focus changes again)
    let focus = crate::focus::focused_char(app, props).map(|c| c.char_id);
    let seen_id = egui::Id::unique("levelling-focus-seen");
    let saved = props.get(CHAR_KEY).and_then(|v| v.parse::<i32>().ok());
    let (seen, stale): (Option<i32>, Option<i32>) = ui.data(|d| d.get_temp(seen_id)).unwrap_or((None, None));
    let stale = if ui.data(|d| d.get_temp::<(Option<i32>, Option<i32>)>(seen_id)).is_none() || seen != focus {
        ui.data_mut(|d| d.insert_temp(seen_id, (focus, saved)));
        if let Some(id) = focus {
            crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(CHAR_KEY.into(), id.to_string()));
        }
        saved
    } else {
        stale
    };
    let picked = if focus.is_some() && saved == stale { focus } else { saved };
    let on = picked
        .filter(|id| chars.iter().any(|c| c.char_id == *id))
        .or(Some(app.characters.current_char_id).filter(|id| chars.iter().any(|c| c.char_id == *id)))
        .unwrap_or(chars[0].char_id);
    let all = props.get(ALL_KEY) == Some("true");
    let f = text(19.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        // the living characters, then the dead ones, a line between
        let ordered: Vec<_> = chars.iter().copied().filter(|c| c.alive).chain(chars.iter().copied().filter(|c| !c.alive)).collect();
        let shown: Vec<_> = ordered.iter().enumerate().filter(|(i, c)| all || *i < CHIPS || c.char_id == on).map(|(_, c)| *c).collect();
        let more = chars.len() - shown.len();
        let mut living: Option<bool> = None;
        for c in shown {
            if living.is_some_and(|l| l != c.alive) {
                crate::loot_road::separator(ui, p);
            }
            living = Some(c.alive);
            if crate::loot_road::char_chip(ui, p, icons, data, Some(c), &format!("{} fame", thousands(c.fame)), c.char_id == on, &f) {
                crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(CHAR_KEY.into(), c.char_id.to_string()));
            }
        }
        if chars.len() > CHIPS && (more > 0 || all) {
            let label = if all { "Fewer".to_string() } else { format!("+{more} more") };
            if crate::loot_road::chip(ui, p, &label, &f) {
                crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(ALL_KEY.into(), (!all).to_string()));
            }
        }
    });
    let Some(c) = app.characters.get(on) else { return };
    ui.add_space(14.0);
    let at = progress(ui, p, app, icons, c);
    ui.add_space(16.0);
    stat_bars(ui, p, app, icons, c, at);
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

/// The way the bar goes along: below level 20 the time played, from 20 on the fame.
struct Axis {
    by_fame: bool,
    from: i64,
    to: i64,
    /// The play: to tell the time played up to a moment (the breaks left out).
    sessions: Vec<lg_app::characters::Session>,
}

impl Axis {
    fn of(c: &lg_app::characters::Char, marks: &[&lg_app::levelling::Mark]) -> Axis {
        let sessions = lg_app::characters::Characters::sessions(c, 0);
        if c.level >= 20 {
            let from = marks.iter().find(|m| matches!(m.kind, Kind::Level(l) if l >= 20)).map_or(0, |m| m.fame);
            let to = marks.iter().map(|m| m.fame).chain([c.fame]).max().unwrap_or(0);
            Axis { by_fame: true, from, to, sessions }
        } else {
            let mut a = Axis { by_fame: false, from: 0, to: 0, sessions };
            a.to = a.played(i64::MAX);
            a
        }
    }

    fn played(&self, t: i64) -> i64 {
        self.sessions.iter().map(|s| (t.min(s.end) - s.start).max(0)).sum()
    }

    /// Where a mark is along it.
    fn value(&self, m: &lg_app::levelling::Mark) -> i64 {
        if self.by_fame { m.fame } else { self.played(m.at) }
    }

    /// 0 at the start, 1 at now.
    fn share(&self, v: i64) -> f32 {
        ((v - self.from) as f32 / (self.to - self.from).max(1) as f32).clamp(0.0, 1.0)
    }

    fn say(&self, v: i64) -> String {
        if self.by_fame { format!("{} fame", thousands(v)) } else { format!("{} played", duration(v - self.from)) }
    }
}

/// The character's bar: its level-ups (below 20) or, from 20 on, the pots drunk above it and the ones got in trades
/// below it; a slider along it (at now unless moved). The point it stands at along the bar, for the stats below.
fn progress(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, c: &lg_app::characters::Char) -> i64 {
    let data = app.world.data();
    let marks: Vec<&lg_app::levelling::Mark> = app.levelling.of(c.char_id).collect();
    let axis = Axis::of(c, &marks);
    let small = text(14.0);
    let f = text(16.0);
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(w, 150.0), Sense::click_and_drag());
    let painter = ui.painter().clone();
    let (left, right) = (r.left() + 60.0, r.right() - 200.0);
    let bar_y = r.top() + 92.0;
    let x_of = |share: f32| left + (right - left) * share;
    // the slider: where it was left (a share of the bar), at now when never moved
    let sid = egui::Id::unique("levelling-slider").with(c.char_id);
    let mut share: f32 = ui.data(|d| d.get_temp(sid)).unwrap_or(1.0);
    if (resp.dragged() || resp.clicked())
        && let Some(q) = resp.interact_pointer_pos()
    {
        share = ((q.x - left) / (right - left)).clamp(0.0, 1.0);
        ui.data_mut(|d| d.insert_temp(sid, share));
    }
    if resp.double_clicked() {
        share = 1.0;
        ui.data_mut(|d| d.insert_temp(sid, share));
    }
    let at = axis.from + ((axis.to - axis.from) as f32 * share).round() as i64;
    // the bar: its start (level 20 held there, or level 1), the part up to the slider gold
    let start = pos2(left - 30.0, bar_y);
    if axis.by_fame {
        painter.circle(start, 16.0, p.gold, Stroke::NONE);
        crate::jtext::draw(&painter, start, Align2::CENTER_CENTER, "20", &f, p.on_accent);
        widgets::quick_tip(
            ui,
            Rect::from_center_size(start, vec2(32.0, 32.0)),
            ("levelling-20", c.char_id),
            "Level 20: the pots start here",
        );
    } else {
        painter.circle(start, 12.0, p.header, Stroke::new(1.5, p.gold));
        crate::jtext::draw(&painter, start, Align2::CENTER_CENTER, "1", &small, p.gold);
    }
    let track = Rect::from_min_max(pos2(left, bar_y - 6.0), pos2(right, bar_y + 6.0));
    painter.rect_filled(track, 6.0, p.header);
    painter.rect_filled(Rect::from_min_max(track.min, pos2(x_of(share), track.max.y)), 6.0, p.gold.gamma_multiply(0.85));
    painter.rect_stroke(track, 6.0, Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
    let now = if axis.by_fame { format!("{} fame", thousands(c.fame)) } else { format!("level {}", c.level) };
    crate::jtext::draw(&painter, pos2(right + 16.0, bar_y), Align2::LEFT_CENTER, &now, &f, p.gold);
    if axis.by_fame {
        // the pots drunk above the bar, piled up where they come close
        const PILE: usize = 3;
        let mut piles: Vec<(f32, Vec<&lg_app::levelling::Mark>)> = Vec::new();
        for m in marks.iter().filter(|m| matches!(m.kind, Kind::Stat(..))) {
            let x = x_of(axis.share(axis.value(m)));
            match piles.last_mut() {
                Some((px, v)) if x - *px < ICON - 4.0 => v.push(m),
                _ => piles.push((x, vec![m])),
            }
        }
        for (k, (x, pile)) in piles.iter().enumerate() {
            let past = axis.value(pile[0]) <= at;
            for (j, m) in pile.iter().take(PILE).enumerate() {
                let Kind::Stat(s, from, to, greater) = m.kind else { continue };
                let ir = Rect::from_center_size(pos2(*x, bar_y - 22.0 - j as f32 * (ICON - 4.0)), vec2(ICON, ICON));
                if let Some(t) =
                    lg_app::levelling::pot_item(data, s, greater > 0).and_then(|id| icons.object(ui.ctx(), data, id, ICON as u32))
                {
                    let tint = if past { Color32::WHITE } else { Color32::from_white_alpha(90) };
                    painter.image(t.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
                }
                let plain = ((to - from - greater * 2 * per_pot(s)).max(0) + per_pot(s) - 1) / per_pot(s);
                let what = match (plain, greater) {
                    (0, 1) => format!("Greater Potion of {}", STATS[s]),
                    (1, 0) => format!("Potion of {}", STATS[s]),
                    (n, 0) => format!("{n} pots of {}", STATS[s]),
                    (0, g) => format!("{g} greater pots of {}", STATS[s]),
                    (n, g) => format!("{} pots of {} ({g} greater)", n + g, STATS[s]),
                };
                let tip = format!("{what}: {from} to {to}\nat {} fame, {}", thousands(m.fame), app.zone.local_date_time(m.at));
                widgets::quick_tip(ui, ir, ("levelling-pot", k, j), &tip);
            }
            if pile.len() > PILE {
                let y = bar_y - 22.0 - PILE as f32 * (ICON - 4.0);
                crate::jtext::draw(&painter, pos2(*x, y + 4.0), Align2::CENTER_CENTER, &format!("+{}", pile.len() - PILE), &small, p.gold);
            }
        }
        // the pots got in trades, small below the bar: each in the first of two rows with room for it and its count
        let mut ends = [f32::NEG_INFINITY; 2];
        for (k, m) in marks.iter().enumerate() {
            let Kind::Traded(s, n, greater) = m.kind else { continue };
            let x = x_of(axis.share(axis.value(m)));
            let lw = painter.layout_no_wrap(format!("×{n}"), small.clone(), p.ink_soft).size().x;
            let row = ends.iter().position(|e| x - 9.0 > *e + 3.0).unwrap_or_else(|| if ends[0] <= ends[1] { 0 } else { 1 });
            ends[row] = x + 10.0 + lw;
            let ir = Rect::from_center_size(pos2(x, bar_y + 22.0 + row as f32 * 20.0), vec2(18.0, 18.0));
            if let Some(t) = lg_app::levelling::pot_item(data, s, greater == n).and_then(|id| icons.object(ui.ctx(), data, id, 18)) {
                painter.image(t.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            crate::jtext::draw(&painter, pos2(ir.right() + 1.0, ir.center().y), Align2::LEFT_CENTER, &format!("×{n}"), &small, p.ink_soft);
            let tip = format!(
                "Got {n} {}{} of {} in a trade\nat {} fame, {}",
                if greater == n { "greater " } else { "" },
                if n == 1 { "pot" } else { "pots" },
                STATS[s],
                thousands(m.fame),
                app.zone.local_date_time(m.at)
            );
            widgets::quick_tip(ui, ir, ("levelling-trade", k), &tip);
        }
    } else {
        // the level-ups on the bar, each given room for its number
        for (k, m) in marks.iter().enumerate() {
            let Kind::Level(l) = m.kind else { continue };
            let v = axis.value(m);
            let x = x_of(axis.share(v));
            let past = v <= at;
            painter.circle(pos2(x, bar_y), 11.0, if past { p.gold } else { p.header }, Stroke::new(1.5, p.gold));
            crate::jtext::draw(
                &painter,
                pos2(x, bar_y),
                Align2::CENTER_CENTER,
                &l.to_string(),
                &small,
                if past { p.on_accent } else { p.gold },
            );
            let tip = format!("Level {l} after {} played", duration(v));
            widgets::quick_tip(ui, Rect::from_center_size(pos2(x, bar_y), vec2(22.0, 22.0)), ("levelling-level", k), &tip);
        }
    }
    // the slider's knob, with where it stands
    let kx = x_of(share);
    painter.circle(pos2(kx, bar_y), 9.0, p.gold_hover, Stroke::new(2.0, p.header));
    if share < 1.0 {
        crate::jtext::draw(&painter, pos2(kx, r.top() + 8.0), Align2::CENTER_CENTER, &axis.say(at), &small, p.gold);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if marks.is_empty() {
        let note = "Nothing recorded yet: the Gobbler writes down levels and pots from now on, while you play this character.";
        crate::jtext::draw(&painter, pos2(left, bar_y + 40.0), Align2::LEFT_CENTER, note, &f, p.ink_muted);
    }
    at
}

/// The 8 stats as cards in two columns (attack and defense, speed and dexterity, vitality and wisdom, life and mana
/// at the bottom): each its name on top and its pot with how many of how many below, filling up as its pots are
/// drunk (up to the slider).
fn stat_bars(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, c: &lg_app::characters::Char, at: i64) {
    let data = app.world.data();
    let Some(max) = data.class(c.class_type).map(|k| k.max_stats) else { return };
    let marks: Vec<&lg_app::levelling::Mark> = app.levelling.of(c.char_id).collect();
    let axis = Axis::of(c, &marks);
    let base = c.base_stats.clone().unwrap_or_default();
    let f = text(20.0);
    let small = text(17.0);
    const CARD_H: f32 = 62.0;
    const GAP: f32 = 10.0;
    /// The stats, in the order the cards go: left to right, top to bottom.
    const ORDER: [usize; 8] = [2, 3, 4, 5, 6, 7, 0, 1];
    let w = ui.available_width().min(760.0);
    let card_w = ((w - GAP) / 2.0).floor();
    let (r, _) = ui.allocate_exact_size(vec2(w, CARD_H * 4.0 + GAP * 3.0), Sense::hover());
    let painter = ui.painter();
    for (k, &s) in ORDER.iter().enumerate() {
        let (col, row) = ((k % 2) as f32, (k / 2) as f32);
        let cr = Rect::from_min_size(pos2(r.left() + col * (card_w + GAP), r.top() + row * (CARD_H + GAP)), vec2(card_w, CARD_H));
        // where it started (before the first pot recorded, else as it is now) and where it stood at the slider
        let ups: Vec<(i64, i32, i32)> = marks
            .iter()
            .filter_map(|m| match m.kind {
                Kind::Stat(st, from, to, _) if st == s => Some((axis.value(m), from, to)),
                _ => None,
            })
            .collect();
        let start = ups.first().map(|u| u.1).or(base.get(s).copied()).unwrap_or(0);
        let then = ups.iter().filter(|u| u.0 <= at).map(|u| u.2).next_back().unwrap_or(start);
        let per = per_pot(s);
        let need = ((max[s] - start).max(0) + per - 1) / per;
        let drunk = (((then - start).max(0) + per - 1) / per).min(need);
        let fill = if need == 0 { 1.0 } else { drunk as f32 / need as f32 };
        let maxed = fill >= 1.0;
        // the card itself is the bar: filled from the left as far as its pots go
        painter.rect_filled(cr, 10.0, p.header);
        if fill > 0.0 {
            let part = Rect::from_min_max(cr.min, pos2(cr.left() + cr.width() * fill, cr.bottom()));
            painter.rect_filled(part, 10.0, p.gold.gamma_multiply(if maxed { 0.22 } else { 0.16 }));
        }
        painter.rect_stroke(cr, 10.0, Stroke::new(1.0, if maxed { p.gold } else { p.line }), egui::StrokeKind::Inside);
        crate::jtext::draw(
            painter,
            pos2(cr.center().x, cr.top() + 15.0),
            Align2::CENTER_CENTER,
            STATS[s],
            &small,
            if maxed { p.gold } else { p.ink_muted },
        );
        // the stat then, and the pots it still needed to the most (as the game shows it: "55 | 2"); maxed: the stat alone
        let to_go = ((max[s] - then).max(0) + per - 1) / per;
        let maxed = maxed || to_go == 0;
        let under = if to_go == 0 { then.to_string() } else { format!("{then} | {to_go}") };
        // the pot and the count, together in the middle below the name
        let tw = painter.layout_no_wrap(under.clone(), f.clone(), p.ink).size().x;
        let left = cr.center().x - (ICON + 8.0 + tw) / 2.0;
        let y = cr.top() + 41.0;
        let ir = Rect::from_center_size(pos2(left + ICON / 2.0, y), vec2(ICON, ICON));
        if let Some(t) = lg_app::levelling::pot_item(data, s, false).and_then(|id| icons.object(ui.ctx(), data, id, ICON as u32)) {
            painter.image(t.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        }
        crate::jtext::draw(painter, pos2(ir.right() + 8.0, y), Align2::LEFT_CENTER, &under, &f, if maxed { p.gold } else { p.ink });
        let tip = if to_go == 0 {
            format!("{}: {then}, maxed", STATS[s])
        } else {
            format!("{}: {then} of {}, {to_go} {} to go", STATS[s], max[s], if to_go == 1 { "pot" } else { "pots" })
        };
        widgets::quick_tip(ui, cr, ("levelling-stat", s), &tip);
    }
}
