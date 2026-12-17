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

use lg_app::levelling::per_pot;

/// How long a dead character stays among the chips after its death.
const DEAD_DAYS: i64 = 5;
const DAY_MS: i64 = 86_400_000;

pub fn section(ui: &mut Ui, p: &Palette, app: &App, props: &lg_app::properties::Properties, icons: &mut crate::icons::Icons) {
    let data = app.world.data();
    // only the characters the Gobbler tracked here; a dead one for 5 days after its death, or while it is focused
    let now = crate::window::now_ms();
    // the character in focus as saved, a dead one too (the focus itself only takes living ones)
    let focused = props
        .get(crate::focus::KEY)
        .and_then(|v| v.strip_prefix("char:").or_else(|| v.strip_prefix("run:")))
        .and_then(|i| i.parse::<i32>().ok());
    let mut chars: Vec<&lg_app::characters::Char> = app
        .characters
        .all()
        .filter(|c| c.level > 0)
        .filter(|c| {
            let marks = app.levelling.of(c.char_id).next().is_some();
            let tracked = marks || app.levelling.played_of(c.char_id) > 0;
            let died = c.alive_at.max(c.last_played);
            tracked && (c.alive || now - died <= DEAD_DAYS * DAY_MS || (marks && focused == Some(c.char_id)))
        })
        .collect();
    // the living ones by when last played (the latest first), the dead ones by fame
    chars.sort_by_key(|c| std::cmp::Reverse(if c.alive { (1, c.last_played) } else { (0, c.fame) }));
    if chars.is_empty() {
        widgets::muted(ui, "Play a character to see it here.");
        return;
    }
    // a new character in focus is picked, until another chip is clicked (then that one stays until the focus changes)
    let focus = crate::focus::focused_char_any(app, props).map(|c| c.char_id);
    let seen_id = egui::Id::unique("levelling-focus-seen");
    let saved = props.get(CHAR_KEY).and_then(|v| v.parse::<i32>().ok());
    let (seen, clicked): (Option<Option<i32>>, bool) = ui.data(|d| d.get_temp(seen_id)).unwrap_or((None, false));
    let clicked = if seen != Some(focus) {
        ui.data_mut(|d| d.insert_temp(seen_id, (Some(focus), false)));
        if let Some(id) = focus {
            crate::window::ask_later(ui.ctx(), crate::window::Ask::Set(CHAR_KEY.into(), id.to_string()));
        }
        false
    } else {
        clicked
    };
    let picked = if focus.is_some() && !clicked { focus } else { saved };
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
                ui.data_mut(|d| d.insert_temp(seen_id, (Some(focus), true)));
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

/// Positions along the bar, 0 to this.
const SCALE: i64 = 1_000_000;
/// The share of the bar the way to 20 takes when the fame comes after it.
const LEVELS_SHARE: f32 = 0.4;

/// The way the bar goes along: up to level 20 the time played (as the Gobbler watched it, so only while played),
/// from 20 on the fame, up to 8/8. A position along it is 0 to [`SCALE`].
struct Axis {
    /// Where the way to 20 ends and the fame begins (0: no way to 20 recorded, 1: not 20 yet).
    split: f32,
    /// The time played at 20 (or now, below it), and when 20 was reached.
    played_to: i64,
    until: i64,
    fame_from: i64,
    fame_to: i64,
    /// The levels reached, where along it: to tell the level at a point.
    levels: Vec<(i64, i32)>,
}

impl Axis {
    fn of(app: &App, c: &lg_app::characters::Char, marks: &[&lg_app::levelling::Mark]) -> Axis {
        let twenty = marks.iter().find(|m| matches!(m.kind, Kind::Level(l) if l >= 20));
        let early = marks.iter().any(|m| matches!(m.kind, Kind::Level(l) if l < 20));
        let (split, played_to, until) = match (c.level >= 20, twenty) {
            (false, _) => (1.0, app.levelling.played_of(c.char_id), i64::MAX),
            (true, Some(m)) if early => (LEVELS_SHARE, m.played, m.at),
            _ => (0.0, 0, i64::MIN),
        };
        let max = app.world.data().class(c.class_type).map(|k| k.max_stats);
        let base = c.base_stats.clone().unwrap_or_default();
        let eight = max.is_some_and(|mx| base.len() >= 8 && (0..8).all(|s| base[s] >= mx[s]));
        let last_pot = marks.iter().filter(|m| matches!(m.kind, Kind::Stat(..))).map(|m| m.fame).max();
        let fame_to = match (eight, last_pot) {
            // 8/8: the bar ends at the pot that made it
            (true, Some(f)) => f,
            _ => marks.iter().map(|m| m.fame).chain([c.fame]).max().unwrap_or(0),
        };
        // from level 20; reached before the Gobbler watched: a little before the first mark
        let fame_from = match twenty {
            Some(m) => m.fame,
            None => marks.iter().map(|m| m.fame).min().map_or(0, |first| (first - (fame_to - first) / 10 - 1).max(0)),
        };
        let mut a = Axis { split, played_to, until, fame_from, fame_to, levels: Vec::new() };
        a.levels = marks.iter().filter_map(|m| if let Kind::Level(l) = m.kind { Some((a.value(m), l)) } else { None }).collect();
        a
    }

    fn on_levels(&self, m: &lg_app::levelling::Mark) -> bool {
        self.split > 0.0 && m.at <= self.until
    }

    /// Whether a mark belongs on it: on the way to 20 what came before 20, on the fame what came from 20 to 8/8.
    fn holds(&self, m: &lg_app::levelling::Mark) -> bool {
        self.on_levels(m) || (self.split < 1.0 && m.fame >= self.fame_from && m.fame <= self.fame_to && !matches!(m.kind, Kind::Level(_)))
    }

    /// Where a mark is along it.
    fn value(&self, m: &lg_app::levelling::Mark) -> i64 {
        let share = if self.on_levels(m) {
            self.split * (m.played as f32 / self.played_to.max(1) as f32).clamp(0.0, 1.0)
        } else {
            let f = (m.fame - self.fame_from) as f32 / (self.fame_to - self.fame_from).max(1) as f32;
            self.split + (1.0 - self.split) * f.clamp(0.0, 1.0)
        };
        (share * SCALE as f32).round() as i64
    }

    /// 0 at the start, 1 at the end.
    fn share(&self, v: i64) -> f32 {
        (v as f32 / SCALE as f32).clamp(0.0, 1.0)
    }

    fn say(&self, v: i64) -> String {
        let share = self.share(v);
        if share <= self.split {
            let l = self.levels.iter().filter(|(at, _)| *at <= v).map(|(_, l)| *l).max().unwrap_or(1);
            format!("level {l}")
        } else {
            let f = (share - self.split) / (1.0 - self.split);
            format!("{} fame", thousands(self.fame_from + ((self.fame_to - self.fame_from) as f32 * f).round() as i64))
        }
    }
}

/// A sign above the bar: a dungeon (its name) or a player traded with (their look when seen).
struct Sign {
    x: f32,
    past: bool,
    place: Option<String>,
    look: Option<[i32; 4]>,
    name: String,
    tip: String,
}

/// A sign drawn: the dungeon's portal, the player's character, else a ring with the first letter.
#[allow(clippy::too_many_arguments)]
fn draw_sign(
    painter: &egui::Painter,
    ctx: &egui::Context,
    p: &Palette,
    icons: &mut crate::icons::Icons,
    data: &lg_gamedata::GameData,
    g: &Sign,
    c: egui::Pos2,
    tint: Color32,
    small: &egui::FontId,
) {
    let full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let pid = g.place.as_deref().and_then(|pl| crate::fame_bonuses::portal_id(data, pl));
    if let Some((t, kk)) = pid.and_then(|id| icons.portal(ctx, data, id, 20.0)) {
        painter.image(t.id(), Rect::from_center_size(c, vec2(20.0 * kk, 20.0 * kk)), full, tint);
    } else if let Some(t) = g.look.and_then(|[class, skin, t1, t2]| icons.skin(ctx, data, if skin > 0 { skin } else { class }, t1, t2, 22))
    {
        painter.image(t.id(), Rect::from_center_size(c, vec2(22.0, 22.0)), full, tint);
    } else {
        let ring = if g.place.is_none() { p.ink_soft } else { p.gold };
        painter.circle(c, 8.0, p.header, Stroke::new(1.5, ring.gamma_multiply(tint.a() as f32 / 255.0)));
        let initial: String = g.name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
        crate::jtext::draw(painter, c, Align2::CENTER_CENTER, &initial, small, ring);
    }
}

/// The character's bar: its level-ups (below 20) on it, the pots drunk below it and where pots were got (a dungeon, a
/// player traded with) above it; a slider along it (at now unless moved). The point it stands at along the bar, for the stats below.
fn progress(ui: &mut Ui, p: &Palette, app: &App, icons: &mut crate::icons::Icons, c: &lg_app::characters::Char) -> i64 {
    let data = app.world.data();
    let all: Vec<&lg_app::levelling::Mark> = app.levelling.of(c.char_id).collect();
    let axis = Axis::of(app, c, &all);
    let marks: Vec<&lg_app::levelling::Mark> = all.iter().copied().filter(|m| axis.holds(m)).collect();
    let small = text(14.0);
    let f = text(16.0);
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(w, 170.0), Sense::click_and_drag());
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
    let at = (share * SCALE as f32).round() as i64;
    // the bar: its start (level 20 held there, or level 1), the part up to the slider gold
    let start = pos2(left - 30.0, bar_y);
    if axis.split == 0.0 {
        painter.circle(start, 16.0, p.gold, Stroke::NONE);
        crate::jtext::draw(&painter, start, Align2::CENTER_CENTER, "20", &f, p.on_accent);
        widgets::quick_tip(
            ui,
            Rect::from_center_size(start, vec2(32.0, 32.0)),
            ("levelling-20", c.char_id),
            "Level 20: the road along the fame starts here",
        );
    } else {
        painter.circle(start, 12.0, p.header, Stroke::new(1.5, p.gold));
        crate::jtext::draw(&painter, start, Align2::CENTER_CENTER, "1", &small, p.gold);
    }
    let track = Rect::from_min_max(pos2(left, bar_y - 6.0), pos2(right, bar_y + 6.0));
    painter.rect_filled(track, 6.0, p.header);
    painter.rect_filled(Rect::from_min_max(track.min, pos2(x_of(share), track.max.y)), 6.0, p.gold.gamma_multiply(0.85));
    painter.rect_stroke(track, 6.0, Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
    let now = if c.level < 20 {
        format!("level {}", c.level)
    } else if axis.fame_to < c.fame {
        format!("8/8 at {} fame", thousands(axis.fame_to))
    } else {
        format!("{} fame", thousands(c.fame))
    };
    crate::jtext::draw(&painter, pos2(right + 16.0, bar_y), Align2::LEFT_CENTER, &now, &f, p.gold);
    // the pots drunk, small below the bar in one row: those drunk close together as one group, a stat's (plain or
    // greater) once with how many; a group with no room where it was drunk moved right
    struct Drunk {
        stat: usize,
        greater: bool,
        n: i32,
        past: bool,
        tips: Vec<String>,
    }
    let mut pots: Vec<(f32, &lg_app::levelling::Mark)> =
        marks.iter().filter(|m| matches!(m.kind, Kind::Stat(..))).map(|m| (x_of(axis.share(axis.value(m))), *m)).collect();
    pots.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut groups: Vec<(f32, Vec<Drunk>)> = Vec::new();
    for (x, m) in pots {
        let Kind::Stat(s, from, to, greater) = m.kind else { continue };
        let v = axis.value(m);
        let plain = ((to - from - greater * 2 * per_pot(s)).max(0) + per_pot(s) - 1) / per_pot(s);
        let what = match (plain, greater) {
            (0, 1) => format!("Greater Potion of {}", STATS[s]),
            (1, 0) => format!("Potion of {}", STATS[s]),
            (n, 0) => format!("{n} pots of {}", STATS[s]),
            (0, g) => format!("{g} greater pots of {}", STATS[s]),
            (n, g) => format!("{} pots of {} ({g} greater)", n + g, STATS[s]),
        };
        let tip = format!("Drank {what}: {from} to {to}\n{}, {}", axis.say(v), app.zone.local_date_time(m.at));
        if !groups.last().is_some_and(|g| x - g.0 < 20.0) {
            groups.push((x, Vec::new()));
        }
        let g = &mut groups.last_mut().expect("just pushed").1;
        match g.iter_mut().find(|d| d.stat == s && d.greater == (greater > 0)) {
            Some(d) => {
                d.n += plain + greater;
                d.past &= v <= at;
                d.tips.push(tip);
            }
            None => g.push(Drunk { stat: s, greater: greater > 0, n: plain + greater, past: v <= at, tips: vec![tip] }),
        }
    }
    // groups that would run into the next merged into it (their counts added up), until all fit where they were drunk
    // a group as a grid: up to 3 pots one under the other, as many columns as it takes, each as wide as its widest
    const ROWS: usize = 3;
    let entry = |d: &Drunk| 18.0 + 1.0 + painter.layout_no_wrap(format!("×{}", d.n), small.clone(), p.ink_soft).size().x + 4.0;
    let columns = |g: &Vec<Drunk>| -> Vec<f32> { g.chunks(ROWS).map(|c| c.iter().map(entry).fold(0.0, f32::max)).collect() };
    let width = |g: &Vec<Drunk>| -> f32 { columns(g).iter().sum() };
    // laid out centred under where they were drunk, each moved right of the one before when they meet; one moved too
    // far from its place (or past the room right of the bar) merged into the one before (counts added up), its
    // place then the middle of both
    let mut span: Vec<(f32, f32)> = groups.iter().map(|g| (g.0, g.0)).collect();
    let limit = r.right() - 8.0;
    let starts = loop {
        let mut starts = Vec::new();
        let mut end = f32::NEG_INFINITY;
        let mut bad = None;
        for (i, (x, g)) in groups.iter().enumerate() {
            let total = width(g);
            let want = x - total / 2.0 + 2.0;
            let start = want.max(end + 8.0);
            if i > 0 && (start - want > 30.0 || start + total > limit) {
                bad = Some(i);
                break;
            }
            starts.push(start.min(limit - total));
            end = start + total - 4.0;
        }
        let Some(i) = bad else { break starts };
        let (_, next) = groups.remove(i);
        let (_, hi) = span.remove(i);
        span[i - 1].1 = hi;
        groups[i - 1].0 = (span[i - 1].0 + hi) / 2.0;
        for d in next {
            match groups[i - 1].1.iter_mut().find(|e| e.stat == d.stat && e.greater == d.greater) {
                Some(e) => {
                    e.n += d.n;
                    e.past &= d.past;
                    e.tips.extend(d.tips);
                }
                None => groups[i - 1].1.push(d),
            }
        }
    };
    for (k, (_, group)) in groups.iter().enumerate() {
        let cols = columns(group);
        let start = starts[k];
        let mut cx = start;
        for (j, d) in group.iter().enumerate() {
            let (col, row) = (j / ROWS, j % ROWS);
            if row == 0 && col > 0 {
                cx += cols[col - 1];
            }
            let label = format!("×{}", d.n);
            let lw = painter.layout_no_wrap(label.clone(), small.clone(), p.ink_soft).size().x;
            let ir = Rect::from_min_size(pos2(cx, bar_y + 13.0 + row as f32 * 20.0), vec2(18.0, 18.0));
            let tint = if d.past { Color32::WHITE } else { Color32::from_white_alpha(90) };
            if let Some(t) = lg_app::levelling::pot_item(data, d.stat, d.greater).and_then(|id| icons.object(ui.ctx(), data, id, 18)) {
                painter.image(t.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
            }
            crate::jtext::draw(&painter, pos2(ir.right() + 1.0, ir.center().y), Align2::LEFT_CENTER, &label, &small, p.ink_soft);
            let hit = Rect::from_min_max(ir.min, pos2(ir.right() + 1.0 + lw, ir.max.y));
            widgets::quick_tip(ui, hit, ("levelling-pot", k, j), &d.tips.join("\n\n"));
        }
    }
    // where pots were got, above the bar: the dungeon (its portal) or the player traded with, then the pots got there
    let mut got: Vec<(i64, i64, bool, &str, Vec<(usize, i32, i32)>)> = Vec::new();
    for m in &marks {
        let (traded, (s, n, g)) = match m.kind {
            Kind::Traded(s, n, g) => (true, (s, n, g)),
            Kind::Got(s, n, g) => (false, (s, n, g)),
            _ => continue,
        };
        match got.last_mut() {
            Some(e) if e.0 == m.at && e.2 == traded && e.3 == m.from => e.4.push((s, n, g)),
            _ => got.push((m.at, axis.value(m), traded, m.from.as_str(), vec![(s, n, g)])),
        }
    }
    // the signs above the bar: where pots were got (the dungeon's portal, the character of the player traded with)
    // and where level-ups were reached; the hard dungeons (rated above 6) in the upper row, the rest in the lower
    let mut signs: Vec<Sign> = Vec::new();
    for (when, v, traded, from, pots) in &got {
        let (who, look) = if *traded { lg_app::levelling::partner(from) } else { (*from, None) };
        let name = if who.trim().is_empty() { (if *traded { "another player" } else { "a dungeon" }).to_string() } else { who.to_string() };
        let list: Vec<String> = pots
            .iter()
            .map(|&(s, n, g)| {
                let kind = if g == n {
                    "greater "
                } else if g > 0 {
                    "(some greater) "
                } else {
                    ""
                };
                format!("{n} {kind}{} of {}", if n == 1 { "pot" } else { "pots" }, STATS[s])
            })
            .collect();
        let how = if *traded { format!("Traded from {name}") } else { format!("Got in {name}") };
        let tip = format!("{how}: {}\n{}, {}", list.join(", "), axis.say(*v), app.zone.local_date_time(*when));
        let place = if *traded { None } else { Some(from.to_string()) };
        signs.push(Sign { x: x_of(axis.share(*v)), past: *v <= at, place, look, name, tip });
    }
    let mut stages: Vec<(&str, i32, i32, i64)> = Vec::new();
    for m in &marks {
        let Kind::Level(l) = m.kind else { continue };
        if !axis.on_levels(m) {
            continue;
        }
        match stages.last_mut() {
            Some(st) if st.0 == m.from => st.2 = l,
            _ => stages.push((m.from.as_str(), l, l, axis.value(m))),
        }
    }
    for &(place, first, last, v) in stages.iter().filter(|st| !st.0.trim().is_empty()) {
        let tip = if first == last {
            format!("Level {first} reached in {place}")
        } else {
            format!("Levels {first} to {last} reached in {place}")
        };
        signs.push(Sign {
            x: x_of(axis.share(v)),
            past: v <= at,
            place: Some(place.to_string()),
            look: None,
            name: place.to_string(),
            tip,
        });
    }
    signs.sort_by(|a, b| a.x.total_cmp(&b.x));
    for upper in [false, true] {
        let row: Vec<&Sign> =
            signs.iter().filter(|g| g.place.as_deref().and_then(|pl| data.difficulty.get(pl)).is_some_and(|d| *d > 6.0) == upper).collect();
        // signs too close together piled up: the first drawn, how many on it, all in its tooltip
        let mut piles: Vec<Vec<&Sign>> = Vec::new();
        for g in row {
            match piles.last_mut() {
                Some(pile) if g.x - pile[0].x < 22.0 => pile.push(g),
                _ => piles.push(vec![g]),
            }
        }
        let y = bar_y - 26.0 - if upper { 26.0 } else { 0.0 };
        for (k, pile) in piles.iter().enumerate() {
            let g = pile[0];
            let fade = if g.past { Color32::WHITE } else { Color32::from_white_alpha(90) };
            let c = pos2(g.x, y);
            // more than one: copies peeking out behind
            for back in (1..pile.len().min(3)).rev() {
                draw_sign(
                    &painter,
                    ui.ctx(),
                    p,
                    icons,
                    data,
                    pile[back],
                    c + vec2(3.0 * back as f32, -3.0 * back as f32),
                    Color32::from_white_alpha(140),
                    &small,
                );
            }
            draw_sign(&painter, ui.ctx(), p, icons, data, g, c, fade, &small);
            if pile.len() > 1 {
                let bc = c + vec2(11.0, 8.0);
                painter.circle(bc, 7.0, p.gold, Stroke::new(1.0, p.header));
                crate::jtext::draw(&painter, bc, Align2::CENTER_CENTER, &pile.len().to_string(), &text(11.0), p.on_accent);
            }
            let tip: Vec<&str> = pile.iter().map(|g| g.tip.as_str()).collect();
            widgets::quick_tip(ui, Rect::from_center_size(c, vec2(24.0, 24.0)), ("levelling-sign", upper, k), &tip.join("\n\n"));
        }
    }
    {
        // the level-ups on the bar, each given room for its number
        let mut last_x = f32::NEG_INFINITY;
        for (k, m) in marks.iter().enumerate() {
            let Kind::Level(l) = m.kind else { continue };
            if !axis.on_levels(m) {
                continue;
            }
            let v = axis.value(m);
            let x = x_of(axis.share(v));
            let past = v <= at;
            // too close to the one before (or to 20): a dot, its number in the tooltip
            let next_20 = marks.iter().filter(|n| matches!(n.kind, Kind::Level(20))).map(|n| x_of(axis.share(axis.value(n)))).next();
            let crowded = l != 20 && (x - last_x < 23.0 || next_20.is_some_and(|x20| x20 - x < 23.0));
            if crowded {
                painter.circle(pos2(x, bar_y), 3.5, if past { p.on_accent } else { p.gold }, Stroke::NONE);
            } else {
                last_x = x;
                painter.circle(pos2(x, bar_y), 11.0, if past { p.gold } else { p.header }, Stroke::new(1.5, p.gold));
                crate::jtext::draw(
                    &painter,
                    pos2(x, bar_y),
                    Align2::CENTER_CENTER,
                    &l.to_string(),
                    &small,
                    if past { p.on_accent } else { p.gold },
                );
            }
            let tip = if m.from.trim().is_empty() { format!("Level {l}") } else { format!("Level {l}, in {}", m.from) };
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
    let axis = Axis::of(app, c, &marks);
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
        // the stat against its most (pots drunk before the Gobbler watched count too)
        let fill = if max[s] <= 0 { 1.0 } else { (then as f32 / max[s] as f32).clamp(0.0, 1.0) };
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
        // the stat then, and the pots it still needed to the most (as the game shows it: "55 | 2"), or "maxed"
        let to_go = ((max[s] - then).max(0) + per - 1) / per;
        let maxed = maxed || to_go == 0;
        let under = if to_go == 0 { format!("{then} | maxed") } else { format!("{then} | {to_go}") };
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
