//! Guild > Loot Caravan (Java `CaravanView`): a night road where every guild member drives a wagon piled with the
//! items they found, sitting up front as their most played character. The highest score leads, right behind the
//! pack ox; members with fewer than five items walk behind with a backpack. Clicking a member shows their items per
//! bag colour and their best finds below the picture. Ctrl + mouse wheel zooms (kept in `caravanZoom`).

use crate::jtext;
use crate::profile::Ctx;
use crate::theme::fixed;
use crate::widgets::{self, text};
use crate::window::{Ask, ServerAsk};
use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use lg_app::guild::{CaravanItem, CaravanMember};
use lg_gamedata::GameData;
use std::collections::HashMap;

pub const HEIGHT: f32 = 440.0;
const PAD: f32 = 28.0;
const OX_W: f32 = 120.0;
const BAR: f32 = 28.0;
const STEP_W: f32 = 46.0;
const WAGON_W: f32 = 186.0;
const BED_H: f32 = 34.0;
const WALKER_W: f32 = 80.0;
const DRIVER: f32 = 64.0;
const ITEM: f32 = 24.0;
const ITEM_GAP: f32 = 2.0;
const PILE_COLS: usize = 5;
const WALK_BELOW: i64 = 5;
const MIN_ZOOM: f64 = 0.4;
const MAX_ZOOM: f64 = 3.0;
const MAX_FIT: f32 = 1.7;
const FIT_MARGIN: f32 = 120.0;
const POLL_MS: i64 = 60_000;
/// Room around the caravan on the page: street before and after it, sky above the tallest load, ground under the
/// road.
const STREET: f32 = 140.0;
const SKY_ROOM: f32 = 180.0;
const GROUND_ROOM: f32 = 110.0;
const GROUND: Color32 = rgb(0x4A3522);
/// How many rows of items a wagon is piled up to: then they go up onto a hot air balloon tied to it (its driver
/// riding up there with them), and the wagon fills up again below, wider now that its seat is free; and so on.
pub static PILE_ROWS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(15);
/// A satellite high in the sky (where a season's loot will go one day).
pub static SHOW_SATELLITE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// How high above the road the satellite is (in the scene's units, zoomed with it).
const SATELLITE_HEIGHT: f32 = 1500.0;

/// Where the satellite is (across the scene, height above the road), `g` of the way down from the sky to its spot
/// over the caravan's middle (above its tallest load) for the past seasons' hologram.
fn satellite_spot(g: f32, caravan_w: f32, caravan_h: f32) -> (f32, f32) {
    let low = (caravan_h + 240.0).clamp(500.0, SATELLITE_HEIGHT);
    (PAD + caravan_w * (0.75 - 0.2 * g), SATELLITE_HEIGHT + (low - SATELLITE_HEIGHT) * g)
}
/// Mockup: a click on the satellite brings it down and opens the past seasons' hologram (see `caravan_holo.rs`).
pub static HOLO_MOCKUP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// Pictures: the hologram open, held this far along its opening (ms; none: `u32::MAX`), on this past season.
pub static HOLO_PREVIEW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);
pub static HOLO_SEASON: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Pictures: a change to this season's caravan held this far into its lightning (ms after the hologram folded;
/// none: `u32::MAX`), as `season * 100_000 + ms`.
pub static SWAP_PREVIEW: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);
/// The season on the road (0 this one, 1 the one before, ...), once a change of season is over (for the tour).
pub static ERA_ON_ROAD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// The hologram open with the seasons in it (for the tour).
pub static HOLO_READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[path = "caravan_holo.rs"]
mod holo;
/// How a balloon is tied to its wagon (each player picks: 0 two ropes, 1 one thick rope to a ring, 2 two chains,
/// 3 two slack ropes, 4 a rope ladder). Pictures: every balloon in this style (none: as picked).
pub static TETHER_STYLE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);
pub const TETHER_STYLES: usize = 5;
/// Pictures: every balloon's burner burning.
pub static ALWAYS_BURN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The night sky's stars and the moon at places of their own in the scene (as the caravan is laid out from `t`), so
/// zooming and dragging move them with it: a few stars in each square of the sky, twinkling now and then; the moon
/// above the caravan's far end.
fn sky(p: &egui::Painter, t: &T, ground: f32, caravan_w: f32, phase: f64, night: f32) {
    // by day none (they fade in with the night)
    if night <= 0.02 {
        return;
    }
    const TILE: f32 = 160.0;
    let clip = p.clip_rect();
    // the part of the sky in view, in the scene's units
    let world = |q: Pos2| (PAD + (q.x - t.o.x - t.start) / t.f, ground + (q.y - t.gy) / t.f);
    let (x0, y0) = world(clip.min);
    let (x1, y1) = world(clip.max);
    // not over the hills (zoomed with the scene)
    let horizon = t.gy - 120.0 * t.f;
    // zoomed out: smaller, and fewer (each its own chance of staying) so they are no denser than at scale 1
    let size = (4.0 * t.f.min(1.0)).max(1.5);
    let keep = (t.f * t.f).min(1.0);
    let star = rgb(0xF4E6C6);
    for ty in ((y0 / TILE).floor() as i64)..=((y1 / TILE).ceil() as i64) {
        for tx in ((x0 / TILE).floor() as i64)..=((x1 / TILE).ceil() as i64) {
            let mut rnd = lg_app::java::JavaRandom::new(tx.wrapping_mul(73_856_093) ^ ty.wrapping_mul(19_349_663));
            for k in 0..4 {
                let wx = tx as f32 * TILE + rnd.next_int(TILE as i32) as f32;
                let wy = ty as f32 * TILE + rnd.next_int(TILE as i32) as f32;
                let chance = rnd.next_int(1000) as f32 / 1000.0;
                let at = t.p(wx, wy);
                if at.y > horizon || chance >= keep {
                    continue;
                }
                let dim = (phase as i64 / 12 + tx + ty * 3 + k) % 7 == 0;
                let c = if dim { darker(darker(star)) } else { star };
                p.rect_filled(Rect::from_min_size(pos2(at.x.floor(), at.y.floor()), vec2(size, size)), 0.0, c.gamma_multiply(night));
            }
        }
    }
    if night > 0.6 {
        crate::guild::moon(p, t.p(PAD + caravan_w * 0.92, ground - 380.0), t.f);
    }
}

/// A change of the season on the road: from, to, when it was told (the frame clock, s); the zoom wanted and the
/// scene's point in the middle of the view from before the hologram (back to them after), the scale and scroll
/// offset shown when it was told.
#[derive(Clone, Copy)]
struct Swap {
    from: usize,
    to: usize,
    at: f64,
    zoom_before: f64,
    f_start: f32,
    off_start: egui::Vec2,
}

/// While the season changes: the hologram folds away (the view zooming out to show both caravans whole), then the
/// lightning, then the view back. Each member's strike (the wagons from the front, then the walkers): a little after
/// the one before, at random, so they overlap.
const SWAP_LEAD: f64 = 1.1;
const SWAP_BACK: f64 = 0.9;
/// The view settled (zoomed out to both caravans whole) for this long before the first strike.
const SWAP_SETTLE: f64 = 0.4;
fn strike_at(at: f64, k: usize) -> f64 {
    let mut rnd = lg_app::java::JavaRandom::new((at * 1000.0) as i64 ^ (k as i64).wrapping_mul(7919));
    SWAP_SETTLE + k as f64 * 0.38 + f64::from(rnd.next_int(300)) / 1000.0
}

/// A date as "Dec 1, 2026" (UTC).
fn day(ms: i64) -> String {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let iso = lg_app::localtime::instant(ms);
    let (y, m, d) = (&iso[0..4], iso[5..7].parse::<usize>().unwrap_or(1), iso[8..10].parse::<u32>().unwrap_or(1));
    format!("{} {d}, {y}", MONTHS[(m - 1).min(11)])
}

/// The seasons for the hologram: the one running now (the caravan as the server sent it), then each past one (the
/// game's two battle passes ending together are one season) with the guild's members and what the drop log has of
/// theirs from it, the latest first.
fn eras(
    guild: &lg_app::guild::GuildState,
    missions: Option<&[lg_app::missions::Season]>,
    season: Option<&lg_app::guild::CaravanSeason>,
    members: &[&CaravanMember],
    data: &GameData,
    weights: &lg_app::server::ScoreWeights,
    now: i64,
) -> Vec<holo::Era> {
    use lg_app::guild::KnownSeason;
    let mut known: Vec<KnownSeason> = guild.seasons.clone();
    for s in missions.unwrap_or_default() {
        if s.end_date > 0 {
            known.push(KnownSeason { id: i64::from(s.id), name: s.name.clone().unwrap_or_default(), end: s.end_date * 1000 });
        }
    }
    if let Some(cs) = season
        && cs.end > 0
    {
        for (id, name) in cs.ids.iter().zip(&cs.names) {
            known.push(KnownSeason { id: *id, name: name.clone(), end: cs.end });
        }
    }
    // the season before the one running now, when nothing names it (the game no longer lists a season once over)
    if let Some(cs) = season
        && cs.start > 0
        && cs.start <= now
        && !known.iter().any(|k| k.end == cs.start)
    {
        known.push(KnownSeason { id: -1, name: "Last season".into(), end: cs.start });
    }
    let spans = lg_app::guild::season_spans(&known, now, false);
    let running = spans.iter().find(|s| s.end > now);
    let names = |s: &lg_app::guild::SeasonSpan| (s.names.first().cloned().unwrap_or_default(), s.names.get(1).cloned());
    let (title, second) = running.map(names).unwrap_or(("This season".into(), None));
    let start = season.map_or(0, |s| s.start).max(running.map_or(0, |s| s.start));
    let mut out = vec![holo::Era {
        title,
        second,
        dates: if start > 0 { format!("since {}", day(start)) } else { String::new() },
        members: members.iter().map(|m| (*m).clone()).collect(),
    }];
    for span in spans.iter().filter(|s| s.end <= now) {
        let mut ms: Vec<CaravanMember> = members
            .iter()
            .map(|m| {
                let mut c = (*m).clone();
                c.items = guild.log.items(m.id, span.start).into_iter().filter(|i| i.before(span.end)).collect();
                c.total = c.items.len() as i64;
                c.by_bag.clear();
                for i in &c.items {
                    match c.by_bag.iter_mut().find(|b| b.0 == i.bag) {
                        Some(b) => b.1 += 1,
                        None => c.by_bag.push((i.bag.clone(), 1)),
                    }
                }
                c.last_drop = c.items.first().map(|i| i.time.clone());
                c.tally.clear();
                c
            })
            .filter(|m| m.total > 0)
            .collect();
        ms.sort_by(|a, b| score(data, weights, b).total_cmp(&score(data, weights, a)).then(b.total.cmp(&a.total)));
        let (title, second) = names(span);
        let dates = if span.start > 0 { format!("{} - {}", day(span.start), day(span.end)) } else { format!("until {}", day(span.end)) };
        out.push(holo::Era { title, second, dates, members: ms });
    }
    out
}

/// A bolt of lightning from `from` down to `to`, `age` seconds into its 0.4 s (fading), zigzagging anew every few
/// frames (`seed`); `f` the scene's scale.
fn lightning(p: &egui::Painter, from: Pos2, to: Pos2, seed: i64, age: f32, f: f32) {
    let fade = (1.0 - age / 0.4).clamp(0.0, 1.0);
    if fade <= 0.0 {
        return;
    }
    let mut rnd = lg_app::java::JavaRandom::new(seed);
    // zigzags as wide as a fair share of its length
    let jag = ((to - from).length() / 16.0).clamp(10.0, 46.0);
    let n = 16;
    let pts: Vec<Pos2> = (0..=n)
        .map(|k| {
            let u = k as f32 / n as f32;
            let q = from + (to - from) * u;
            if k == 0 || k == n { q } else { q + vec2((rnd.next_int(1000) as f32 / 500.0 - 1.0) * jag, 0.0) }
        })
        .collect();
    // a branch off it, part way down
    let b0 = pts[n / 2];
    let side = if rnd.next_int(2) == 0 { -1.0 } else { 1.0 };
    let branch: Vec<Pos2> = (0..4)
        .map(|k| b0 + vec2(side * k as f32 * jag * 0.9, k as f32 * jag * 0.8 + (rnd.next_int(100) as f32 / 100.0) * jag * 0.4))
        .collect();
    let w = f.clamp(0.8, 1.6);
    for (width, col) in [
        (30.0 * w, Color32::from_rgba_unmultiplied(90, 190, 255, (45.0 * fade) as u8)),
        (14.0 * w, Color32::from_rgba_unmultiplied(130, 220, 255, (110.0 * fade) as u8)),
        (6.0 * w, Color32::from_rgba_unmultiplied(200, 245, 255, (220.0 * fade) as u8)),
        (2.5 * w, Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * fade) as u8)),
    ] {
        p.add(egui::Shape::line(pts.clone(), Stroke::new(width, col)));
        p.add(egui::Shape::line(branch.clone(), Stroke::new(width * 0.6, col)));
    }
    // where it strikes: a burst of light
    p.circle_filled(to, 46.0 * f.max(0.4) * (0.6 + fade * 0.4), Color32::from_rgba_unmultiplied(140, 225, 255, (90.0 * fade) as u8));
    p.circle_filled(to, 16.0 * f.max(0.4), Color32::from_rgba_unmultiplied(255, 255, 255, (200.0 * fade) as u8));
}

/// What `draw` paints at scale 1 scaled by `k` about `anchor` (the painter's clip kept): `draw` is given the clip
/// as it is at scale 1, so it can leave out what would not show.
fn scaled(p: &egui::Painter, k: f32, anchor: Pos2, draw: impl FnOnce(&egui::Painter)) {
    if (k - 1.0).abs() < 1e-4 {
        draw(p);
        return;
    }
    let t = egui::emath::TSTransform { scaling: k, translation: anchor.to_vec2() * (1.0 - k) };
    let clip = p.clip_rect();
    let back = |q: Pos2| pos2((q.x - t.translation.x) / k, (q.y - t.translation.y) / k);
    let layer = p.layer_id();
    let start = p.ctx().graphics_mut(|g| g.entry(layer).next_idx());
    // (not `with_clip_rect`: that keeps it within the clip as it is, too small zoomed out)
    let mut at_one = p.clone();
    at_one.set_clip_rect(Rect::from_min_max(back(clip.min), back(clip.max)));
    draw(&at_one);
    p.ctx().graphics_mut(|g| {
        let list = g.entry(layer);
        let end = list.next_idx();
        list.transform_range(start, end, t);
    });
}

/// A satellite in pixels of `u`, its body's centre at `c`: a box wrapped in gold foil, a solar panel on a strut to
/// each side, a dish with its antenna on top, a light blinking red.
fn satellite(p: &egui::Painter, c: Pos2, u: f32, phase: f64) {
    let r = |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(pos2(c.x + x * u, c.y + y * u), vec2(w * u, h * u));
    let framed = |rect: Rect, fill: Color32| {
        p.rect_filled(rect.expand(u), 0.0, INK);
        p.rect_filled(rect, 0.0, fill);
    };
    // the struts, then the panels: a dark blue grid of cells
    p.rect_filled(r(-12.0, -0.5, 24.0, 1.0), 0.0, rgb(0x8A8578));
    for side in [-1.0f32, 1.0] {
        let x0 = if side < 0.0 { -26.0 } else { 12.0 };
        let panel = r(x0, -4.0, 14.0, 8.0);
        framed(panel, rgb(0x2F4F86));
        for k in 1..7 {
            p.rect_filled(r(x0 + k as f32 * 2.0, -4.0, 0.34, 8.0), 0.0, rgb(0x6F8FC6));
        }
        for k in 1..4 {
            p.rect_filled(r(x0, -4.0 + k as f32 * 2.0, 14.0, 0.34), 0.0, rgb(0x6F8FC6));
        }
        p.rect_filled(r(x0 + 1.0, -3.0, 3.0, 1.0), 0.0, rgb(0x9DB6E0));
    }
    // the body, its foil band and the light
    framed(r(-6.0, -5.0, 12.0, 10.0), rgb(0xC9C2B0));
    p.rect_filled(r(-6.0, -1.5, 12.0, 3.0), 0.0, rgb(0xD8A93A));
    p.rect_filled(r(-6.0, -1.5, 12.0, 0.6), 0.0, rgb(0xF1CF6A));
    p.rect_filled(r(-5.0, -4.0, 3.0, 1.0), 0.0, rgb(0xE8E2D2));
    // a slow heartbeat: two short blinks, then a rest
    let beat = (phase * 0.07) % 2.4;
    let on = beat < 0.12 || (0.3..0.42).contains(&beat);
    let light = r(3.0, 2.5, 1.5, 1.5);
    if on {
        p.rect_filled(light.expand(u), 0.0, Color32::from_white_alpha(70));
    }
    p.rect_filled(light, 0.0, if on { Color32::WHITE } else { rgb(0x5A5A60) });
    // the antenna and the dish
    p.rect_filled(r(-0.4, -10.0, 0.8, 5.0), 0.0, rgb(0x8A8578));
    let dish = c + vec2(0.0, -10.0 * u);
    for (r, col) in [(3.6 * u, INK), (3.0 * u, rgb(0xE6E2D8))] {
        let half: Vec<Pos2> = (0..=16)
            .map(|k| {
                let a = std::f32::consts::PI * k as f32 / 16.0;
                pos2(dish.x - r * a.cos(), dish.y - r * a.sin())
            })
            .collect();
        p.add(egui::Shape::convex_polygon(half, col, Stroke::NONE));
    }
    p.rect_filled(Rect::from_min_size(dish - vec2(0.6 * u, 0.6 * u), vec2(1.2 * u, 1.2 * u)), 0.0, rgb(0x8A8578));
}
/// A wagon's columns of items once its driver rides the balloon.
const WIDE_COLS: usize = 7;
/// The widest the heap on the balloon grows; past it, it grows upwards.
const HEAP_MAX_BASE: usize = 26;
/// The most items the heap shows: past it, that many picked evenly stand for the rest.
const HEAP_SHOWN: usize = HEAP_MAX_BASE * (HEAP_MAX_BASE + 1) / 2;

/// The items of the balloon's the heap shows: all up to the most it shows, past that that many picked evenly
/// (rarest first as given).
fn heap_pick<'a>(items: &[&'a CaravanItem]) -> Vec<&'a CaravanItem> {
    let (n, k) = (items.len(), items.len().min(HEAP_SHOWN));
    (0..k).map(|i| items[i * n / k.max(1)]).collect()
}
/// The balloon: its envelope's radius; the platform under it (the driver's seat at its front, its deck), the items
/// heaped on it, the gap above them up to the envelope's mouth, the ropes down to the wagon.
const ENVELOPE_R: f32 = 72.0;
/// The most it inflates to: fully inflated, two balloons side by side (a wagon's step apart) keep a gap.
const ENVELOPE_MAX_R: f32 = 118.0;
/// The narrowest platform; it widens with the heap on it.
const PLATFORM_MIN_W: f32 = 150.0;
const PLATFORM_FRONT: f32 = 58.0;
const PLATFORM_H: f32 = 12.0;
const HEAP_ITEM: f32 = 8.5;
/// The heap's items overlap: this far apart side by side, and row over row.
const HEAP_CELL: f32 = 6.5;
const HEAP_ROW: f32 = 5.5;
const MOUTH_GAP: f32 = 26.0;
const TETHER: f32 = 160.0;

/// The balloon colours a player picks from (pastels): the middle gore's; the outer ones are a softer shade of it.
pub const BALLOON_COLOURS: [Color32; 9] = [
    rgb(0xC98A9A), // rose (the first)
    rgb(0xE9B48F), // peach
    rgb(0xE8D58A), // butter
    rgb(0xA3D3AE), // mint
    rgb(0x8FCFC6), // seafoam
    rgb(0x95BEDD), // sky
    rgb(0xB3A3D9), // lavender
    rgb(0xD7A8CF), // lilac
    rgb(0xE79F94), // coral
];
const BALLOON_CREAM: Color32 = rgb(0xEDE6DA);

/// A rounded block with a dark outline (the round animals'), `r` its corners' radius, all in the scene's units.
fn rblock(p: &egui::Painter, t: &T, x: f32, y: f32, w: f32, h: f32, r: f32, fill: Color32) {
    p.rect_filled(t.r(x, y, w, h), r * t.f, INK);
    p.rect_filled(t.r(x + 3.0, y + 3.0, w - 6.0, h - 6.0), (r - 3.0).max(0.0) * t.f, fill);
}

/// A smooth curve from `a` past `c` to `b` (a quadratic one), as points.
fn curve(a: (f32, f32), c: (f32, f32), b: (f32, f32)) -> Vec<(f32, f32)> {
    (0..=12)
        .map(|k| {
            let u = k as f32 / 12.0;
            let v = 1.0 - u;
            (v * v * a.0 + 2.0 * v * u * c.0 + u * u * b.0, v * v * a.1 + 2.0 * v * u * c.1 + u * u * b.1)
        })
        .collect()
}

/// A thick round stroke along `pts` (a neck, a tail), `w` wide, a dark outline round it.
fn limb(p: &egui::Painter, t: &T, pts: &[(f32, f32)], w: f32, fill: Color32) {
    let at: Vec<Pos2> = pts.iter().map(|q| t.p(q.0, q.1)).collect();
    for (width, col) in [((w + 6.0) * t.f, INK), (w * t.f, fill)] {
        for q in &at {
            p.circle_filled(*q, width / 2.0, col);
        }
        p.add(egui::Shape::line(at.clone(), Stroke::new(width, col)));
    }
}

/// Two legs as the ox's: one at the front, one at the back, stepping in turn; hooves at their feet.
fn legs(p: &egui::Painter, t: &T, x: f32, y: f32, step: f32, coat: Color32, hoof: Color32) {
    for lx in [x + 30.0 + step, x + 82.0 - step] {
        block(p, t, lx, y + 56.0, 10.0, 36.0, coat);
        p.rect_filled(t.r(lx + 3.0, y + 86.0, 4.0, 3.0), 0.0, hoof);
    }
}

/// The draft animal's strap: from its back (`from`, the scene's units) down to the bar to the first wagon (which
/// starts at the animal's end, `OX_W` from its `x`, 40 above the road), so the two meet.
fn harness(p: &egui::Painter, t: &T, from: (f32, f32), x: f32, ground: f32) {
    p.line_segment([t.p(from.0, from.1), t.p(x + OX_W + 1.0, ground - 38.0)], Stroke::new(4.0 * t.f, INK));
}

/// A gear around `c`, its teeth reaching `r` out.
fn gear(p: &egui::Painter, c: Pos2, r: f32, col: Color32) {
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        let d = vec2(a.cos(), a.sin());
        p.line_segment([c + d * r * 0.6, c + d * (r + 2.0)], Stroke::new(3.0, col));
    }
    p.circle_stroke(c, r * 0.72, Stroke::new(2.5, col));
    p.circle_filled(c, r * 0.28, col);
}

/// The shuffle sign in `r`: two arrows crossing to the right.
fn shuffle_icon(p: &egui::Painter, r: Rect, col: Color32) {
    let s = Stroke::new(1.8, col);
    // flatter than it is wide
    let (l, rt) = (r.left(), r.right() - 3.0);
    let (t, b) = (r.center().y - r.height() * 0.26, r.center().y + r.height() * 0.26);
    // the lines crossing
    p.line_segment([pos2(l, t), pos2(l + r.width() * 0.25, t)], s);
    p.line_segment([pos2(l + r.width() * 0.25, t), pos2(rt - 4.0, b)], s);
    p.line_segment([pos2(l, b), pos2(l + r.width() * 0.25, b)], s);
    p.line_segment([pos2(l + r.width() * 0.25, b), pos2(rt - 4.0, t)], s);
    // their arrow heads
    for y in [t, b] {
        p.add(egui::Shape::convex_polygon(vec![pos2(rt + 3.0, y), pos2(rt - 3.0, y - 3.5), pos2(rt - 3.0, y + 3.5)], col, Stroke::NONE));
        p.line_segment([pos2(rt - 4.0, y), pos2(rt - 2.0, y)], s);
    }
}

/// A small picture of a tether style in `r` (the palette's buttons).
fn tether_icon(p: &egui::Painter, r: Rect, style: usize) {
    let rope = rgb(0xB89A6A);
    let (l, rt, top, bot, mx) = (r.left() + 3.0, r.right() - 3.0, r.top(), r.bottom(), r.center().x);
    match style {
        1 => {
            p.line_segment([pos2(mx, top), pos2(mx, bot - 4.0)], Stroke::new(5.0, rope));
            p.circle_stroke(pos2(mx, bot - 2.0), 3.0, Stroke::new(1.5, rgb(0x9A958A)));
        }
        2 => {
            for x in [l, rt] {
                let mut y = top;
                while y < bot {
                    p.circle_stroke(pos2(x, y + 1.5), 1.5, Stroke::new(1.0, rgb(0x9A958A)));
                    y += 4.0;
                }
            }
        }
        3 => {
            for (x, side) in [(l, -1.0f32), (rt, 1.0)] {
                let pts: Vec<Pos2> = (0..=10)
                    .map(|k| {
                        let f = k as f32 / 10.0;
                        pos2(x + (std::f32::consts::PI * f).sin() * 3.0 * side, top + (bot - top) * f)
                    })
                    .collect();
                p.add(egui::Shape::line(pts, Stroke::new(1.5, rope)));
            }
        }
        4 => {
            for x in [mx - 4.0, mx + 4.0] {
                p.line_segment([pos2(x, top), pos2(x, bot)], Stroke::new(1.5, rope));
            }
            let mut y = top + 3.0;
            while y < bot {
                p.line_segment([pos2(mx - 4.0, y), pos2(mx + 4.0, y)], Stroke::new(1.5, rgb(0x8C6C47)));
                y += 5.0;
            }
        }
        _ => {
            for x in [l, rt] {
                p.line_segment([pos2(x, top), pos2(x, bot)], Stroke::new(1.5, rope));
            }
        }
    }
}

/// The colours of a player who never picked any: a middle and sides drawn at random once by their member id, so
/// they keep them (in every Gobbler alike) until they pick their own.
fn unpicked_balloon(player: i64) -> i64 {
    let n = BALLOON_COLOURS.len() as i64;
    let mut rnd = lg_app::java::JavaRandom::new(player.wrapping_mul(0x9E37_79B9).wrapping_add(17));
    let middle = i64::from(rnd.next_int(n as i32));
    let side = (middle + 1 + i64::from(rnd.next_int(n as i32 - 1))) % n;
    middle + n * (side + 1)
}

/// A balloon's five gores (whose it is, the colour picked; None: [`unpicked_balloon`]): the colour picked in the
/// middle, a second pastel on both sides, picked at random among the others but the same for that player and colour
/// wherever it is drawn.
fn balloon_gores(player: i64, colour: Option<i32>) -> [Color32; 5] {
    let n = BALLOON_COLOURS.len() as i64;
    let v = colour.map(i64::from).filter(|v| (0..n * (n + 1)).contains(v)).unwrap_or_else(|| unpicked_balloon(player));
    // from 9 up the sides' colour comes with it (middle + 9 * (side + 1)); below, one picked for the player
    let i = v % n;
    let other = if v >= n {
        v / n - 1
    } else {
        let mut rnd = lg_app::java::JavaRandom::new(player.wrapping_mul(31).wrapping_add(i));
        (i + 1 + i64::from(rnd.next_int(n as i32 - 1))) % n
    };
    let (middle, side) = (BALLOON_COLOURS[i as usize], BALLOON_COLOURS[other as usize]);
    [side, BALLOON_CREAM, middle, BALLOON_CREAM, side]
}

/// A player's balloon's middle gore (the colour the charts start from, see [`crate::chord::vivid`]).
pub fn balloon_middle(player: i64, colour: Option<i32>) -> Color32 {
    balloon_gores(player, colour)[2]
}

/// Bag colours, rarest first: the order of the bag counts, and the pile order from the top down.
const BAG_ORDER: [&str; 11] = ["White", "Orange", "Red", "Gold", "Teal", "Blue", "Purple", "Egg Basket", "Pink", "Brown", "Other"];

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

const SKY: Color32 = rgb(0x141B2B);
const WOOD: Color32 = rgb(0x8C6C47);
const WOOD_DARK: Color32 = rgb(0x6B4E2E);
const INK: Color32 = rgb(0x2C1D0E);
const BONE: Color32 = rgb(0xE9D8B8);
const BLANKET: Color32 = rgb(0xB8364A);
const FLAG_2: Color32 = rgb(0xD2B988);
const FLAG_3: Color32 = rgb(0xC8814A);
const TAG: Color32 = rgb(0x2E2116);
const ROAD_EDGE: Color32 = rgb(0x6B4E2E);
const DARK: Color32 = rgb(0x1A120A);
const GOLD_BODY: Color32 = rgb(0xE5B23A);
const GOLD_BAND: Color32 = rgb(0xB0306E);
const STONE: [Color32; 5] = [Color32::BLACK, rgb(0x4CD15A), rgb(0x3FB6F2), rgb(0xB05CF0), rgb(0xF2C232)];

/// The caravan page's own state: the member shown below, the zoom, when it was last asked for.
#[derive(Default)]
pub struct CaravanView {
    picked: i64,
    /// The zoom wanted (Ctrl + wheel), and the one shown, gliding towards it.
    zoom: Option<f64>,
    shown_zoom: Option<f64>,
    /// The scene's scroll offset and size last frame and its scale then; where in the view the pointer zoomed
    /// (while the zoom glides, that point stays under it).
    road: Option<(egui::Vec2, egui::Vec2, f32, f32)>,
    /// Your balloon clicked: the palette open there.
    palette: Option<egui::Pos2>,
    /// Your wagon clicked: its paints open there.
    paint_palette: Option<egui::Pos2>,
    /// The draft animal clicked: the vote open there.
    vote_palette: Option<egui::Pos2>,
    zoom_anchor: Option<egui::Vec2>,
    asked_at: i64,
    /// The first look after the app started: zoomed in on you (0 not yet, 1 zoomed, finding your wagon, 2 done), and
    /// the scroll offset that puts it in the middle (applied the next frame).
    focus: u8,
    focus_to: Option<egui::Vec2>,
    /// Mockup: the customization panel open, and what is picked in it (wagon paint, animal, banner, time of day,
    /// order, motion, the shown things as bits).
    custom_open: bool,
    custom_seen: bool,
    custom: [usize; 7],
    /// Mockup: the satellite's hologram of the past seasons, open.
    holo: Option<holo::Holo>,
    /// The zoom wanted before the satellite was clicked (back to it on closing).
    holo_zoom: Option<f64>,
    /// The scene's point (across, above the road; at scale 1) in the middle of the view when it was clicked: the
    /// view goes back to it on closing.
    holo_back: Option<(f32, f32)>,
    /// The zoom a change of season ends on (the new caravan whole), kept after it.
    swap_zoom: Option<f64>,
    /// The season whose caravan is on the road (0 the one running now, then the past ones, the latest first), and
    /// a change of it under way: from, to, when the hologram was told (the frame clock, s).
    era: usize,
    swap: Option<Swap>,
    /// The strikes of the change under way already heard (by when it was told, and their numbers).
    zapped: (u64, Vec<usize>),
    /// The seasons (see `eras`), and what they were made from.
    eras: Option<((u64, usize, usize, usize, i64), Vec<holo::Era>)>,
}

/// Mockups: the wheels in a style (0 four spokes, 1 six spokes, 2 a solid plank disc, 3 an iron rim with eight spokes)
/// and the draft animal (0 ox, 1 horse, 2 llama, 3 camel).
pub static WHEEL_STYLE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);
/// The wheels a player picks from (by their numbers).
pub const WHEELS: [&str; 4] = ["Four spokes", "Six spokes", "Plank disc", "Iron rim"];
pub static ANIMAL: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);
/// Pictures: the vote for the next animal open (at the animal).
pub static VOTE_PREVIEW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The draft animals, by the server's numbers.
pub const ANIMALS: [&str; 4] = ["Ox", "Horse", "Llama", "Camel"];

/// Mockup: the caravan's customization (a gear in the head opens it; nothing it picks is used yet).
pub static CUSTOMIZE_MOCKUP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The wagon paints a player picks from (the first: the plain oak).
pub const PAINTS: [(&str, Color32); 6] = [
    ("Oak", rgb(0x8C6C47)),
    ("Walnut", rgb(0x5A3E2B)),
    ("Birch", rgb(0xC8B08A)),
    ("Red lacquer", rgb(0x9A3A30)),
    ("Teal", rgb(0x3A7A78)),
    ("Ebony", rgb(0x2E2620)),
];

/// Whether the first look after a start zooms in on you (pictures of the whole caravan switch it off).
pub static FOCUS_ON_START: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
/// The zoom before you pick one (the whole caravan across the view).
const DEFAULT_ZOOM: f64 = 0.974;

/// Java `Color.darker`.
fn darker(c: Color32) -> Color32 {
    Color32::from_rgb((c.r() as f32 * 0.7) as u8, (c.g() as f32 * 0.7) as u8, (c.b() as f32 * 0.7) as u8)
}

/// Java `Color.brighter`.
fn brighter(c: Color32) -> Color32 {
    let i = 3u8;
    let (r, g, b) = (c.r(), c.g(), c.b());
    if r == 0 && g == 0 && b == 0 {
        return Color32::from_rgb(i, i, i);
    }
    let up = |v: u8| {
        let v = if v > 0 && v < i { i } else { v };
        ((v as f32 / 0.7) as u32).min(255) as u8
    };
    Color32::from_rgb(up(r), up(g), up(b))
}

fn rarity(it: &CaravanItem) -> usize {
    BAG_ORDER.iter().position(|b| *b == it.bag).unwrap_or(BAG_ORDER.len())
}

fn points(data: &GameData, w: &lg_app::server::ScoreWeights, it: &CaravanItem) -> f64 {
    lg_app::guild::score(data, w, it.item_id, &it.r#where, it.enchants)
}

/// Java `score`: a member's points: their tally, or the items listed if the server sends no tally.
pub fn score(data: &GameData, w: &lg_app::server::ScoreWeights, m: &CaravanMember) -> f64 {
    if !m.tally.is_empty() {
        return lg_app::guild::total(data, w, &m.tally);
    }
    let sum: f64 = m.items.iter().map(|it| points(data, w, it)).sum();
    (sum * 10.0 + 0.5).floor() / 10.0
}

/// A wagon's pile split for the balloon: the items on the balloon and those on the wagon now, both rarest first.
/// The finds are gone through in the order they came: each item not on the wagon goes onto it (also one already up on
/// the balloon: found again, it shows on the wagon); when the wagon is full (the first one, then the wider ones once
/// the driver sits on the balloon), its whole load goes up to the balloon, where each item is only once, and the wagon
/// starts again with the new find. So the wagon shows the latest finds; an item can be on both.
fn balloon_split<'a>(m: &'a CaravanMember, once: Vec<&'a CaravanItem>) -> (Vec<&'a CaravanItem>, Vec<&'a CaravanItem>) {
    let (up, wagon) = loads(&m.items);
    let (up, wagon): (std::collections::HashSet<i32>, std::collections::HashSet<i32>) =
        (up.into_iter().collect(), wagon.into_iter().collect());
    let on_balloon = once.iter().copied().filter(|it| up.contains(&it.item_id)).collect();
    let on_wagon = once.into_iter().filter(|it| wagon.contains(&it.item_id)).collect();
    (on_balloon, on_wagon)
}

/// The items (by id) up on the balloon and those on the wagon now, from a member's finds (newest first, as listed):
/// see `balloon_split`.
fn loads(items: &[CaravanItem]) -> (Vec<i32>, Vec<i32>) {
    let rows = PILE_ROWS.load(std::sync::atomic::Ordering::Relaxed).max(1);
    let (first, later) = (PILE_COLS * rows, WIDE_COLS * rows);
    // oldest first (as listed for finds at the same moment, newest first: from the end)
    let mut order: Vec<&CaravanItem> = items.iter().rev().collect();
    order.sort_by(|a, b| when(a).cmp(when(b)));
    let mut up: Vec<i32> = Vec::new();
    let mut wagon: Vec<i32> = Vec::new();
    for it in order {
        if wagon.contains(&it.item_id) {
            continue;
        }
        let room = if up.is_empty() { first } else { later };
        if wagon.len() >= room {
            for id in wagon.drain(..) {
                if !up.contains(&id) {
                    up.push(id);
                }
            }
        }
        wagon.push(it.item_id);
    }
    (up, wagon)
}

/// When a find came, comparable: its time (the player's own clock, as recorded).
fn when(it: &CaravanItem) -> &str {
    it.time.as_str()
}

/// The rows of the heap on the balloon from the bottom up (how many items each holds): a pyramid, as wide as it must
/// be up to the widest, past that full rows of the widest under a pyramid of it.
fn heap_rows(n: usize) -> Vec<usize> {
    let mut base = 1;
    while base * (base + 1) / 2 < n && base < HEAP_MAX_BASE {
        base += 1;
    }
    let pyramid = base * (base + 1) / 2;
    let full = n.saturating_sub(pyramid).div_ceil(base);
    let mut rows: Vec<usize> = std::iter::repeat_n(base, full).chain((1..=base).rev()).collect();
    // only as many rows as it takes
    let mut room = 0;
    let mut used = 0;
    for r in &rows {
        if room >= n {
            break;
        }
        room += r;
        used += 1;
    }
    rows.truncate(used.max(1));
    rows
}

/// The platform under a heap of `n` items shown: the seat, the heap and a little room, at least the narrowest.
fn platform_w(n: usize) -> f32 {
    let base = heap_rows(n).first().copied().unwrap_or(1);
    (PLATFORM_FRONT + base as f32 * HEAP_CELL + HEAP_ITEM + 16.0).max(PLATFORM_MIN_W)
}

/// The envelope's radius over a platform that wide: a little more for each widening, up to fully inflated.
fn envelope_r(plat_w: f32) -> f32 {
    let widest = PLATFORM_FRONT + HEAP_MAX_BASE as f32 * HEAP_CELL + HEAP_ITEM + 16.0;
    let share = ((plat_w - PLATFORM_MIN_W) / (widest - PLATFORM_MIN_W)).clamp(0.0, 1.0);
    ENVELOPE_R + (ENVELOPE_MAX_R - ENVELOPE_R) * share
}

/// The balloon's half width at `dy` below its envelope's centre (negative: above) for radius `r`, None outside it.
fn envelope_half(dy: f32, r: f32) -> Option<f32> {
    let low = r * 1.3;
    if !(-r..=low).contains(&dy) {
        return None;
    }
    if dy <= 0.0 {
        return Some((r * r - dy * dy).sqrt());
    }
    let v = dy / low;
    Some(14.0 + (r - 14.0) * (v * std::f32::consts::FRAC_PI_2).cos().powf(1.15))
}

/// Java `pile`: what a wagon carries, rarest first: every item once, with its copies.
fn pile(m: &CaravanMember) -> (Vec<&CaravanItem>, HashMap<i32, i32>) {
    let mut loot: Vec<&CaravanItem> = m.items.iter().collect();
    loot.sort_by_key(|it| rarity(it));
    let mut once: Vec<&CaravanItem> = Vec::new();
    let mut copies: HashMap<i32, i32> = HashMap::new();
    for it in loot {
        let n = copies.entry(it.item_id).or_insert(0);
        if *n == 0 {
            once.push(it);
        }
        *n += 1;
    }
    (once, copies)
}

/// The caravan's coordinates (unzoomed, as Java draws them) on screen.
struct T {
    o: Pos2,
    start: f32,
    ground: f32,
    f: f32,
    /// Where the road line is on screen.
    gy: f32,
}

impl T {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        pos2(self.o.x + self.start + (x - PAD) * self.f, self.gy + (y - self.ground) * self.f)
    }

    fn r(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_max(self.p(x, y), self.p(x + w, y + h))
    }
}

/// A filled block with a dark pixel outline.
fn block(painter: &egui::Painter, t: &T, x: f32, y: f32, w: f32, h: f32, fill: Color32) {
    painter.rect_filled(t.r(x, y, w, h), 0.0, INK);
    painter.rect_filled(t.r(x + 3.0, y + 3.0, w - 6.0, h - 6.0), 0.0, fill);
}

/// What was drawn where: the wagons and walkers, the pile items.
#[derive(Default)]
struct Hits {
    /// Where the draft animal is (none yet: nothing).
    animal: Option<Rect>,
    members: Vec<(Rect, i64)>,
    /// The balloons' envelopes, by whose they are.
    balloons: Vec<(Rect, i64)>,
    items: Vec<(Rect, i32, f64, bool)>,
    /// The satellite (mockup: a click opens the past seasons).
    satellite: Option<Rect>,
}

struct Scene<'a> {
    data: &'a GameData,
    /// The guild's draft animal (0 ox, 1 horse, 2 llama, 3 camel).
    animal: usize,
    weights: &'a lg_app::server::ScoreWeights,
    riders: Vec<&'a CaravanMember>,
    walkers: Vec<&'a CaravanMember>,
    /// Animation time in steps of 70 ms, with the fraction: the wheels and the road move smoothly, the legs step.
    phase: f64,
    picked: i64,
    me: i64,
    /// Your balloon's colour and tether as picked here (before the server has them).
    own_balloon: Option<i32>,
    own_tether: Option<i32>,
    own_paint: Option<i32>,
    own_wheels: Option<i32>,
    gold: Color32,
    gold_hover: Color32,
    /// The Profile's own wagon: no score plate, the name in the middle.
    small: bool,
}

impl Scene<'_> {
    /// A member's wagon wood (yours as picked here): its colour and the darker one of its shadows.
    fn wood(&self, m: &CaravanMember) -> (Color32, Color32) {
        let picked = if m.id == self.me { self.own_paint.or(m.paint) } else { m.paint };
        match picked.filter(|k| *k > 0).and_then(|k| PAINTS.get(k as usize)) {
            Some((_, c)) => (*c, darker(*c)),
            None => (WOOD, WOOD_DARK),
        }
    }

    fn plate(&self, m: &CaravanMember) -> String {
        lg_app::guild::whole(score(self.data, self.weights, m))
    }

    fn walker_tag(&self, m: &CaravanMember) -> String {
        format!("{} · {}", m.ign, self.plate(m))
    }

    fn walker_width(&self, painter: &egui::Painter, m: &CaravanMember) -> f32 {
        WALKER_W.max(jtext::width(painter, &self.walker_tag(m), &text(17.0)) + 24.0)
    }

    fn content_width(&self, painter: &egui::Painter) -> f32 {
        let mut w = OX_W + self.riders.len() as f32 * (BAR + WAGON_W + STEP_W) + if self.walkers.is_empty() { 0.0 } else { 46.0 };
        for m in &self.walkers {
            w += self.walker_width(painter, m);
        }
        w
    }

    fn content_height(&self) -> f32 {
        let tall = |m: &CaravanMember| {
            let (up, rest) = balloon_split(m, pile(m).0);
            let cols = if up.is_empty() { PILE_COLS } else { WIDE_COLS };
            let rows = rest.len().div_ceil(cols) as f32 * (ITEM + ITEM_GAP);
            let shown = up.len().min(HEAP_SHOWN);
            let heap = (heap_rows(shown).len() as f32 * HEAP_ROW + HEAP_ITEM).max(DRIVER - 8.0);
            rows + if up.is_empty() { 0.0 } else { TETHER + PLATFORM_H + heap + MOUTH_GAP + envelope_r(platform_w(shown)) * 2.3 + 8.0 }
        };
        let h = self.riders.iter().map(|m| tall(m)).fold(0.0, f32::max);
        150f32.max(32.0 + BED_H + h + 12.0)
    }

    /// Java `fit`: enlarged up to MAX_FIT while it fits the width (with a margin) and the sky.
    /// Enlarged up to MAX_FIT while it fits the width (with a margin) and `height`; too high for it, made smaller to
    /// fit down to 70 %; too wide, dragged into view instead.
    fn fit(&self, painter: &egui::Painter, width: f32, height: f32) -> f32 {
        let by_width = (width - 2.0 * FIT_MARGIN) / self.content_width(painter);
        let by_height = (height - 34.0 - 16.0) / self.content_height();
        let up = MAX_FIT.min(by_width).min(by_height);
        if up >= 1.0 { up } else { by_height.clamp(0.7, 1.0) }
    }

    /// The guild's draft animal pulling (pictures may pick one).
    fn paint_ox(&self, p: &egui::Painter, t: &T, x: f32, ground: f32) {
        let pick = ANIMAL.load(std::sync::atomic::Ordering::Relaxed);
        let kind = if pick != usize::MAX { pick } else { self.animal };
        Self::draw_animal(kind, self.phase, p, t, x, ground);
    }

    /// A draft animal (0 ox, 1 horse, 2 llama, 3 camel) at `x`, its feet on `ground`, at the animation's `phase`.
    fn draw_animal(kind: usize, phase: f64, p: &egui::Painter, t: &T, x: f32, ground: f32) {
        match kind {
            1 => Self::paint_horse(phase, p, t, x, ground),
            2 => Self::paint_llama(phase, p, t, x, ground),
            3 => Self::paint_camel(phase, p, t, x, ground),
            _ => Self::paint_plain_ox(phase, p, t, x, ground),
        }
    }

    fn paint_plain_ox(phase: f64, p: &egui::Painter, t: &T, x: f32, ground: f32) {
        let half = (phase as i64 / 4 % 2) as f32;
        let y = ground - 96.0 - half * 2.0;
        let step = if phase as i64 / 4 % 2 == 0 { 3.0 } else { -3.0 };
        // round as the other animals: its body, its head with curved horns, its two legs and blanket
        block(p, t, x + 30.0 + step, y + 58.0, 10.0, 34.0, WOOD_DARK);
        block(p, t, x + 80.0 - step, y + 58.0, 10.0, 34.0, WOOD_DARK);
        rblock(p, t, x + 20.0, y + 20.0, 80.0, 44.0, 18.0, WOOD);
        limb(p, t, &curve((x + 6.0, y + 12.0), (x - 2.0, y + 4.0), (x + 2.0, y - 4.0)), 4.0, BONE);
        limb(p, t, &curve((x + 24.0, y + 12.0), (x + 32.0, y + 4.0), (x + 28.0, y - 4.0)), 4.0, BONE);
        rblock(p, t, x - 2.0, y + 8.0, 34.0, 30.0, 12.0, WOOD);
        p.rect_filled(t.r(x + 6.0, y + 18.0, 5.0, 5.0), 0.0, DARK);
        rblock(p, t, x + 40.0, y + 15.0, 40.0, 11.0, 4.0, BLANKET);
        harness(p, t, (x + 98.0, y + 42.0), x, ground);
    }

    /// A member's wheels (yours as picked here; pictures may pick one for all).
    fn wheels_of(&self, m: &CaravanMember) -> usize {
        let pick = WHEEL_STYLE.load(std::sync::atomic::Ordering::Relaxed);
        if pick != usize::MAX {
            return pick;
        }
        let picked = if m.id == self.me { self.own_wheels.or(m.wheels) } else { m.wheels };
        picked.map_or(0, |w| w.clamp(0, WHEELS.len() as i32 - 1) as usize)
    }

    /// A wheel in a style, its middle at (cx, cy), turning with the animation's `phase`.
    fn wheel(phase: f64, style: usize, p: &egui::Painter, t: &T, cx: f32, cy: f32) {
        let c = t.p(cx, cy);
        let a = -phase * 0.18;
        // spokes turning: `n` across the wheel (each a line through the middle), `len` out from it
        let spokes = |n: usize, len: f32, w: f32, col: Color32| {
            for i in 0..n {
                let s = a + i as f64 * std::f64::consts::PI / n as f64;
                let (dx, dy) = ((s.cos() * f64::from(len)) as f32, (s.sin() * f64::from(len)) as f32); // not rounded: smooth
                p.line_segment([t.p(cx - dx, cy - dy), t.p(cx + dx, cy + dy)], Stroke::new(w * t.f, col));
            }
        };
        match style {
            1 => {
                // six thin spokes and a hub
                p.circle_filled(c, 19.0 * t.f, WOOD_DARK);
                p.circle_stroke(c, 17.0 * t.f, Stroke::new(5.0 * t.f, INK));
                spokes(3, 14.0, 2.5, INK);
                p.circle_filled(c, 4.5 * t.f, INK);
                p.circle_filled(c, 2.0 * t.f, WOOD);
            }
            2 => {
                // a solid disc of planks, an iron band round it, a square hub
                p.circle_filled(c, 19.0 * t.f, WOOD);
                p.circle_stroke(c, 17.5 * t.f, Stroke::new(4.0 * t.f, rgb(0x55524C)));
                p.circle_stroke(c, 19.0 * t.f, Stroke::new(1.5 * t.f, INK));
                spokes(1, 15.0, 1.5, WOOD_DARK);
                let s = a + std::f64::consts::FRAC_PI_2;
                for off in [-6.0f32, 6.0] {
                    let (ux, uy) = (s.cos() as f32, s.sin() as f32);
                    let (nx, ny) = (-uy * off, ux * off);
                    p.line_segment(
                        [t.p(cx + nx - ux * 13.0, cy + ny - uy * 13.0), t.p(cx + nx + ux * 13.0, cy + ny + uy * 13.0)],
                        Stroke::new(1.5 * t.f, WOOD_DARK),
                    );
                }
                p.rect_filled(Rect::from_center_size(c, vec2(8.0 * t.f, 8.0 * t.f)), 1.0, rgb(0x55524C));
                p.rect_stroke(Rect::from_center_size(c, vec2(8.0 * t.f, 8.0 * t.f)), 1.0, Stroke::new(1.0 * t.f, INK), StrokeKind::Inside);
            }
            3 => {
                // an iron rim with eight spokes and a brass hub
                p.circle_filled(c, 19.0 * t.f, rgb(0x3A2E22));
                spokes(4, 15.0, 2.0, rgb(0x9A958A));
                p.circle_stroke(c, 16.5 * t.f, Stroke::new(5.0 * t.f, rgb(0x6E6A62)));
                p.circle_stroke(c, 19.0 * t.f, Stroke::new(1.5 * t.f, INK));
                p.circle_filled(c, 4.5 * t.f, rgb(0xC9A23A));
                p.circle_stroke(c, 4.5 * t.f, Stroke::new(1.0 * t.f, INK));
            }
            _ => {
                p.circle_filled(c, 19.0 * t.f, WOOD_DARK);
                p.circle_stroke(c, 17.0 * t.f, Stroke::new(5.0 * t.f, INK));
                spokes(2, 14.0, 4.0, INK);
            }
        }
    }

    /// Mockup: a horse pulling, facing left (its head at `x`): a round body, its neck curving up to the head, a mane
    /// along it, two legs as the ox's.
    fn paint_horse(phase: f64, p: &egui::Painter, t: &T, x: f32, ground: f32) {
        const COAT: Color32 = rgb(0x7A4A2A);
        const MANE: Color32 = rgb(0x2E1C12);
        let half = (phase as i64 / 4 % 2) as f32;
        let y = ground - 96.0 - half * 2.0;
        let step = if phase as i64 / 4 % 2 == 0 { 3.0 } else { -3.0 };
        legs(p, t, x, y, step, COAT, MANE);
        // the neck: a smooth curve up and forward to the head, the mane on its back
        limb(p, t, &curve((x + 38.0, y + 38.0), (x + 22.0, y + 22.0), (x + 18.0, y + 6.0)), 18.0, COAT);
        limb(p, t, &curve((x + 34.0, y + 26.0), (x + 28.0, y + 14.0), (x + 26.0, y + 2.0)), 5.0, MANE);
        rblock(p, t, x + 22.0, y + 26.0, 80.0, 38.0, 16.0, COAT);
        // the tail swinging down from the back
        limb(p, t, &curve((x + 100.0, y + 34.0), (x + 114.0, y + 40.0), (x + 110.0, y + 62.0)), 7.0, MANE);
        rblock(p, t, x - 6.0, y - 2.0, 34.0, 18.0, 8.0, COAT);
        rblock(p, t, x + 18.0, y - 10.0, 7.0, 11.0, 3.0, COAT);
        p.rect_filled(t.r(x + 4.0, y + 3.0, 4.0, 4.0), 0.0, DARK);
        rblock(p, t, x + 46.0, y + 21.0, 36.0, 11.0, 4.0, BLANKET);
        harness(p, t, (x + 100.0, y + 44.0), x, ground);
    }

    /// Mockup: a llama pulling, facing left, its long neck curving up, its blanket in many colours; two legs.
    fn paint_llama(phase: f64, p: &egui::Painter, t: &T, x: f32, ground: f32) {
        const WOOL: Color32 = rgb(0xEDE2CC);
        const SHADE: Color32 = rgb(0xC9B898);
        let half = (phase as i64 / 4 % 2) as f32;
        let y = ground - 96.0 - half * 2.0;
        let step = if phase as i64 / 4 % 2 == 0 { 3.0 } else { -3.0 };
        legs(p, t, x, y, step, SHADE, rgb(0x5A4A38));
        // the neck: long, up from the chest in a soft curve
        limb(p, t, &curve((x + 38.0, y + 40.0), (x + 22.0, y + 22.0), (x + 22.0, y - 4.0)), 18.0, WOOL);
        rblock(p, t, x + 26.0, y + 30.0, 76.0, 36.0, 17.0, WOOL);
        // a fluffy tail
        rblock(p, t, x + 98.0, y + 28.0, 12.0, 14.0, 6.0, WOOL);
        rblock(p, t, x + 2.0, y - 16.0, 32.0, 16.0, 8.0, WOOL);
        rblock(p, t, x + 18.0, y - 26.0, 6.0, 12.0, 3.0, WOOL);
        rblock(p, t, x + 26.0, y - 26.0, 6.0, 12.0, 3.0, WOOL);
        p.rect_filled(t.r(x + 10.0, y - 11.0, 4.0, 4.0), 0.0, DARK);
        // the blanket in stripes, rounded at its ends
        let blanket = t.r(x + 46.0, y + 24.0, 42.0, 15.0);
        p.rect_filled(blanket.expand(1.5 * t.f), 5.0 * t.f, INK);
        for (k, c) in [rgb(0xC83A4A), rgb(0xE8A33A), rgb(0x3A9A8A), rgb(0x6A3AA0)].iter().enumerate() {
            let r = t.r(x + 46.0 + k as f32 * 10.5, y + 24.0, 10.5, 15.0);
            let round = match k {
                0 => egui::CornerRadius { nw: (5.0 * t.f) as u8, sw: (5.0 * t.f) as u8, ..Default::default() },
                3 => egui::CornerRadius { ne: (5.0 * t.f) as u8, se: (5.0 * t.f) as u8, ..Default::default() },
                _ => egui::CornerRadius::ZERO,
            };
            p.rect_filled(r, round, *c);
        }
        harness(p, t, (x + 100.0, y + 46.0), x, ground);
    }

    /// Mockup: a camel pulling, facing left, its round hump high, its neck dipping low and up to the head; two legs.
    fn paint_camel(phase: f64, p: &egui::Painter, t: &T, x: f32, ground: f32) {
        const SAND: Color32 = rgb(0xC9A06A);
        const SAND_DARK: Color32 = rgb(0x9A7448);
        let half = (phase as i64 / 4 % 2) as f32;
        let y = ground - 96.0 - half * 2.0;
        let step = if phase as i64 / 4 % 2 == 0 { 3.0 } else { -3.0 };
        legs(p, t, x, y, step, SAND_DARK, rgb(0x5A4028));
        // the neck: forward and low from the chest, then up to the head
        limb(p, t, &curve((x + 36.0, y + 42.0), (x + 6.0, y + 46.0), (x + 6.0, y + 14.0)), 16.0, SAND);
        // the hump behind the body's top, one round shape with it
        rblock(p, t, x + 46.0, y + 4.0, 44.0, 40.0, 20.0, SAND);
        rblock(p, t, x + 24.0, y + 28.0, 84.0, 36.0, 16.0, SAND);
        p.rect_filled(t.r(x + 49.0, y + 28.0, 38.0, 8.0), 0.0, SAND);
        limb(p, t, &curve((x + 104.0, y + 34.0), (x + 116.0, y + 42.0), (x + 110.0, y + 58.0)), 5.0, SAND_DARK);
        rblock(p, t, x - 10.0, y + 2.0, 30.0, 16.0, 8.0, SAND);
        p.rect_filled(t.r(x - 4.0, y + 6.0, 4.0, 4.0), 0.0, DARK);
        rblock(p, t, x + 46.0, y + 30.0, 46.0, 11.0, 4.0, BLANKET);
        harness(p, t, (x + 104.0, y + 46.0), x, ground);
    }

    /// A faceted gem around (cx, cy), turned by angle.
    fn gem(p: &egui::Painter, t: &T, cx: f32, cy: f32, c: Color32, angle: f32) {
        let r = 5.0;
        let rot = |x: f32, y: f32| {
            let (s, co) = angle.sin_cos();
            t.p(cx + x * co - y * s, cy + x * s + y * co)
        };
        let d = vec![rot(0.0, -r), rot(r, 0.0), rot(0.0, r), rot(-r, 0.0)];
        p.add(egui::Shape::convex_polygon(d.clone(), c, Stroke::NONE));
        p.add(egui::Shape::convex_polygon(vec![rot(0.0, 0.0), rot(r, 0.0), rot(0.0, r)], darker(c), Stroke::NONE));
        p.add(egui::Shape::closed_line(d, Stroke::new(t.f, INK)));
        let shine = rot(-2.0, -3.0);
        p.rect_filled(Rect::from_min_size(shine, vec2(2.0 * t.f, 2.0 * t.f)), 0.0, brighter(brighter(c)));
    }

    /// Java `paintPile`: gems heaped on (cx, bottom), rows narrowing upwards, each turned and nudged a little.
    fn gem_pile(p: &egui::Painter, t: &T, gems: &[usize], seed: i64, cx: f32, bottom: f32, width: f32) {
        let mut rnd = lg_app::java::JavaRandom::new(seed.wrapping_mul(31).wrapping_add(gems.len() as i64));
        let step = 11.0 - 4.0;
        let per_row = 1.max((width / step) as usize);
        let (mut row, mut i) = (0usize, 0usize);
        let mut placed = Vec::new();
        while i < gems.len() {
            // narrowing every second row: a heap, not a column
            let in_row = 1.max(per_row.saturating_sub(row / 2)).min(gems.len() - i);
            let row_w = (in_row - 1) as f32 * step;
            for k in 0..in_row {
                let gx = (cx - (row_w / 2.0).floor() + k as f32 * step) as i32 + rnd.next_int(3) - 1;
                let gy = (bottom - 5.0 - row as f32 * 6.0) as i32 + rnd.next_int(3) - 1;
                let a = rnd.next_int(360);
                placed.push((gx as f32, gy as f32, gems[i], a));
                i += 1;
            }
            row += 1;
        }
        for (x, y, r, a) in placed {
            Scene::gem(p, t, x, y, STONE[r], (a as f32).to_radians());
        }
    }

    /// Java `paintStep` and `paintHoard`: the step at the back with a stone per enchanted item (a chest when many).
    fn step(&self, p: &egui::Painter, t: &T, m: &CaravanMember, x: f32, y: f32, left: [usize; 5]) {
        let mut stones: Vec<usize> = m.items.iter().filter(|it| it.enchants > 0).map(|it| it.enchants.min(4) as usize).collect();
        stones.sort_unstable();
        block(p, t, x, y, STEP_W, 7.0, WOOD);
        // held off the wagon's back: a brace from low on the wagon up under the step, and a bracket at the joint
        let brace = [t.p(x - 2.0, y + 21.0), t.p(x + 1.0, y + 21.0), t.p(x + 20.0, y + 6.0), t.p(x + 15.0, y + 6.0)];
        p.add(egui::Shape::convex_polygon(brace.to_vec(), INK, Stroke::NONE));
        p.rect_filled(t.r(x - 2.0, y + 1.0, 5.0, 10.0), 0.0, INK);
        p.rect_filled(t.r(x, y + 3.0, 1.0, 1.0), 0.0, GOLD_BODY);
        p.rect_filled(t.r(x, y + 8.0, 1.0, 1.0), 0.0, GOLD_BODY);
        if stones.is_empty() {
            return;
        }
        let cx = x + (STEP_W / 2.0).floor();
        let per = if stones.len() <= 12 {
            1
        } else if stones.len() <= 50 {
            4
        } else {
            10
        };
        let mut count = [0usize; 5];
        for s in &stones {
            count[*s] += 1;
        }
        let mut shown = Vec::new();
        for (r, n) in count.iter().enumerate().skip(1) {
            let k = if *n == 0 { 0 } else { 1.max(n / per) };
            // in the gold chest what has not gone out of it (four at a time, counted)
            let k = if per == 10 { left[r] } else { k };
            shown.extend(std::iter::repeat_n(r, k));
        }
        if per == 1 {
            return Scene::gem_pile(p, t, &shown, m.id, cx, y, 40.0);
        }
        let gold = per == 10;
        let (body, band, lock) = if gold { (GOLD_BODY, GOLD_BAND, BONE) } else { (WOOD, INK, GOLD_BODY) };
        let (w, h) = (38.0, 20.0);
        let (bx, rim) = (cx - w / 2.0, y - h);
        block(p, t, bx + 2.0, rim - 15.0, w - 4.0, 15.0, if gold { GOLD_BAND } else { WOOD_DARK });
        p.rect_filled(t.r(bx + 8.0, rim - 12.0, 3.0, 12.0), 0.0, band);
        p.rect_filled(t.r(bx + w - 11.0, rim - 12.0, 3.0, 12.0), 0.0, band);
        p.rect_filled(t.r(bx + 3.0, rim - 2.0, w - 6.0, 6.0), 0.0, rgb(0x1E140A));
        Scene::gem_pile(p, t, &shown, m.id, cx, rim + 3.0, 30.0);
        block(p, t, bx, rim, w, h, body);
        p.rect_filled(t.r(bx + 8.0, rim + 3.0, 3.0, h - 6.0), 0.0, band);
        p.rect_filled(t.r(bx + w - 11.0, rim + 3.0, 3.0, h - 6.0), 0.0, band);
        p.rect_filled(t.r(bx + 3.0, rim + 3.0, w - 6.0, 2.0), 0.0, band);
        p.rect_filled(t.r(cx - 4.0, rim + 4.0, 8.0, 9.0), 0.0, INK);
        p.rect_filled(t.r(cx - 2.0, rim + 6.0, 4.0, 5.0), 0.0, lock);
    }

    /// The gold chest's stones (each standing for ten enchanted items of a rarity, only over 50 enchanted items in
    /// all; else a stone per item): each colour's go out four at a time once a fifth comes, so the chest keeps one
    /// to four of each. By rarity: the stones in the chest, and those that went out of it (counted for later, not
    /// shown).
    fn hoard(m: &CaravanMember) -> ([usize; 5], [usize; 5]) {
        let mut count = [0usize; 5];
        for it in m.items.iter().filter(|it| it.enchants > 0) {
            count[it.enchants.min(4) as usize] += 1;
        }
        let gold = count.iter().sum::<usize>() > 50;
        let (mut chest, mut out) = ([0usize; 5], [0usize; 5]);
        for r in 1..5 {
            let k = if count[r] == 0 { 0 } else { 1.max(count[r] / if gold { 10 } else { 1 }) };
            out[r] = if gold { k.saturating_sub(1) / 4 } else { 0 };
            chest[r] = k - 4 * out[r];
        }
        (chest, out)
    }

    /// The member's most played character, facing left.
    fn driver(&self, ui: &Ui, icons: &mut crate::icons::Icons, p: &egui::Painter, m: &CaravanMember, r: Rect, tint: Color32) -> bool {
        let Some(c) = &m.character else { return false };
        let skin = if c.skin > 0 { c.skin } else { c.class_type };
        let Some(tex) = icons.skin(ui.ctx(), self.data, skin, c.tex1, c.tex2, DRIVER as u32) else { return false };
        p.image(tex.id(), r, Rect::from_min_max(pos2(1.0, 0.0), pos2(0.0, 1.0)), tint);
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn wagon(
        &self,
        ui: &Ui,
        icons: &mut crate::icons::Icons,
        p: &egui::Painter,
        t: &T,
        m: &CaravanMember,
        index: usize,
        x: f32,
        ground: f32,
        plate_w: f32,
        hits: &mut Hits,
    ) {
        let bed_y = ground - 32.0 - BED_H;
        let bob = (2.0 * (self.phase * 0.25 + index as f64).sin()).round() as f32;
        let loot_bob = (2.0 * (self.phase * 0.06 + index as f64).sin()).round() as f32;
        let mine = m.id == self.me;
        let (once, copies) = pile(m);
        let (up, mut pile_items) = balloon_split(m, once);
        // the gold chest's stones (those gone out of it are counted, not shown)
        let (left, _gone) = Scene::hoard(m);
        pile_items.reverse(); // drawn from the bottom up
        // the driver up on the balloon: the seat free for items too
        let cols = if up.is_empty() { PILE_COLS } else { WIDE_COLS };
        let pile_w = cols as f32 * (ITEM + ITEM_GAP);
        let pile_x = if up.is_empty() { x + 52.0 } else { x + ((WAGON_W - pile_w) / 2.0).floor() };
        let rows_h = pile_items.len().div_ceil(cols) as f32 * (ITEM + ITEM_GAP);
        // the balloon above the pile, its ropes behind it
        let balloon_top = if up.is_empty() {
            None
        } else {
            let cx = pile_x + (pile_w / 2.0).floor();
            // the balloon floats on its own: slower than the loot bobs, smoothly (not in whole pixels), each its own way
            let float = (5.0 * (self.phase * 0.035 + index as f64 * 1.7).sin()) as f32;
            let deck_y = bed_y - rows_h - TETHER - PLATFORM_H + float;
            Some(self.balloon(ui, icons, p, t, m, &up, cx, deck_y, (x + 10.0, x + WAGON_W - 10.0, bed_y), mine, hits))
        };
        let mut top = balloon_top.unwrap_or(bed_y);
        for (i, it) in pile_items.iter().enumerate() {
            let (row, col) = (i / cols, i % cols);
            let in_row = cols.min(pile_items.len() - row * cols);
            let row_x = pile_x + ((pile_w - in_row as f32 * (ITEM + ITEM_GAP)) / 2.0).floor();
            let ix = row_x + col as f32 * (ITEM + ITEM_GAP);
            let iy = bed_y - (row as f32 + 1.0) * (ITEM + ITEM_GAP) + loot_bob;
            top = top.min(iy);
            let ir = t.r(ix, iy, ITEM, ITEM);
            hits.items.push((ir, it.item_id, points(self.data, self.weights, it), mine));
            if let Some(tex) = icons.object(ui.ctx(), self.data, it.item_id, ITEM as u32) {
                p.image(tex.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
            let c = copies.get(&it.item_id).copied().unwrap_or(1);
            if c > 1 {
                let f = text(13.0 * t.f);
                let at = t.p(ix + ITEM + 2.0, iy + ITEM + 4.0);
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        jtext::draw(p, at + vec2(dx as f32, dy as f32), Align2::RIGHT_BOTTOM, &c.to_string(), &f, INK);
                    }
                }
                jtext::draw(p, at, Align2::RIGHT_BOTTOM, &c.to_string(), &f, Color32::WHITE);
            }
        }
        // the step high up above the bar to the next wagon (the chest and its stones not crossed by it)
        self.step(p, t, m, x + WAGON_W, bed_y + BED_H - 22.0, left);
        if up.is_empty() {
            self.driver(ui, icons, p, m, t.r(x - 4.0, bed_y - DRIVER + 14.0 + bob, DRIVER, DRIVER), Color32::WHITE);
        }
        // the bed (in the member's paint) with the score plate and the name
        let (wood, wood_dark) = self.wood(m);
        // the name light on a dark paint, so it reads
        let luma = 0.299 * f32::from(wood.r()) + 0.587 * f32::from(wood.g()) + 0.114 * f32::from(wood.b());
        let name_ink = if luma < 105.0 { BONE } else { DARK };
        block(p, t, x, bed_y, WAGON_W, BED_H, wood);
        p.rect_filled(t.r(x + 3.0, bed_y + BED_H - 9.0, WAGON_W - 6.0, 6.0), 0.0, wood_dark);
        let pf = text(19.0);
        let sf = text(19.0 * t.f);
        let wid = |s: &str| jtext::width(p, s, &pf);
        if self.small {
            let mut name: Vec<char> = m.ign.chars().collect();
            while wid(&name.iter().collect::<String>()) > WAGON_W - 20.0 && name.len() > 3 {
                name.pop();
            }
            let name: String = name.into_iter().collect();
            jtext::draw(p, t.p(x + WAGON_W / 2.0, bed_y + 15.5), Align2::CENTER_CENTER, &name, &sf, name_ink);
            Self::wheel(self.phase, self.wheels_of(m), p, t, x + 15.0 + 19.0, ground - 19.0);
            Self::wheel(self.phase, self.wheels_of(m), p, t, x + WAGON_W - 15.0 - 19.0, ground - 19.0);
            hits.members.push((t.r(x, bed_y, WAGON_W, ground - bed_y), m.id));
            return;
        }
        let rank = self.plate(m);
        let plate = match index {
            0 => self.gold,
            1 => FLAG_2,
            2 => FLAG_3,
            _ => BONE,
        };
        let rw = plate_w.max(wid(&rank) + 10.0);
        p.rect_filled(t.r(x + 6.0, bed_y + 5.0, rw, 21.0), 0.0, plate);
        p.rect_stroke(t.r(x + 6.0, bed_y + 5.0, rw - 1.0, 20.0), 0.0, Stroke::new(t.f, INK), StrokeKind::Inside);
        jtext::draw(p, t.p(x + 6.0 + rw / 2.0, bed_y + 15.5), Align2::CENTER_CENTER, &rank, &sf, DARK);
        let free = WAGON_W - rw - 20.0;
        let mut name: Vec<char> = m.ign.chars().collect();
        while wid(&name.iter().collect::<String>()) > free && name.len() > 3 {
            name.pop();
        }
        let name: String = name.into_iter().collect();
        jtext::draw(p, t.p(x + rw + 10.0 + free / 2.0, bed_y + 15.5), Align2::CENTER_CENTER, &name, &sf, name_ink);
        if m.id == self.picked {
            p.rect_stroke(
                t.r(x - 3.0, bed_y - 3.0, WAGON_W + 5.0, BED_H + 5.0),
                0.0,
                Stroke::new(3.0 * t.f, self.gold_hover),
                StrokeKind::Middle,
            );
        }
        Self::wheel(self.phase, self.wheels_of(m), p, t, x + 15.0 + 19.0, ground - 19.0);
        Self::wheel(self.phase, self.wheels_of(m), p, t, x + WAGON_W - 15.0 - 19.0, ground - 19.0);
        hits.members.push((t.r(x, bed_y, WAGON_W, ground - bed_y), m.id));
    }

    /// A hot air balloon carrying a platform (its deck's top at `deck_y`): the driver sitting at its front, the items
    /// heaped as a pyramid on the rest of it; tied down to the wagon bed's corners. Its top.
    #[allow(clippy::too_many_arguments)]
    fn balloon(
        &self,
        ui: &Ui,
        icons: &mut crate::icons::Icons,
        p: &egui::Painter,
        t: &T,
        m: &CaravanMember,
        items: &[&CaravanItem],
        cx: f32,
        deck_y: f32,
        tie: (f32, f32, f32),
        mine: bool,
        hits: &mut Hits,
    ) -> f32 {
        // the heap: about the sweet spot of them at most, the others counted on the tag
        let shown = heap_pick(items);
        let rows = heap_rows(shown.len());
        let plat_w = platform_w(shown.len());
        let er = envelope_r(plat_w);
        let (bx, by) = (cx - plat_w / 2.0, deck_y);
        // the heap's ground: the deck after the seat, its middle where the pyramid stands
        let heap_cx = bx + PLATFORM_FRONT + (plat_w - PLATFORM_FRONT) / 2.0;
        let load_top = by - (rows.len() as f32 * HEAP_ROW + HEAP_ITEM).max(DRIVER - 8.0);
        // the envelope above the load
        let low = er * 1.3;
        let mouth = load_top - MOUTH_GAP;
        let ey = mouth - low;
        // the tethers down to the wagon, the ropes up to the mouth
        let rope = Stroke::new(2.0 * t.f, INK);
        let (top, bottom) = (by + PLATFORM_H, tie.2);
        let mid_x = (tie.0 + tie.1) / 2.0;
        let forced = TETHER_STYLE.load(std::sync::atomic::Ordering::Relaxed);
        let picked = if m.id == self.me { self.own_tether.or(m.tether) } else { m.tether };
        let style = if forced != usize::MAX { forced } else { picked.map_or(0, |s| s.clamp(0, TETHER_STYLES as i32 - 1) as usize) };
        match style {
            1 => {
                // one big, girthy rope from the deck's middle down to an iron ring on the wagon, its strands twisting
                let (a, b) = (t.p(cx, top), t.p(mid_x, bottom - 9.0));
                p.line_segment([a, b], Stroke::new(10.0 * t.f, INK));
                p.line_segment([a, b], Stroke::new(7.0 * t.f, rgb(0xB89A6A)));
                let n = ((bottom - 9.0 - top) / 5.0).max(1.0) as usize;
                for k in 0..n {
                    let f = (k as f32 + 0.5) / n as f32;
                    let q = a + (b - a) * f;
                    p.line_segment(
                        [q + vec2(-3.0 * t.f, -1.5 * t.f), q + vec2(3.0 * t.f, 1.5 * t.f)],
                        Stroke::new(1.5 * t.f, rgb(0x8C7048)),
                    );
                }
                p.line_segment([a, b], Stroke::new(1.0 * t.f, rgb(0xD8BE8C)));
                p.circle_stroke(t.p(mid_x, bottom - 5.0), 6.0 * t.f, Stroke::new(4.0 * t.f, INK));
                p.circle_stroke(t.p(mid_x, bottom - 5.0), 6.0 * t.f, Stroke::new(2.5 * t.f, rgb(0x9A958A)));
            }
            2 => {
                // two chains: links side on and face on in turn
                for (a, b) in [(bx + 8.0, tie.0), (bx + plat_w - 8.0, tie.1)] {
                    let n = ((bottom - top) / 6.0).max(1.0) as usize;
                    for k in 0..n {
                        let f0 = k as f32 / n as f32;
                        let f1 = (k as f32 + 1.0) / n as f32;
                        let p0 = t.p(a + (b - a) * f0, top + (bottom - top) * f0);
                        let p1 = t.p(a + (b - a) * f1, top + (bottom - top) * f1);
                        if k % 2 == 0 {
                            p.rect_stroke(
                                Rect::from_two_pos(p0 - vec2(2.0 * t.f, 0.0), p1 + vec2(2.0 * t.f, 0.0)),
                                2.0 * t.f,
                                Stroke::new(1.5 * t.f, rgb(0x9A958A)),
                                StrokeKind::Middle,
                            );
                        } else {
                            p.line_segment([p0, p1], Stroke::new(2.0 * t.f, rgb(0x6E6A62)));
                        }
                    }
                }
            }
            3 => {
                // two slack ropes, sagging outwards a little and swinging with the balloon
                let sway = (4.0 * (self.phase * 0.035).sin()) as f32;
                for (a, b, side) in [(bx + 8.0, tie.0, -1.0f32), (bx + plat_w - 8.0, tie.1, 1.0)] {
                    let n = 20;
                    let pts: Vec<Pos2> = (0..=n)
                        .map(|k| {
                            let f = k as f32 / n as f32;
                            let bow = (std::f32::consts::PI * f).sin() * (14.0 * side + sway);
                            t.p(a + (b - a) * f + bow, top + (bottom - top) * f)
                        })
                        .collect();
                    p.add(egui::Shape::line(pts, rope));
                }
            }
            4 => {
                // a rope ladder from the deck's middle down to the wagon
                let (w2, n) = (7.0, ((bottom - top) / 9.0).max(1.0) as usize);
                for side in [-1.0f32, 1.0] {
                    p.line_segment([t.p(cx + side * w2, top), t.p(mid_x + side * w2, bottom)], Stroke::new(2.0 * t.f, INK));
                }
                for k in 1..n {
                    let f = k as f32 / n as f32;
                    let x = cx + (mid_x - cx) * f;
                    let y = top + (bottom - top) * f;
                    p.line_segment([t.p(x - w2, y), t.p(x + w2, y)], Stroke::new(2.0 * t.f, rgb(0x8C6C47)));
                }
            }
            _ => {
                p.line_segment([t.p(bx + 8.0, top), t.p(tie.0, bottom)], rope);
                p.line_segment([t.p(bx + plat_w - 8.0, top), t.p(tie.1, bottom)], rope);
            }
        }
        for (a, b) in [(-14.0, 4.0), (14.0, plat_w - 4.0), (-5.0, PLATFORM_FRONT), (5.0, plat_w * 0.78)] {
            p.line_segment([t.p(cx + a, mouth), t.p(bx + b, by)], Stroke::new(1.5 * t.f, INK));
        }
        // the envelope: outline, the gores in their colours (sampled down it), seams, crown and mouth ring
        let steps = 48;
        let ys: Vec<f32> = (0..=steps).map(|i| -er + (er + low) * i as f32 / steps as f32).collect();
        let half = |dy: f32| envelope_half(dy, er).unwrap_or(0.0);
        let outline: Vec<Pos2> = ys
            .iter()
            .map(|dy| t.p(cx + half(*dy) + 3.0, ey + dy))
            .chain(ys.iter().rev().map(|dy| t.p(cx - half(*dy) - 3.0, ey + dy)))
            .collect();
        p.add(egui::Shape::convex_polygon(outline.clone(), INK, Stroke::NONE));
        let colour = if m.id == self.me { self.own_balloon.or(m.balloon) } else { m.balloon };
        let gores = balloon_gores(m.id, colour);
        let n = gores.len() as f32;
        // a gore is bounded by meridians: x = cx + sin(k * pi/2) * half
        let at = |k: f32, dy: f32| cx + (k * std::f32::consts::FRAC_PI_2).sin() * half(dy);
        for (g, col) in gores.iter().enumerate() {
            let (a, b) = (-1.0 + 2.0 * g as f32 / n, -1.0 + 2.0 * (g as f32 + 1.0) / n);
            // one mesh down the gore (pieces side by side would show seams)
            let mut mesh = egui::Mesh::default();
            for dy in &ys {
                mesh.colored_vertex(t.p(at(a, *dy), ey + dy), *col);
                mesh.colored_vertex(t.p(at(b, *dy), ey + dy), *col);
            }
            for i in 0..ys.len() as u32 - 1 {
                let k = 2 * i;
                mesh.add_triangle(k, k + 1, k + 2);
                mesh.add_triangle(k + 1, k + 3, k + 2);
            }
            p.add(egui::Shape::mesh(mesh));
        }
        for k in 1..gores.len() {
            let kk = -1.0 + 2.0 * k as f32 / n;
            let pts: Vec<Pos2> = ys.iter().map(|dy| t.p(at(kk, *dy), ey + dy)).collect();
            p.add(egui::Shape::line(pts, Stroke::new(1.5 * t.f, INK.gamma_multiply(0.7))));
        }
        hits.balloons.push((Rect::from_points(&outline), m.id));
        p.add(egui::Shape::closed_line(outline, Stroke::new(t.f, INK)));
        block(p, t, cx - 12.0, ey - er - 6.0, 24.0, 9.0, WOOD_DARK);
        block(p, t, cx - 17.0, mouth - 3.0, 34.0, 8.0, WOOD_DARK);
        // now and then the burner fires up into the envelope for five seconds, each balloon on its own rhythm
        let secs = self.phase * 0.07;
        let period = 20.0 + (m.id.rem_euclid(7) as f64) * 2.0;
        let offset = (m.id.wrapping_mul(17).rem_euclid(97)) as f64;
        let into = if ALWAYS_BURN.load(std::sync::atomic::Ordering::Relaxed) { 2.5 } else { (secs + offset) % period };
        if into < 5.0 {
            // up and down quickly while burning, rising at the start and dying down at the end
            let swell = ((into / 0.6).min(1.0) * ((5.0 - into) / 0.6).min(1.0)) as f32;
            let flicker = (0.75 + 0.25 * (self.phase * 1.9).sin() * (self.phase * 0.7).cos()) as f32;
            let tall = 30.0 * swell * flicker;
            let wide = 6.0 * swell;
            if tall > 1.0 {
                // from the burner just below the mouth up into it: what reaches the ring is inside the balloon (cut off)
                let base = mouth + 22.0;
                let below_ring = t.p(0.0, mouth + 5.0).y;
                let p = &p.with_clip_rect(
                    Rect::from_min_max(pos2(f32::NEG_INFINITY, below_ring), pos2(f32::INFINITY, f32::INFINITY)).intersect(p.clip_rect()),
                );
                let lean = (2.0 * (self.phase * 1.3).sin()) as f32;
                let flame = |h: f32, w: f32, col: Color32| {
                    p.add(egui::Shape::convex_polygon(
                        vec![t.p(cx - w, base), t.p(cx + w, base), t.p(cx + lean * h / tall, base - h)],
                        col,
                        Stroke::NONE,
                    ));
                };
                flame(tall, wide, rgb(0xE8662A));
                flame(tall * 0.72, wide * 0.68, rgb(0xF4A63A));
                flame(tall * 0.42, wide * 0.38, rgb(0xFFE38A));
            }
        }
        // the driver sitting at the front, low on the deck
        let bob = (2.0 * (self.phase * 0.25).sin()).round() as f32;
        // a bit smaller up there than on the wagon
        const RIDER: f32 = 48.0;
        self.driver(ui, icons, p, m, t.r(bx + 6.0, by - RIDER + 9.0 + bob, RIDER, RIDER), Color32::WHITE);
        // the deck: planks over a beam, a post at each end
        block(p, t, bx + 12.0, by + PLATFORM_H - 3.0, plat_w - 24.0, 7.0, WOOD_DARK);
        // the balloon's deck in its own wood (not the wagon's paint)
        block(p, t, bx, by, plat_w, PLATFORM_H, WOOD);
        let mut px = bx + 22.0;
        while px < bx + plat_w - 6.0 {
            p.rect_filled(t.r(px, by + 3.0, 2.0, PLATFORM_H - 6.0), 0.0, WOOD_DARK);
            px += 22.0;
        }
        for x in [bx + 1.0, bx + plat_w - 6.0] {
            block(p, t, x, by - 14.0, 5.0, 16.0, WOOD_DARK);
        }
        // the heap: from the bottom row up, each row from its middle outwards, the rarest on top
        let mut slots: Vec<(f32, f32)> = Vec::new();
        for (row, in_row) in rows.iter().copied().enumerate() {
            let row_w = in_row as f32 * HEAP_CELL;
            let mut order: Vec<usize> = (0..in_row).collect();
            let mid = (in_row as f32 - 1.0) / 2.0;
            order.sort_by(|a, b| (*a as f32 - mid).abs().total_cmp(&(*b as f32 - mid).abs()).then(a.cmp(b)));
            for k in order {
                // nudged a little, as a heap lies
                let j = ((row * 7 + k * 13) % 5) as f32 * 0.4 - 0.8;
                slots.push((heap_cx - row_w / 2.0 + k as f32 * HEAP_CELL + j, by - HEAP_ITEM - row as f32 * HEAP_ROW - j.abs() * 0.5));
            }
        }
        for (it, (ix, iy)) in shown.iter().rev().zip(slots.iter()) {
            let ir = t.r(*ix, *iy, HEAP_ITEM, HEAP_ITEM);
            hits.items.push((ir, it.item_id, points(self.data, self.weights, it), mine));
            if let Some(tex) = icons.object(ui.ctx(), self.data, it.item_id, HEAP_ITEM as u32) {
                p.image(tex.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
        }
        ey - er - 6.0
    }

    #[allow(clippy::too_many_arguments)]
    fn walker(
        &self,
        ui: &Ui,
        icons: &mut crate::icons::Icons,
        p: &egui::Painter,
        t: &T,
        m: &CaravanMember,
        index: usize,
        x: f32,
        slot: f32,
        ground: f32,
        hits: &mut Hits,
    ) {
        let step = ((self.phase as i64 / 4 + index as i64) % 2) as f32 * 2.0;
        let top = ground - DRIVER + 2.0 - step;
        let fx = x + ((slot - DRIVER) / 2.0).floor();
        block(p, t, fx + 40.0, top + 22.0, 18.0, 24.0, WOOD);
        p.rect_filled(t.r(fx + 44.0, top + 38.0, 10.0, 6.0), 0.0, WOOD_DARK);
        if !self.driver(ui, icons, p, m, t.r(fx, top, DRIVER, DRIVER), Color32::WHITE) {
            block(p, t, fx + 12.0, top + 10.0, 24.0, 34.0, fixed::MUTED);
        }
        let tag = self.walker_tag(m);
        let tw = jtext::width(p, &tag, &text(17.0)) + 10.0;
        let (tx, ty) = (x + ((slot - tw) / 2.0).floor(), ground - 2.0);
        p.rect_filled(t.r(tx, ty, tw, 20.0), 0.0, TAG);
        let edge = if m.id == self.picked { self.gold_hover } else { ROAD_EDGE };
        p.rect_stroke(t.r(tx, ty, tw - 1.0, 19.0), 0.0, Stroke::new(t.f, edge), StrokeKind::Inside);
        jtext::draw(p, t.p(tx + 5.0, ty + 10.0), Align2::LEFT_CENTER, &tag, &text(17.0 * t.f), FLAG_2);
        hits.members.push((t.r(x, top, slot, ground + 20.0 - top), m.id));
    }
}

/// Java `Scene.small(0.5)` as the Profile shows it: your wagon alone behind the ox, half size, from just above its
/// pile down (`WAGON_SKY` of sky kept). Its rect; a click on it is the caller's.
#[allow(clippy::too_many_arguments)]
pub fn small_wagon(
    ui: &Ui,
    icons: &mut crate::icons::Icons,
    data: &GameData,
    weights: &lg_app::server::ScoreWeights,
    m: &CaravanMember,
    gold: Color32,
    at: Pos2,
    phase: f64,
) -> Rect {
    const ZOOM: f32 = 0.5;
    const WAGON_SKY: f32 = 10.0;
    let painter = ui.painter();
    let scene = Scene {
        data,
        animal: 0,
        weights,
        riders: vec![m],
        walkers: Vec::new(),
        phase,
        picked: -1,
        me: m.id,
        own_balloon: None,
        own_tether: None,
        own_paint: None,
        own_wheels: None,
        gold,
        gold_hover: gold,
        small: true,
    };
    let scene_h = HEIGHT.max(scene.content_height() + 34.0 + 20.0);
    let width = (PAD + scene.content_width(painter) + PAD) * ZOOM;
    let content_top = ((scene_h - 34.0 - scene.content_height()) * ZOOM).floor();
    let crop = (content_top - WAGON_SKY).max(0.0);
    let shown = Rect::from_min_size(at, vec2(width.ceil(), (scene_h * ZOOM).ceil() - crop));
    let p2 = painter.with_clip_rect(shown.intersect(painter.clip_rect()));
    let o = at - vec2(0.0, crop);
    let extra = scene_h - HEIGHT;
    if extra > 0.0 {
        p2.rect_filled(Rect::from_min_size(o, vec2(width, extra * ZOOM)), 0.0, SKY);
    }
    crate::guild::backdrop(&p2, Rect::from_min_size(o + vec2(0.0, extra * ZOOM), vec2(width, HEIGHT * ZOOM)), phase, ZOOM, true);
    let ground = HEIGHT - 34.0;
    let t = T { o, start: PAD * ZOOM, ground, f: ZOOM, gy: o.y + (extra + ground) * ZOOM };
    scene.paint_ox(&p2, &t, PAD, ground);
    let mut hits = Hits::default();
    p2.rect_filled(t.r(PAD + OX_W, ground - 40.0, BAR, 4.0), 0.0, INK);
    scene.wagon(ui, icons, &p2, &t, m, 0, PAD + OX_W + BAR, ground, 0.0, &mut hits);
    shown
}

/// The animation's time (in steps of 70 ms, with the fraction) from the frame clock, and the next frame asked for
/// soon: the wheels and the road roll on smoothly while a caravan is shown.
pub fn phase(ui: &Ui) -> f64 {
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
    ui.input(|i| i.time) * 1000.0 / 70.0
}

/// "12 min ago" from a find's local time.
fn ago(zone: &lg_app::localtime::Zone, now: i64, time: &str) -> String {
    zone.parse_local(time).map_or(time.to_string(), |t| crate::profile::ago(now, t))
}

impl CaravanView {
    /// Mockup: the customization panel at the caravan's top right. "Your caravan" (synced: everyone sees it) and
    /// "View" (only you).
    fn customize(&mut self, ui: &mut Ui, p: &crate::theme::Palette, body: Rect) {
        const W: f32 = 400.0;
        let at = pos2(body.right() - W - 34.0, body.top() + 44.0);
        let mut picks = self.custom;
        let mut close = false;
        egui::Area::new(egui::Id::unique("lg-caravan-customize")).order(egui::Order::Foreground).fixed_pos(at).show(ui.ctx(), |ui| {
            egui::Frame::new().fill(p.paper).stroke(Stroke::new(2.0, p.gold)).corner_radius(6.0).inner_margin(12.0).show(ui, |ui| {
                ui.set_width(W);
                let f = text(18.0);
                let lh = jtext::height(ui.painter(), &f);
                // the head: the title and a close cross
                let (head, _) = ui.allocate_exact_size(vec2(W, lh + 4.0), Sense::hover());
                jtext::draw(
                    ui.painter(),
                    head.left_center(),
                    Align2::LEFT_CENTER,
                    "Customize the caravan",
                    &crate::theme::head(17.0),
                    p.ink,
                );
                let xr = Rect::from_center_size(pos2(head.right() - 10.0, head.center().y), vec2(20.0, 20.0));
                let xh =
                    ui.interact(xr, ui.scope_id().with("customize-close"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
                let ink = if xh.hovered() { p.gold } else { p.ink_muted };
                for (a, b) in [(vec2(-5.0, -5.0), vec2(5.0, 5.0)), (vec2(-5.0, 5.0), vec2(5.0, -5.0))] {
                    ui.painter().line_segment([xr.center() + a, xr.center() + b], Stroke::new(2.0, ink));
                }
                close = xh.clicked();
                // a section's caption: gold, a line under it, a note at its right
                let caption = |ui: &mut Ui, name: &str, note: &str| {
                    ui.add_space(10.0);
                    let (r, _) = ui.allocate_exact_size(vec2(W, lh + 6.0), Sense::hover());
                    let t = jtext::draw(ui.painter(), r.left_top(), Align2::LEFT_TOP, name, &widgets::small(), p.gold);
                    jtext::draw(ui.painter(), pos2(r.right(), t.center().y), Align2::RIGHT_CENTER, note, &text(14.0), fixed::MUTED);
                    ui.painter().rect_filled(
                        Rect::from_min_size(pos2(r.left(), r.bottom() - 2.0), vec2(W, 2.0)),
                        0.0,
                        p.gold.gamma_multiply(0.6),
                    );
                    ui.add_space(6.0);
                };
                // a row: its label at the left, the choices at the right
                let row = |ui: &mut Ui, label: &str, names: &[&str], picked: &mut usize| {
                    let (r, _) = ui.allocate_exact_size(vec2(W, 30.0), Sense::hover());
                    jtext::draw(ui.painter(), r.left_center(), Align2::LEFT_CENTER, label, &f, p.ink_soft);
                    let sw = widgets::segmented_width(ui.painter(), names, true);
                    if let Some(i) = widgets::segmented(ui, p, pos2(r.right() - sw, r.top()), 30.0, names, *picked, true, &[]) {
                        *picked = i;
                    }
                    ui.add_space(6.0);
                };
                caption(ui, "YOUR CARAVAN", "everyone sees it");
                // the wagon's paint: swatches
                let (r, _) = ui.allocate_exact_size(vec2(W, 30.0), Sense::hover());
                jtext::draw(ui.painter(), r.left_center(), Align2::LEFT_CENTER, "Wagon paint", &f, p.ink_soft);
                for (i, (name, col)) in PAINTS.iter().enumerate().rev() {
                    let k = (PAINTS.len() - 1 - i) as f32;
                    let sr = Rect::from_min_size(pos2(r.right() - 30.0 - k * 36.0, r.top()), vec2(30.0, 30.0));
                    let resp = ui
                        .interact(sr, ui.scope_id().with(("paint", i)), Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(*name);
                    ui.painter().rect_filled(sr, 4.0, *col);
                    // planks
                    for y in [sr.top() + 10.0, sr.top() + 20.0] {
                        ui.painter().line_segment([pos2(sr.left() + 3.0, y), pos2(sr.right() - 3.0, y)], Stroke::new(1.0, darker(*col)));
                    }
                    let ring = if picks[0] == i {
                        Stroke::new(3.0, p.gold)
                    } else if resp.hovered() {
                        Stroke::new(2.0, p.ink)
                    } else {
                        Stroke::new(1.0, Color32::BLACK)
                    };
                    ui.painter().rect_stroke(sr, 4.0, ring, StrokeKind::Outside);
                    if resp.clicked() {
                        picks[0] = i;
                    }
                }
                ui.add_space(6.0);
                row(ui, "Draft animal", &["Ox", "Horse", "Llama", "Camel"], &mut picks[1]);
                row(ui, "Banner", &["None", "Guild", "Class"], &mut picks[2]);
                caption(ui, "VIEW", "only you");
                row(ui, "Time of day", &["Night", "Dusk", "Day", "Live"], &mut picks[3]);
                row(ui, "Order", &["Score", "Items", "Name"], &mut picks[4]);
                row(ui, "Motion", &["Full", "Calm", "Still"], &mut picks[5]);
                // what is drawn: ticks (on unless switched off)
                for (bit, name) in ["Names and scores", "Riders on the balloons", "Stars and moon", "The satellite"].iter().enumerate() {
                    let (r, _) = ui.allocate_exact_size(vec2(W, 26.0), Sense::hover());
                    let on = picks[6] & (1 << bit) == 0;
                    let cr = crate::social::pixel_check(ui.painter(), p, pos2(r.left(), r.center().y - 9.5), on);
                    jtext::draw(ui.painter(), pos2(cr.right() + 10.0, r.center().y), Align2::LEFT_CENTER, name, &f, p.ink_soft);
                    if ui
                        .interact(r, ui.scope_id().with(("show", bit)), Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        picks[6] ^= 1 << bit;
                    }
                }
                ui.add_space(8.0);
                let (r, _) = ui.allocate_exact_size(vec2(W, lh), Sense::hover());
                let reset =
                    jtext::draw(ui.painter(), r.right_center(), Align2::RIGHT_CENTER, "Reset to default", &text(16.0), fixed::MUTED);
                if ui
                    .interact(reset, ui.scope_id().with("customize-reset"), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    picks = [0; 7];
                }
            });
        });
        self.custom = picks;
        if close {
            self.custom_open = false;
        }
    }

    /// The page: the road in its frame, the status line, the picked member's card and best finds.
    pub fn show(&mut self, ui: &mut Ui, c: &mut Ctx, body: Rect) {
        let p = *c.p;
        let app = c.app;
        let data = app.world.data();
        let weights = &app.server.weights;
        let guild = &app.server.guild;
        let online = app.server.user.is_some() && app.server.state == lg_app::server::State::Online;
        let wanted = *self.zoom.get_or_insert_with(|| {
            c.props.get("caravanZoom").and_then(|v| v.trim().parse::<f64>().ok()).map_or(DEFAULT_ZOOM, |z| z.clamp(MIN_ZOOM, MAX_ZOOM))
        });
        // the zoom shown glides to the one wanted (a few frames), so zooming is smooth
        let shown = self.shown_zoom.get_or_insert(wanted);
        let dt = f64::from(ui.input(|i| i.stable_dt).min(0.1));
        *shown += (wanted - *shown) * (1.0 - (-dt * 14.0).exp());
        if (wanted - *shown).abs() < 1e-3 {
            *shown = wanted;
        } else {
            ui.ctx().request_repaint();
        }
        let zoom = *shown;
        // the minute's check while on screen, and a reload once your drops reached the server
        if online && (c.now - self.asked_at >= POLL_MS || guild.caravan_stale) {
            if self.asked_at != 0 || guild.caravan_stale {
                c.asks.push(Ask::Server(ServerAsk::CaravanLoad));
            }
            self.asked_at = c.now;
        }
        let (caravan, message) = match &guild.caravan {
            // the last one known while the server cannot be reached (it is asked for again meanwhile)
            Some(Ok(c))
                if guild.caravan_offline
                    || matches!(app.server.state, lg_app::server::State::Unreachable | lg_app::server::State::Connecting) =>
            {
                (Some(c), String::new())
            }
            _ if !online => (None, "Log in to a server in the Server tab to see your guild.".to_string()),
            None => (None, "Open this tab while logged in to a server to see your guild.".to_string()),
            Some(Err(e)) => (None, crate::guild::load_error_text(&app.profile.guild, e)),
            Some(Ok(c)) => (Some(c), String::new()),
        };
        // highest score first, then most items, then by name
        let mut members: Vec<&CaravanMember> = caravan.map(|c| c.members.iter().collect()).unwrap_or_default();
        let scores: HashMap<i64, f64> = members.iter().map(|m| (m.id, score(data, weights, m))).collect();
        members.sort_by(|a, b| {
            scores[&b.id]
                .total_cmp(&scores[&a.id])
                .then(b.total.cmp(&a.total))
                .then_with(|| a.ign.to_lowercase().cmp(&b.ign.to_lowercase()))
        });
        if !members.iter().any(|m| m.id == self.picked) {
            self.picked = members.first().map_or(-1, |m| m.id);
        }
        let me = app.server.user.as_ref().map_or(-1, |u| u.id);
        // mockup: the seasons (made when the hologram or a past season's caravan needs them)
        let frame_s = ui.input(|i| i.time);
        let holo_on_now = HOLO_MOCKUP.load(std::sync::atomic::Ordering::Relaxed);
        if !holo_on_now {
            self.era = 0;
            self.swap = None;
        }
        ERA_ON_ROAD.store(if self.swap.is_none() { self.era } else { 0 }, std::sync::atomic::Ordering::Relaxed);
        let held_swap = SWAP_PREVIEW.load(std::sync::atomic::Ordering::Relaxed);
        if holo_on_now && held_swap != u32::MAX {
            let at = frame_s - SWAP_LEAD - f64::from(held_swap % 100_000) / 1000.0;
            let f_start = self.road.map_or(1.0, |r| r.2);
            let off_start = self.road.map_or(egui::Vec2::ZERO, |r| r.0);
            self.swap = Some(Swap { from: 0, to: (held_swap / 100_000) as usize, at, zoom_before: wanted, f_start, off_start });
        }
        let need_eras = holo_on_now
            && (self.holo.is_some()
                || self.era != 0
                || self.swap.is_some()
                || HOLO_PREVIEW.load(std::sync::atomic::Ordering::Relaxed) != u32::MAX);
        if need_eras {
            let key = (
                guild.version,
                guild.log.drops.len(),
                guild.seasons.len(),
                app.missions.defs.as_ref().map_or(0, |d| d.len()),
                c.now / 3_600_000,
            );
            if self.eras.as_ref().is_none_or(|(k, _)| *k != key) {
                let built = eras(guild, app.missions.defs.as_deref(), caravan.map(|c| &c.season), &members, data, weights, c.now);
                self.eras = Some((key, built));
            }
        }
        let era_list: &[holo::Era] = match (&self.eras, need_eras) {
            (Some((_, v)), true) => v,
            _ => &[],
        };
        let era_now = self.era.min(era_list.len().saturating_sub(1));
        // the members of a season on the road (0: the caravan as it is)
        let of_era = |k: usize| -> Vec<&CaravanMember> {
            match era_list.get(k) {
                Some(e) if k > 0 => e.members.iter().collect(),
                _ => members.clone(),
            }
        };
        fn split(v: Vec<&CaravanMember>) -> (Vec<&CaravanMember>, Vec<&CaravanMember>) {
            v.into_iter().partition(|m| m.total >= WALK_BELOW)
        }
        // a change of season under way: each member struck in turn, the old one zapped away and the new one in
        let mut strikes: Vec<(usize, f32)> = Vec::new();
        // per wagon and walker place: whether someone stands there now
        let (mut rider_here, mut walker_here): (Vec<bool>, Vec<bool>) = (Vec::new(), Vec::new());
        // both caravans (to show them whole while it changes), and how far along (s since the strikes began; past
        // the last strike, how far into the way back)
        let mut swap_sets: Option<(Vec<&CaravanMember>, Vec<&CaravanMember>, Vec<&CaravanMember>, Vec<&CaravanMember>)> = None;
        let mut swap_phase: Option<(Swap, f64, f64)> = None;
        let (road_riders, road_walkers) = match self.swap {
            Some(sw) if !era_list.is_empty() => {
                let ((rf, wf), (rt, wt)) = (split(of_era(sw.from)), split(of_era(sw.to)));
                let (nr, nw) = (rf.len().max(rt.len()), wf.len().max(wt.len()));
                let t = frame_s - sw.at - SWAP_LEAD;
                let switched = |k: usize| t >= strike_at(sw.at, k) + 0.08;
                let mut last = 0.0f64;
                for k in 0..nr + nw {
                    let s0 = strike_at(sw.at, k);
                    last = last.max(s0);
                    let age = t - s0;
                    if (0.0..0.4).contains(&age) {
                        strikes.push((k, age as f32));
                        // each strike heard as it hits (one of three, by turns)
                        if self.zapped.0 != sw.at.to_bits() {
                            self.zapped = (sw.at.to_bits(), Vec::new());
                        }
                        if !self.zapped.1.contains(&k) {
                            self.zapped.1.push(k);
                            crate::window::ask_later(ui.ctx(), Ask::Play(format!("holo_zap_{}.wav", k % 3 + 1)));
                        }
                    }
                }
                let done = last + 0.6;
                ui.ctx().request_repaint();
                fn pick<'a>(on: bool, old: Option<&&'a CaravanMember>, new: Option<&&'a CaravanMember>) -> Option<&'a CaravanMember> {
                    if on { new.copied() } else { old.copied() }
                }
                let riders: Vec<&CaravanMember> = (0..nr).filter_map(|i| pick(switched(i), rf.get(i), rt.get(i))).collect();
                let walkers: Vec<&CaravanMember> = (0..nw).filter_map(|j| pick(switched(nr + j), wf.get(j), wt.get(j))).collect();
                rider_here = (0..nr).map(|i| pick(switched(i), rf.get(i), rt.get(i)).is_some()).collect();
                walker_here = (0..nw).map(|j| pick(switched(nr + j), wf.get(j), wt.get(j)).is_some()).collect();
                swap_sets = Some((rf, wf, rt, wt));
                swap_phase = Some((sw, t, done));
                if t > done + SWAP_BACK && held_swap == u32::MAX {
                    // over: the new season's caravan, kept at the zoom it ended on (whole)
                    let z = self.swap_zoom.unwrap_or(sw.zoom_before);
                    self.era = sw.to;
                    self.swap = None;
                    self.zoom = Some(z);
                    self.shown_zoom = Some(z);
                }
                (riders, walkers)
            }
            _ => split(of_era(era_now)),
        };
        // the first look after a start: you picked and zoomed in on (not kept as the zoom wanted)
        if self.focus == 0 && FOCUS_ON_START.load(std::sync::atomic::Ordering::Relaxed) && members.iter().any(|m| m.id == me) {
            self.focus = 1;
            self.picked = me;
        }
        let zoom = self.shown_zoom.unwrap_or(zoom);
        let focus_wait = self.focus == 1;
        let focus_apply = self.focus_to.take();
        let mut focus_found: Option<egui::Vec2> = None;
        let mut title = caravan.map_or("Loot Caravan".to_string(), |c| format!("Loot Caravan - {}", c.guild));
        // a past season's caravan on the road
        let on_road = self.swap.map_or(era_now, |s| s.to);
        if let Some(e) = era_list.get(on_road).filter(|_| on_road > 0) {
            title = format!("{title} · {}", e.title);
        }
        let offline = caravan.is_some() && (guild.caravan_offline || !online);
        let refresh = std::cell::Cell::new(false);
        let toggle_custom = std::cell::Cell::new(false);
        // mockup: open from the start (the pictures show it)
        if CUSTOMIZE_MOCKUP.load(std::sync::atomic::Ordering::Relaxed) && !self.custom_seen {
            self.custom_seen = true;
            self.custom_open = true;
        }
        let custom_open = self.custom_open;
        // mockup: the past seasons' hologram (pictures: open from the start)
        let holo_on = HOLO_MOCKUP.load(std::sync::atomic::Ordering::Relaxed);
        let held = HOLO_PREVIEW.load(std::sync::atomic::Ordering::Relaxed);
        if holo_on && held != u32::MAX && self.holo.is_none() {
            self.holo = Some(holo::Holo::picture(held as f32 / 1000.0, HOLO_SEASON.load(std::sync::atomic::Ordering::Relaxed)));
        }
        let mut holo = if holo_on { self.holo.take() } else { None };
        // opened: the view zooms out (and back on closing), see `holo_out` below
        let holo_out = std::cell::Cell::new(None::<f64>);
        // the season changing: the zoom it ends on (the new caravan whole)
        let swap_keep = std::cell::Cell::new(None::<f64>);
        // back where it was: once closed and the zoom settled, the view is the user's again
        if self.holo.is_none() && self.holo_zoom.is_none() && self.shown_zoom == self.zoom {
            self.holo_back = None;
        }
        let holo_back = self.holo_back;
        let mut back_now: Option<(f32, f32)> = None;
        let holo_now = ui.input(|i| i.time);
        let mut sat_click: Option<egui::Vec2> = None;
        let mut brought: Option<usize> = None;
        let mut sat_screen: Option<(Pos2, f32)> = None;
        let mut picked = self.picked;
        let mut new_zoom = None;
        let own_colour = c.app.profile.balloon;
        let own_tether = c.app.profile.tether;
        let own_paint = c.app.profile.paint;
        let own_wheels = c.app.profile.wheels;
        let mut palette_at: Option<egui::Pos2> = None;
        let mut paint_at: Option<egui::Pos2> = None;
        let mut vote_at: Option<egui::Pos2> = None;
        let (road_was, anchor) = (self.road, self.zoom_anchor);
        let mut road_now = None;
        let mut anchor_set: Option<egui::Vec2> = None;
        let icons = &mut *c.icons;
        let mut open_item = None;
        let now = c.now;
        widgets::section(
            ui,
            &p,
            body,
            &title,
            fixed::GOLD,
            |ui, head| {
                let painter = ui.painter();
                let f = text(18.0);
                let tx =
                    head.left() + 10.0 - 1.0 + 8.0 + 8.0 + jtext::width(painter, &title.to_uppercase(), &crate::theme::head(17.0)) + 12.0;
                let hint = jtext::draw(
                    painter,
                    pos2(tx, head.center().y + 1.0),
                    Align2::LEFT_CENTER,
                    "Ctrl + mouse wheel zooms",
                    &f,
                    fixed::MUTED,
                );
                if offline {
                    jtext::draw(
                        painter,
                        pos2(hint.right() + 16.0, head.center().y + 1.0),
                        Align2::LEFT_CENTER,
                        "Server offline: showing the last known caravan",
                        &f,
                        Color32::from_rgb(0xE0, 0x6A, 0x4A),
                    );
                }
                let w = jtext::width(painter, "Refresh", &widgets::small()) + 40.0;
                let r = Rect::from_min_size(pos2(head.right() - 5.0 - w, head.top()), vec2(w, head.height()));
                // mockup: the customization's gear
                if CUSTOMIZE_MOCKUP.load(std::sync::atomic::Ordering::Relaxed) {
                    let gr = Rect::from_min_size(pos2(r.left() - 8.0 - head.height(), head.top()), vec2(head.height(), head.height()));
                    let resp = ui
                        .interact(gr, ui.scope_id().with("caravan-customize"), Sense::click())
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("Customize the caravan");
                    painter.rect(
                        gr,
                        0.0,
                        if resp.hovered() || custom_open { p.sand } else { p.header },
                        Stroke::new(1.5, Color32::BLACK),
                        StrokeKind::Inside,
                    );
                    gear(painter, gr.center(), gr.height() * 0.32, if custom_open { p.gold } else { p.ink });
                    if resp.clicked() {
                        toggle_custom.set(true);
                    }
                }
                painter.rect(r, 0.0, p.header, Stroke::new(1.5, Color32::BLACK), StrokeKind::Inside);
                jtext::draw(painter, r.center(), Align2::CENTER_CENTER, "Refresh", &widgets::small(), p.ink);
                if ui.interact(r, ui.scope_id().with("caravan-refresh"), Sense::click()).clicked() {
                    refresh.set(true);
                }
            },
            |ui, r| {
                let f = text(18.0);
                let mut outer = ui.new_child(egui::UiBuilder::new().max_rect(r));
                egui::ScrollArea::vertical().id_salt("caravan-page").show(&mut outer, |ui| {
                    let top = ui.cursor().min;
                    let painter = ui.painter().clone();
                    let x = top.x + 12.0;
                    let w = r.width() - 24.0 - 8.0;
                    let mut y = top.y + 12.0;
                    let (riders, walkers) = (road_riders.clone(), road_walkers.clone());
                    let scene = Scene {
                        data,
                        animal: caravan.map_or(0, |c| c.animal.clamp(0, 3) as usize),
                        weights,
                        riders,
                        walkers,
                        phase: phase(ui),
                        picked,
                        me,
                        own_balloon: own_colour,
                        own_tether,
                        own_paint,
                        own_wheels,
                        gold: p.gold,
                        gold_hover: p.gold_hover,
                        small: false,
                    };
                    let view_w = w - 4.0;
                    let has = !scene.riders.is_empty() || !scene.walkers.is_empty();
                    // as big as the page (it follows the window), never lower than the road needs; the status line
                    // and the member's card below it, the mouse wheel scrolls down to them; the scene's sky grows.
                    // Dragged with the mouse up to its edges, the road at the bottom first
                    let vp_h = (r.height() - 12.0 - 4.0 - 12.0).max(HEIGHT + 18.0);
                    let fit_h = vp_h - 18.0 - GROUND_ROOM - SKY_ROOM;
                    let mut f_scale = if has { scene.fit(&painter, view_w, fit_h) * zoom as f32 } else { 1.0 };
                    // the season changing: out to both caravans whole (the road at the bottom), back after
                    let mut swap_view: Option<(f32, f32, f32)> = None;
                    if let (Some((sw, t, done)), Some((rf, wf, rt, wt))) = (swap_phase, &swap_sets)
                        && has
                    {
                        let dims = |r: &Vec<&CaravanMember>, w: &Vec<&CaravanMember>| {
                            let s = Scene { riders: r.clone(), walkers: w.clone(), ..scene };
                            (s.content_width(&painter), s.content_height(), s.fit(&painter, view_w, fit_h))
                        };
                        let ((cw0, ch0, _), (cw1, ch1, fit1)) = (dims(rf, wf), dims(rt, wt));
                        let (cw, ch) = (cw0.max(cw1), ch0.max(ch1));
                        let over = ((view_w - 60.0) / (2.0 * PAD + cw)).min((vp_h - GROUND_ROOM - 34.0 - 30.0) / ch).max(0.05);
                        // after: the new caravan whole, kept (the zoom it ends on stays)
                        let over1 = ((view_w - 60.0) / (2.0 * PAD + cw1)).min((vp_h - GROUND_ROOM - 34.0 - 30.0) / ch1).max(0.05);
                        swap_keep.set(Some(f64::from(over1 / fit1.max(1e-4))));
                        let ease = |x: f64| {
                            let x = x.clamp(0.0, 1.0) as f32;
                            x * x * (3.0 - 2.0 * x)
                        };
                        // (the scale, how far out: 0 where it began, 1 at both whole; then onto the new one alone)
                        let (f, out, cw) = if t < 0.0 {
                            let e = ease((t + SWAP_LEAD) / SWAP_LEAD);
                            (sw.f_start + (over - sw.f_start) * e, e, cw)
                        } else if t <= done {
                            (over, 1.0, cw)
                        } else {
                            let e = ease((t - done) / SWAP_BACK);
                            (over + (over1 - over) * e, 1.0, cw + (cw1 - cw) * e)
                        };
                        f_scale = f;
                        swap_view = Some((cw, out, 0.0));
                    }
                    // the sky as high as the loads, and the satellite above them
                    let tallest = if SHOW_SATELLITE.load(std::sync::atomic::Ordering::Relaxed) {
                        scene.content_height().max(SATELLITE_HEIGHT + 60.0)
                    } else {
                        scene.content_height()
                    };
                    let scene_h = if has { HEIGHT.max((tallest * f_scale).ceil() + 34.0 + 20.0 + SKY_ROOM) } else { HEIGHT };
                    // (while the season changes: as wide as the caravan shown whole, so the scene fills the view)
                    let drawn_w =
                        swap_view.map_or_else(|| scene.content_width(&painter), |v| v.0.max(scene.content_width(&painter))) * f_scale;
                    let content_w = if has { 400f32.max(STREET + drawn_w.ceil() + STREET) } else { 400.0 };
                    let scene_h = scene_h.max(vp_h - 18.0 - GROUND_ROOM);
                    let frame = Rect::from_min_size(pos2(x, y), vec2(w, vp_h + 4.0));
                    painter.rect_stroke(frame, 0.0, Stroke::new(2.0, p.line), StrokeKind::Inside);
                    let vp = Rect::from_min_size(frame.min + vec2(2.0, 2.0), vec2(view_w, vp_h));
                    let mut road = ui.new_child(egui::UiBuilder::new().max_rect(vp));
                    let mut hits = Hits::default();
                    // where the caravan starts across the scene: after the street, or in the middle while it is narrower
                    let start_x = {
                        let (sw, drawn) = (content_w.max(view_w), drawn_w);
                        if drawn + 2.0 * STREET > sw { STREET } else { (sw - drawn) / 2.0 }
                    };
                    // a tour pointing at the satellite: the view up to it
                    let look_up = has
                        && holo.is_none()
                        && SHOW_SATELLITE.load(std::sync::atomic::Ordering::Relaxed)
                        && HOLO_MOCKUP.load(std::sync::atomic::Ordering::Relaxed)
                        && crate::guide::scroll_asked(ui.ctx(), "caravan.satellite");
                    // the scene as wide as the view is moved to (gliding to the satellite or out to a whole caravan, it
                    // may go past the caravan's end): the country drawn on there too
                    let reach = std::cell::Cell::new(0.0f32);
                    let reach_to = |v: egui::Vec2| {
                        reach.set(reach.get().max(v.x + view_w));
                        v
                    };
                    let mut area = egui::ScrollArea::both()
                        .id_salt("caravan-road")
                        .scroll_source(egui::scroll_area::ScrollSource {
                            scroll_bar: true,
                            drag: egui::scroll_area::DragScroll::Always,
                            mouse_wheel: false,
                        })
                        .stick_to_bottom(anchor.is_none() && holo.is_none() && holo_back.is_none() && !look_up);
                    // zooming: the point under the pointer stays there. Across the scene scales from where the caravan
                    // starts; up and down from the road's line (what is under it does not scale)
                    if let (Some((off, content, s0, start0)), Some(m)) = (road_was, anchor)
                        && has
                        && (f_scale - s0).abs() > 1e-5
                    {
                        let k = f_scale / s0;
                        let x = start_x + (off.x + m.x - start0) * k - m.x;
                        let below = 34.0 + GROUND_ROOM;
                        let above_road = (content.y - below) - (off.y + m.y);
                        let y = scene_h - 34.0 - above_road * k - m.y;
                        area = area.scroll_offset(reach_to(vec2(x.max(0.0), y.max(0.0))));
                    }
                    // mockup: the view follows the satellite coming down, to the bottom middle of the view
                    // where the view was before the click, at the scale shown now
                    let back_off = holo_back
                        .map(|(bx, by)| vec2(start_x + (bx - PAD) * f_scale - view_w / 2.0, scene_h - 34.0 - by * f_scale - vp_h / 2.0));
                    if let (Some((cw, out, _)), Some((sw, ..))) = (swap_view, swap_phase) {
                        // the caravans whole in the middle, the road at the bottom (from where it was); never past the
                        // scene's ends
                        let whole = vec2(start_x + cw / 2.0 * f_scale - view_w / 2.0, scene_h + GROUND_ROOM - vp_h);
                        let o = sw.off_start + (whole - sw.off_start) * out;
                        let most = vec2((content_w.max(view_w) - view_w).max(0.0), (scene_h + GROUND_ROOM - vp_h).max(0.0));
                        area = area.scroll_offset(reach_to(vec2(o.x.clamp(0.0, most.x), o.y.clamp(0.0, most.y))));
                    } else if look_up {
                        let (sx, sh) = satellite_spot(0.0, scene.content_width(&painter), scene.content_height());
                        let on = vec2(start_x + (sx - PAD) * f_scale, scene_h - 34.0 - sh * f_scale);
                        let o = on - vec2(view_w / 2.0, vp_h * 0.4);
                        area = area.scroll_offset(reach_to(vec2(o.x.max(0.0), o.y.max(0.0))));
                    } else if let Some(h) = holo.as_ref()
                        && has
                    {
                        let g = h.glide(holo_now);
                        let (sx, sh) = satellite_spot(g, scene.content_width(&painter), scene.content_height());
                        // the zoom out: as far as the whole caravan across the view (none if it is already)
                        let fit = (view_w - 40.0) / (2.0 * PAD + scene.content_width(&painter));
                        holo_out.set(Some(zoom * f64::from((fit / f_scale).min(1.0))));
                        // across: from where it was clicked to the middle; up and down: down to the road at the
                        // bottom (unless that leaves the satellite too high: then it at a bit over half way)
                        let on = vec2(start_x + (sx - PAD) * f_scale, scene_h - 34.0 - sh * f_scale);
                        let from = h.clicked_at().unwrap_or(vec2(view_w / 2.0, on.y));
                        let x = on.x - (from.x + (view_w / 2.0 - from.x) * g);
                        let bottom = (scene_h + GROUND_ROOM - vp_h).min(on.y - vp_h * 0.55);
                        let y = (on.y - from.y) + (bottom - (on.y - from.y)) * g;
                        let follow = vec2(x, y);
                        // closing: back to where it was as the satellite flies off
                        let o = match back_off {
                            Some(b) if !h.following() => b + (follow - b) * g,
                            _ => follow,
                        };
                        area = area.scroll_offset(reach_to(vec2(o.x.max(0.0), o.y.max(0.0))));
                    } else if let Some(b) = back_off.filter(|_| swap_phase.is_none()) {
                        area = area.scroll_offset(reach_to(vec2(b.x.max(0.0), b.y.max(0.0))));
                    }
                    // the click: the scene's point in the middle of the view (as last frame), to come back to
                    if let Some((off, content, s0, start0)) = road_was
                        && s0 > 0.0
                    {
                        let c = off + vec2(view_w, vp_h) / 2.0;
                        back_now = Some((PAD + (c.x - start0) / s0, (content.y - GROUND_ROOM - 34.0 - c.y) / s0));
                    }
                    // the first look: your wagon (and balloon) in the middle
                    if let Some(o) = focus_apply {
                        area = area.scroll_offset(reach_to(o));
                    }
                    let out = area.show(&mut road, |ui| {
                        let sw = content_w.max(view_w).max(reach.get().ceil());
                        let (all, _) = ui.allocate_exact_size(vec2(sw, scene_h + GROUND_ROOM), Sense::hover());
                        // how far along the way (the road's pixels at scale 1: zoomed, it all goes as fast as the wheels)
                        let dist = (scene.phase * 2.0) as f32;
                        let sr = Rect::from_min_size(all.min, vec2(sw, scene_h));
                        // (dragged past its ends, the scene springing back: the country goes on there too)
                        let clip = ui.clip_rect();
                        let wide = Rect::from_x_y_ranges(
                            sr.left().min(clip.left())..=sr.right().max(clip.right()),
                            sr.top().min(clip.top())..=sr.bottom(),
                        );
                        let p2 = ui.painter().with_clip_rect(wide.intersect(clip));
                        let extra = scene_h - HEIGHT;
                        // the light of the hour (the plain night unless the surroundings are on)
                        let light = crate::scenery::light(now);
                        p2.rect_filled(wide, 0.0, light.sky);
                        // the country, the road and the ground under it zoomed with the caravan: drawn at scale 1, then
                        // scaled about where the caravan starts on the road's line
                        let k = if has { f_scale } else { 1.0 };
                        let gy = sr.top() + scene_h - 34.0;
                        let anchor = pos2(sr.left() + start_x, gy);
                        // (one stretch of country reaching well past both ends: dragged past them, it goes on there as
                        // the view springs back)
                        const BEYOND: f32 = 3000.0;
                        let left = anchor.x - start_x / k - BEYOND;
                        let land = Rect::from_min_size(pos2(left, gy - (HEIGHT - 34.0)), vec2(sw / k + 2.0 * BEYOND, HEIGHT));
                        // ground under the road: a kerb, a pavement, a verge with bushes rolling by, down to the bottom
                        let under = Rect::from_min_size(
                            pos2(left, gy + 34.0),
                            vec2(land.width(), ((all.bottom().max(clip.bottom()) - gy) / k - 34.0).max(GROUND_ROOM)),
                        );
                        let all_wide = Rect::from_x_y_ranges(wide.x_range(), all.top().min(clip.top())..=all.bottom().max(clip.bottom()));
                        scaled(&ui.painter().with_clip_rect(all_wide.intersect(clip)), k, anchor, |p| {
                            p.rect_filled(under, 0.0, GROUND);
                            under_road(p, under, dist, light.night);
                        });
                        scaled(&p2, k, anchor, |p| {
                            crate::guild::backdrop_lit(p, land, scene.phase, dist, 1.0, false, light.sky, light.night, |p| {
                                if crate::scenery::on() {
                                    crate::scenery::sun(p, land.shrink2(vec2(BEYOND, 0.0)), &light);
                                    crate::scenery::clouds(p, land, dist, &light);
                                }
                            });
                        });
                        if !has {
                            return;
                        }
                        let ground = HEIGHT - 34.0;
                        let t = T { o: sr.min + vec2(0.0, extra), start: start_x, ground, f: f_scale, gy: sr.min.y + extra + ground };
                        // the stars and the moon at places of their own in the scene: zooming moves them with it
                        sky(&p2, &t, ground, scene.content_width(&p2), scene.phase, light.night);
                        // the country passing by behind, in front of the stars
                        if crate::scenery::on() {
                            scaled(&p2, k, anchor, |p| crate::scenery::back(p, land, dist, &light));
                        }
                        // the satellite: a place of its own in the scene (three quarters along the caravan, high above
                        // the road), zoomed and dragged with it
                        if SHOW_SATELLITE.load(std::sync::atomic::Ordering::Relaxed) {
                            let g = holo.as_ref().map_or(0.0, |h| h.glide(holo_now));
                            let (sx, sh) = satellite_spot(g, scene.content_width(&p2), scene.content_height());
                            let at = t.p(sx, ground - sh);
                            // coming down for the hologram: drawn over its veil
                            if holo.is_none() {
                                satellite(&p2, at, 3.0 * t.f, scene.phase);
                            } else {
                                sat_screen = Some((at, {
                                    // a bit bigger as it comes down (not past 4.5 px a unit zoomed in)
                                    let u0 = 3.0 * t.f;
                                    u0 + ((u0 * 1.8).min(u0.max(4.5)) - u0) * g
                                }));
                            }
                            let sr = Rect::from_center_size(at - vec2(0.0, 3.0 * 3.0 * t.f), vec2(56.0, 30.0) * 3.0 * t.f);
                            hits.satellite = Some(sr);
                            if holo.is_none() {
                                crate::guide::mark(ui, "caravan.satellite", sr);
                            }
                        }
                        let mut xx = PAD;
                        scene.paint_ox(&p2, &t, xx, ground);
                        hits.animal = Some(t.r(xx - 10.0, ground - 126.0, OX_W + 10.0, 126.0));
                        xx += OX_W;
                        let plate_w =
                            scene.riders.iter().map(|m| jtext::width(&p2, &scene.plate(m), &text(19.0)) + 10.0).fold(0.0, f32::max);
                        // the bars between the wagons first: behind the steps and chests over them
                        let mut bx = xx;
                        for i in 0..scene.riders.len() {
                            let bar = if i == 0 { BAR } else { STEP_W + BAR };
                            p2.rect_filled(t.r(bx, ground - 40.0, bar, 4.0), 0.0, INK);
                            bx += bar + WAGON_W;
                        }
                        for i in 0..scene.riders.len() {
                            let m = &scene.riders[i];
                            xx += if i == 0 { BAR } else { STEP_W + BAR };
                            scene.wagon(ui, icons, &p2, &t, m, i, xx, ground, plate_w, &mut hits);
                            xx += WAGON_W;
                        }
                        if !scene.walkers.is_empty() {
                            xx += 46.0;
                        }
                        let mut walker_x: Vec<f32> = Vec::new();
                        for (i, m) in scene.walkers.iter().enumerate() {
                            let slot = scene.walker_width(&p2, m);
                            walker_x.push(xx + slot / 2.0);
                            scene.walker(ui, icons, &p2, &t, m, i, xx, slot, ground, &mut hits);
                            xx += slot;
                        }
                        // the bushes in front, passing by
                        if crate::scenery::on() {
                            scaled(&p2, k, anchor, |p| crate::scenery::front(p, land, dist, &light));
                        }
                        // the lightning from the satellite (up in its place) into each wagon in turn, then the walkers
                        if !strikes.is_empty() {
                            let (sx, sh) = satellite_spot(0.0, scene.content_width(&p2), scene.content_height());
                            let from = t.p(sx, ground - sh);
                            let nr = rider_here.len();
                            let riders_drawn = scene.riders.len() as f32;
                            for (k, age) in &strikes {
                                // where that place is (someone there or not): a wagon's bed, a walker's middle
                                let (x, y) = if *k < nr {
                                    let i = rider_here[..*k].iter().filter(|h| **h).count() as f32;
                                    (PAD + OX_W + BAR + i * (WAGON_W + STEP_W + BAR) + WAGON_W / 2.0, ground - 70.0)
                                } else {
                                    let j = walker_here[..(*k - nr).min(walker_here.len())].iter().filter(|h| **h).count();
                                    let first = PAD + OX_W + riders_drawn * (BAR + WAGON_W + STEP_W) + 46.0;
                                    let x = walker_x.get(j).copied().unwrap_or_else(|| walker_x.last().map_or(first + 40.0, |l| l + 80.0));
                                    (x, ground - 30.0)
                                };
                                let to = t.p(x, y);
                                let seed = (holo_now * 18.0) as i64 * 31 + *k as i64;
                                lightning(&p2, from, to, seed, *age, t.f);
                                if *age < 0.1 {
                                    p2.rect_filled(sr, 0.0, Color32::from_white_alpha(((0.1 - age) * 300.0) as u8));
                                }
                            }
                        }
                        // clicks and tips: a pile item first, then a member
                        let resp = ui.interact(sr, ui.scope_id().with("caravan-scene"), Sense::click());
                        if let Some(pos) = resp.hover_pos() {
                            let zd = ui.input(|i| if i.modifiers.ctrl || i.modifiers.command { i.zoom_delta() } else { 1.0 });
                            if (zd - 1.0).abs() > 1e-3 {
                                new_zoom = Some((wanted * f64::from(zd)).clamp(MIN_ZOOM, MAX_ZOOM));
                                anchor_set = Some(pos - vp.min);
                            }
                            if holo_on && holo.is_none() && hits.satellite.is_some_and(|r| r.contains(pos)) {
                                // mockup: the satellite, down to open the past seasons
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                if resp.clone().on_hover_text("Click: the past seasons' caravans").clicked() {
                                    let c = hits.satellite.map_or(pos, |r| r.center() + vec2(0.0, 3.0 * 3.0 * f_scale));
                                    sat_click = Some(c - vp.min);
                                }
                            } else if let Some((_, id, pts, mine)) = hits.items.iter().find(|h| h.0.contains(pos)) {
                                let name =
                                    data.items.item(*id).filter(|i| !i.name.is_empty()).map_or(format!("Item {id}"), |i| i.name.clone());
                                // its tip only: the wagon and the balloon are what is clicked
                                let _ = mine;
                                let tip = format!("{name}  ·  {} pts", lg_app::guild::format(*pts));
                                resp.clone().on_hover_text(tip);
                            } else if hits.balloons.iter().any(|h| h.1 == me && h.0.contains(pos)) {
                                // your own balloon: click for its colours
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                if resp.clone().on_hover_text("Click: pick your balloon's colour").clicked() {
                                    palette_at = Some(pos);
                                }
                            } else if hits.animal.is_some_and(|r| r.contains(pos)) {
                                // the draft animal: click to vote for the next one
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                if resp.clone().on_hover_text("Click: vote for the animal to pull the caravan next").clicked() {
                                    vote_at = Some(pos);
                                }
                            } else if hits.members.iter().any(|h| h.1 == me && h.0.contains(pos)) {
                                // your own wagon: click for its paint (and its card below)
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                if resp.clone().on_hover_text("Click: your wagon's paint and wheels").clicked() {
                                    picked = me;
                                    paint_at = Some(pos);
                                }
                            } else if let Some((_, id)) = hits.members.iter().find(|h| h.0.contains(pos))
                                && let Some(m) = members.iter().find(|m| m.id == *id)
                            {
                                let cls = m.character.as_ref().map_or(String::new(), |c| format!(" ({})", c.class_name));
                                let n = if m.total == 1 { "item" } else { "items" };
                                let tip = format!("{}{cls}: {} points, {} {n}", m.ign, lg_app::guild::whole(scores[&m.id]), m.total);
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                if resp.clone().on_hover_text(tip).clicked() {
                                    picked = m.id;
                                }
                            } else {
                                // the scene itself: dragged around
                                let held = ui.input(|i| i.pointer.primary_down());
                                ui.ctx().set_cursor_icon(if held { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
                            }
                        }
                    });
                    road_now = Some((out.state.clamped_offset(), out.content_size, f_scale, start_x));
                    // mockup: the satellite clicked comes down and opens the past seasons over the caravan
                    if let Some(from) = sat_click {
                        holo = Some(holo::Holo::open(holo_now, from, era_now));
                        crate::window::ask_later(ui.ctx(), Ask::Play("holo_open.wav".into()));
                    }
                    if let Some(h) = holo.as_mut()
                        && let Some((at, u)) = sat_screen
                        && !h.show(ui, icons, data, weights, era_list, era_now, vp, p.gold, scene.phase, at, u, me)
                    {
                        holo = None;
                    }
                    if let Some(k) = holo.as_mut().and_then(|h| h.take_brought()) {
                        // (the strikes below begin once it has folded away)
                        brought = Some(k);
                    }
                    if holo.as_ref().is_some_and(|h| h.closed(holo_now)) {
                        holo = None;
                    }
                    HOLO_READY.store(
                        !era_list.is_empty() && holo.as_ref().is_some_and(|h| h.ready(holo_now)),
                        std::sync::atomic::Ordering::Relaxed,
                    );
                    // the first look: where your wagon and balloon are, as an offset putting them in the middle
                    if focus_wait {
                        let mine = hits
                            .members
                            .iter()
                            .chain(&hits.balloons)
                            .filter(|(_, id)| *id == me)
                            .map(|(r, _)| *r)
                            .reduce(|a, b| a.union(b));
                        if let Some(target) = mine {
                            let o = out.state.clamped_offset() + (target.center() - out.inner_rect.center());
                            focus_found = Some(vec2(o.x.max(0.0), o.y.max(0.0)));
                        }
                    }

                    y = frame.bottom() + 8.0;
                    // the status line
                    let status = match caravan {
                        None => message.clone(),
                        Some(cv) => {
                            let found: i64 = cv.members.iter().map(|m| m.total).sum();
                            let mine: i64 = cv.members.iter().filter(|m| m.id == me).map(|m| m.total).sum();
                            format!(
                                "{} items  ·  you: {}  ·  click a member for details",
                                crate::profile::num(found),
                                crate::profile::num(mine)
                            )
                        }
                    };
                    let fh = jtext::height(&painter, &f);
                    jtext::draw(&painter, pos2(x, y), Align2::LEFT_TOP, &status, &f, fixed::MUTED);
                    y += fh + 12.0;
                    // the picked member: their card and their best finds, side by side
                    if let Some(m) = members.iter().find(|m| m.id == picked) {
                        let cw = (w - 16.0) / 2.0;
                        let place = members.iter().position(|x| x.id == m.id).map_or(0, |i| i + 1);
                        // both as tall as the taller one: the card, or the best finds (up to four)
                        let shown = m.items.len().min(4) as f32;
                        let finds_h = 14.0
                            + jtext::height(&painter, &crate::theme::head(30.0))
                            + 4.0
                            + if shown == 0.0 { fh } else { shown * (36.0 + fh + 6.0) - 6.0 }
                            + 14.0;
                        let h = self_card_height(&painter).max(finds_h);
                        let left = Rect::from_min_size(pos2(x, y), vec2(cw, h));
                        let right = Rect::from_min_size(pos2(x + cw + 16.0, y), vec2(cw, h));
                        for r in [left, right] {
                            painter.rect_filled(r, 0.0, p.paper);
                            painter.rect_stroke(r, 0.0, Stroke::new(1.0, p.line), StrokeKind::Inside);
                            painter.rect_stroke(r.shrink(1.0), 0.0, Stroke::new(1.0, p.line), StrokeKind::Inside);
                        }
                        // the card
                        let (cx, mut cy) = (left.left() + 18.0, left.top() + 14.0);
                        let small = text(16.0);
                        let n = if m.total == 1 { "ITEM" } else { "ITEMS" };
                        let wh = if m.total >= WALK_BELOW { format!("WAGON #{place}") } else { "ON FOOT".into() };
                        jtext::draw(
                            &painter,
                            pos2(cx, cy),
                            Align2::LEFT_TOP,
                            &format!("{wh}  ·  {} {n}  ·  ALL TIME", crate::profile::num(m.total)),
                            &small,
                            fixed::MUTED,
                        );
                        cy += jtext::height(&painter, &small);
                        let big = crate::theme::head(44.0);
                        jtext::draw(&painter, pos2(cx, cy), Align2::LEFT_TOP, &m.ign, &big, p.gold);
                        cy += jtext::height(&painter, &big);
                        let h30 = crate::theme::head(30.0);
                        let pr = jtext::draw(
                            &painter,
                            pos2(cx, cy),
                            Align2::LEFT_TOP,
                            &format!("{} points", lg_app::guild::whole(scores[&m.id])),
                            &h30,
                            p.ink,
                        );
                        widgets::tip(ui, pr, "caravan-points", "The points of all items found");
                        cy += jtext::height(&painter, &h30);
                        let played = m.character.as_ref().map_or("Most played: unknown".to_string(), |ch| {
                            format!("Most played: {}  ·  {} fame", ch.class_name, crate::profile::num(ch.fame))
                        });
                        jtext::draw(&painter, pos2(cx, cy), Align2::LEFT_TOP, &played, &f, p.ink);
                        cy += fh;
                        let last =
                            m.last_drop.as_ref().map_or("No drops yet".to_string(), |t| format!("Last drop {}", ago(&app.zone, now, t)));
                        jtext::draw(&painter, pos2(cx, cy), Align2::LEFT_TOP, &last, &f, fixed::MUTED);
                        cy += fh + 10.0;
                        let mut bx = cx;
                        let mut any = false;
                        for bag in BAG_ORDER {
                            let Some((_, n)) = m.by_bag.iter().find(|(b, n)| b == bag && *n > 0) else { continue };
                            any = true;
                            let ir = Rect::from_min_size(pos2(bx, cy + 2.0), vec2(28.0, 28.0));
                            if let Some(tex) = crate::profile::bag_id(bag).and_then(|id| icons.object(ui.ctx(), data, id, 28)) {
                                painter.image(tex.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                            }
                            let tr = jtext::draw(
                                &painter,
                                pos2(ir.right() + 4.0, ir.center().y),
                                Align2::LEFT_CENTER,
                                &crate::profile::num(*n),
                                &h30,
                                p.ink,
                            );
                            let what = if *n == 1 { "item" } else { "items" };
                            widgets::tip(ui, ir.union(tr), ("caravan-bag", bag), &format!("{n} {what} from {} bags", bag.to_lowercase()));
                            bx = tr.right() + 18.0;
                        }
                        if !any {
                            jtext::draw(&painter, pos2(cx, cy), Align2::LEFT_TOP, "No items yet.", &f, fixed::MUTED);
                        }
                        // the best finds: the most points, newest first among equals
                        let (fx, mut fy) = (right.left() + 18.0, right.top() + 14.0);
                        jtext::draw(&painter, pos2(fx, fy), Align2::LEFT_TOP, "Best finds", &h30, p.gold);
                        fy += jtext::height(&painter, &h30) + 4.0;
                        let mut best: Vec<&CaravanItem> = m.items.iter().collect();
                        best.sort_by(|a, b| points(data, weights, b).total_cmp(&points(data, weights, a)));
                        if best.is_empty() {
                            jtext::draw(&painter, pos2(fx, fy), Align2::LEFT_TOP, "Nothing found yet.", &f, fixed::MUTED);
                        }
                        let mine = m.id == me;
                        for (k, it) in best.iter().take(4).enumerate() {
                            let ir = Rect::from_min_size(pos2(fx, fy), vec2(36.0, 36.0));
                            if let Some(tex) = icons.object(ui.ctx(), data, it.item_id, 36) {
                                painter.image(tex.id(), ir, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                            }
                            let name = data
                                .items
                                .item(it.item_id)
                                .filter(|i| !i.name.is_empty())
                                .map_or(format!("Item {}", it.item_id), |i| i.name.clone());
                            let nr = jtext::draw(&painter, pos2(ir.right() + 12.0, ir.center().y), Align2::LEFT_CENTER, &name, &f, p.ink);
                            fy += 36.0;
                            let pts = format!("{} pts", lg_app::guild::format(points(data, weights, it)));
                            let place = if it.r#where.trim().is_empty() { String::new() } else { format!("  ·  {}", it.r#where) };
                            let pr = jtext::draw(&painter, pos2(fx + 48.0, fy), Align2::LEFT_TOP, &pts, &f, fixed::MUTED);
                            let rest = format!("  ·  {} bag{place}  ·  {}", it.bag, ago(&app.zone, now, &it.time));
                            let rr = jtext::draw(&painter, pos2(pr.right(), fy), Align2::LEFT_TOP, &rest, &f, fixed::MUTED);
                            let tip: String = lg_app::guild::breakdown(data, it.item_id, &it.r#where, it.enchants)
                                .iter()
                                .map(|(k, v)| format!("{k}  {v}"))
                                .collect::<Vec<_>>()
                                .join("\n");
                            widgets::tip(ui, pr, ("best-pts", k), &tip);
                            if mine {
                                // click: the item in Inventory
                                let zone = ir.union(nr).union(rr);
                                let resp = ui.interact(zone, ui.scope_id().with(("best", k)), Sense::click());
                                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                    open_item = Some(it.item_id);
                                }
                            }
                            fy += fh + 6.0;
                        }
                        y += h;
                    }
                    ui.allocate_exact_size(vec2(w, y + 12.0 - top.y), Sense::hover());
                });
            },
        );
        self.picked = picked;
        self.holo = holo;
        if let Some(z) = swap_keep.get() {
            self.swap_zoom = Some(z);
        }
        if let Some(k) = brought {
            // the view and zoom from before the hologram come back after the change (not as it closes)
            let zoom_before = self.holo_zoom.take().unwrap_or(wanted);
            self.holo_back = None;
            let (f_start, off_start) = self.road.map_or((1.0, egui::Vec2::ZERO), |r| (r.2, r.0));
            let from = self.swap.map_or(self.era, |s| s.to);
            self.swap = Some(Swap { from, to: k, at: frame_s, zoom_before, f_start, off_start });
        }
        // just clicked: where the view was, and (once known) the zoom out
        if self.holo.is_some() && self.holo_back.is_none() && self.swap.is_none() {
            self.holo_back = back_now;
        }
        if self.holo.as_ref().is_some_and(|h| h.following())
            && self.holo_zoom.is_none()
            && let Some(z) = holo_out.get()
        {
            self.holo_zoom = Some(wanted);
            self.zoom = Some(z.clamp(0.1, MAX_ZOOM));
        }
        // closing (or closed): the zoom from before, gliding back as the satellite flies off
        if !self.holo.as_ref().is_some_and(|h| h.following())
            && let Some(z) = self.holo_zoom.take()
        {
            self.zoom = Some(z);
        }
        if toggle_custom.get() {
            self.custom_open = !self.custom_open;
        }
        if self.custom_open && CUSTOMIZE_MOCKUP.load(std::sync::atomic::Ordering::Relaxed) {
            self.customize(ui, &p, body);
        }
        if let Some(o) = focus_found {
            self.focus_to = Some(o);
            self.focus = 2;
        }
        if refresh.get() {
            c.asks.push(Ask::Server(ServerAsk::CaravanLoad));
        }
        // the zoom settled (the scale as last frame): no point to hold any more
        if let Some(now) = road_now {
            if anchor_set.is_none() && road_was.is_some_and(|w| (w.2 - now.2).abs() <= 1e-5) {
                self.zoom_anchor = None;
            }
            self.road = Some(now);
        }
        if let Some(a) = anchor_set {
            self.zoom_anchor = Some(a);
        }
        if let Some(z) = new_zoom {
            self.zoom = Some(z);
            c.asks.push(Ask::Set("caravanZoom".into(), format!("{z:.3}")));
        }
        // the palette of balloon colours and tethers: one clicked is yours (synced with your profile); it stays open
        // until a click anywhere else
        // pictures: the vote open
        if VOTE_PREVIEW.swap(false, std::sync::atomic::Ordering::Relaxed) {
            self.vote_palette = Some(pos2(body.left() + 160.0, body.bottom() - 220.0));
        }
        // the vote for the next animal: the four with their votes so far, yours framed; open until a click elsewhere
        if vote_at.is_some() {
            self.vote_palette = vote_at;
            self.palette = None;
            self.paint_palette = None;
            c.asks.push(Ask::Server(ServerAsk::AnimalLoad));
        } else if let Some(at) = self.vote_palette {
            let vote = guild.animal_vote.clone();
            let pulling = caravan.map_or(0, |c| c.animal);
            let phase = phase(ui);
            let mut chosen = None;
            let shown = egui::Area::new(egui::Id::unique("lg-animal-vote"))
                .order(egui::Order::Foreground)
                .fixed_pos(at + vec2(16.0, -150.0))
                .constrain(true)
                .show(ui.ctx(), |ui| {
                    egui::Frame::new().fill(p.paper).stroke(Stroke::new(2.0, p.gold)).corner_radius(6.0).inner_margin(10.0).show(
                        ui,
                        |ui| {
                            const TILE: f32 = 96.0;
                            let w = 4.0 * TILE + 3.0 * 8.0;
                            ui.label(egui::RichText::new("Vote for the next animal").font(text(18.0)).color(p.ink));
                            let note = match &vote {
                                None => "Asking the server...".to_string(),
                                Some(v) if v.ends > 0 => {
                                    let left = (v.ends - c.now).max(0) / 86_400_000;
                                    format!("The most votes pull the caravan from the next battle pass on ({left} days left)")
                                }
                                Some(_) => "The most votes pull the caravan from the next battle pass on".to_string(),
                            };
                            ui.label(egui::RichText::new(note).font(text(15.0)).color(fixed::MUTED));
                            ui.add_space(6.0);
                            let (row, _) = ui.allocate_exact_size(vec2(w, TILE + 22.0), Sense::hover());
                            for (k, name) in ANIMALS.iter().enumerate() {
                                let tr = Rect::from_min_size(row.min + vec2(k as f32 * (TILE + 8.0), 0.0), vec2(TILE, TILE));
                                let resp = ui
                                    .interact(tr, ui.scope_id().with(("animal-vote", k)), Sense::click())
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(format!("Vote for the {}", name.to_lowercase()));
                                let painter = ui.painter().with_clip_rect(tr);
                                painter.rect_filled(tr, 4.0, rgb(0x2A2418));
                                // the animal, small, its feet near the tile's bottom
                                let f = 0.62;
                                let t = T { o: pos2(tr.left(), 0.0), start: 6.0, ground: 100.0, f, gy: tr.bottom() - 8.0 };
                                Scene::draw_animal(k, phase, &painter, &t, PAD, 100.0);
                                let mine = vote.as_ref().and_then(|v| v.mine) == Some(k as i32);
                                let ring = if mine {
                                    Stroke::new(3.0, p.gold)
                                } else if resp.hovered() {
                                    Stroke::new(2.0, p.ink)
                                } else {
                                    Stroke::new(1.0, Color32::from_black_alpha(140))
                                };
                                ui.painter().rect_stroke(tr, 4.0, ring, StrokeKind::Outside);
                                let n = vote.as_ref().map_or(0, |v| v.votes[k]);
                                let label = if k as i32 == pulling { format!("{name} (now)") } else { name.to_string() };
                                jtext::draw(
                                    ui.painter(),
                                    pos2(tr.center().x, tr.bottom() + 4.0),
                                    Align2::CENTER_TOP,
                                    &label,
                                    &text(15.0),
                                    p.ink,
                                );
                                let badge = format!("{n}");
                                let br = Rect::from_min_size(pos2(tr.right() - 26.0, tr.top() + 4.0), vec2(22.0, 18.0));
                                ui.painter().rect_filled(br, 4.0, if n > 0 { p.gold } else { Color32::from_black_alpha(120) });
                                jtext::draw(
                                    ui.painter(),
                                    br.center(),
                                    Align2::CENTER_CENTER,
                                    &badge,
                                    &text(15.0),
                                    if n > 0 { p.on_accent } else { p.ink_muted },
                                );
                                if resp.clicked() {
                                    chosen = Some(k as i32);
                                }
                            }
                        },
                    );
                });
            if phase.fract() >= 0.0 {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(70));
            }
            if let Some(k) = chosen {
                c.asks.push(Ask::Server(ServerAsk::AnimalVote(k)));
            } else if ui.input(|i| i.pointer.any_click() && i.pointer.interact_pos().is_some_and(|q| !shown.response.rect.contains(q))) {
                self.vote_palette = None;
            }
        }
        // the wagon's paints: one clicked is yours (this season's, synced); open until a click anywhere else
        if paint_at.is_some() {
            self.paint_palette = paint_at;
            self.palette = None;
        } else if let Some(at) = self.paint_palette {
            let mut chosen = None;
            let mut chosen_wheels = None;
            let mut wagon_shuffle = false;
            let wheel_phase = phase(ui);
            let shown = egui::Area::new(egui::Id::unique("lg-wagon-paint"))
                .order(egui::Order::Foreground)
                .fixed_pos(at + vec2(12.0, -80.0))
                .constrain(true)
                .show(ui.ctx(), |ui| {
                    egui::Frame::new().fill(p.paper).stroke(Stroke::new(2.0, p.gold)).corner_radius(6.0).inner_margin(10.0).show(
                        ui,
                        |ui| {
                            // the title, and at its right the shuffle: paint and wheels both at random (as the balloon's)
                            let title = ui.label(egui::RichText::new("Your wagon").font(text(18.0)).color(p.ink)).rect;
                            let full = PAINTS.len() as f32 * 40.0 - 6.0;
                            let sr = Rect::from_center_size(pos2(title.left() + full - 12.0, title.center().y), vec2(24.0, 24.0));
                            let resp = ui
                                .interact(sr, ui.scope_id().with("wagon-shuffle"), Sense::click())
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text("Shuffle: another paint and wheels at random");
                            if resp.hovered() {
                                ui.painter().rect_filled(sr, 4.0, Color32::from_black_alpha(60));
                            }
                            shuffle_icon(ui.painter(), sr.shrink(4.0), if resp.hovered() { p.gold } else { p.ink });
                            if resp.clicked() {
                                wagon_shuffle = true;
                            }
                            ui.add_space(6.0);
                            let (row, _) = ui.allocate_exact_size(vec2(PAINTS.len() as f32 * 40.0 - 6.0, 34.0), Sense::hover());
                            for (i, (name, col)) in PAINTS.iter().enumerate() {
                                let sr = Rect::from_min_size(row.min + vec2(i as f32 * 40.0, 0.0), vec2(34.0, 34.0));
                                let resp = ui
                                    .interact(sr, ui.scope_id().with(("wagon-paint", i)), Sense::click())
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(*name);
                                ui.painter().rect_filled(sr, 4.0, *col);
                                // its planks
                                for y in [sr.top() + 11.0, sr.top() + 22.0] {
                                    ui.painter().line_segment(
                                        [pos2(sr.left() + 3.0, y), pos2(sr.right() - 3.0, y)],
                                        Stroke::new(1.0, darker(*col)),
                                    );
                                }
                                let on = own_paint.unwrap_or(0) == i as i32;
                                let ring = if on {
                                    Stroke::new(3.0, p.gold)
                                } else if resp.hovered() {
                                    Stroke::new(2.0, p.ink)
                                } else {
                                    Stroke::new(1.0, Color32::BLACK)
                                };
                                ui.painter().rect_stroke(sr, 4.0, ring, StrokeKind::Outside);
                                if resp.clicked() {
                                    chosen = Some(i as i32);
                                }
                            }
                            // its wheels: the four drawn, turning
                            ui.add_space(8.0);
                            ui.label(egui::RichText::new("Wheels").font(text(18.0)).color(p.ink));
                            ui.add_space(6.0);
                            let cell = (full - 3.0 * 6.0) / 4.0;
                            let (row, _) = ui.allocate_exact_size(vec2(full, cell), Sense::hover());
                            for (k, name) in WHEELS.iter().enumerate() {
                                let r = Rect::from_min_size(row.min + vec2(k as f32 * (cell + 6.0), 0.0), vec2(cell, cell));
                                let resp = ui
                                    .interact(r, ui.scope_id().with(("wagon-wheels", k)), Sense::click())
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(*name);
                                ui.painter().rect_filled(r, 4.0, rgb(0x2A2418));
                                let f = (cell - 8.0) / 40.0;
                                let t = T { o: pos2(r.center().x, 0.0), start: 0.0, ground: 0.0, f, gy: r.center().y };
                                Scene::wheel(wheel_phase, k, ui.painter(), &t, PAD, 0.0);
                                let on = own_wheels.unwrap_or(0) == k as i32;
                                let ring = if on {
                                    Stroke::new(3.0, p.gold)
                                } else if resp.hovered() {
                                    Stroke::new(2.0, p.ink)
                                } else {
                                    Stroke::new(1.0, Color32::from_black_alpha(140))
                                };
                                ui.painter().rect_stroke(r, 4.0, ring, StrokeKind::Outside);
                                if resp.clicked() {
                                    chosen_wheels = Some(k as i32);
                                }
                            }
                        },
                    );
                });
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(70));
            if wagon_shuffle {
                // another paint and other wheels than now
                let mut rnd = lg_app::java::JavaRandom::new(c.now);
                let (np, nw) = (PAINTS.len() as i32, WHEELS.len() as i32);
                c.asks.push(Ask::WagonPaint((own_paint.unwrap_or(0) + 1 + rnd.next_int(np - 1)) % np));
                c.asks.push(Ask::WagonWheels((own_wheels.unwrap_or(0) + 1 + rnd.next_int(nw - 1)) % nw));
            } else if let Some(k) = chosen_wheels {
                c.asks.push(Ask::WagonWheels(k));
            } else if let Some(k) = chosen {
                c.asks.push(Ask::WagonPaint(k));
            } else if ui.input(|i| i.pointer.any_click() && i.pointer.interact_pos().is_some_and(|q| !shown.response.rect.contains(q))) {
                self.paint_palette = None;
            }
        }
        if palette_at.is_some() {
            self.palette = palette_at;
            self.paint_palette = None;
        } else if let Some(at) = self.palette {
            let mut picked_colour = None;
            let mut picked_tether = None;
            let mut scramble = false;
            let shown = egui::Area::new(egui::Id::unique("lg-balloon-palette"))
                .order(egui::Order::Foreground)
                .fixed_pos(at + vec2(12.0, -60.0))
                .constrain(true)
                .show(ui.ctx(), |ui| {
                    egui::Frame::new().fill(p.paper).stroke(Stroke::new(2.0, p.gold)).corner_radius(6.0).inner_margin(10.0).show(
                        ui,
                        |ui| {
                            // the title, and at its right the shuffle: colour and tether both at random
                            let title = ui.label(egui::RichText::new("Your balloon").font(text(18.0)).color(p.ink)).rect;
                            let full_w = TETHER_STYLES as f32 * 34.0 - 6.0;
                            let sr = Rect::from_center_size(pos2(title.left() + full_w - 12.0, title.center().y), vec2(24.0, 24.0));
                            let resp = ui
                                .interact(sr, ui.scope_id().with("balloon-shuffle"), Sense::click())
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .on_hover_text("Shuffle: another colour and tether at random");
                            if resp.hovered() {
                                ui.painter().rect_filled(sr, 4.0, Color32::from_black_alpha(60));
                            }
                            shuffle_icon(ui.painter(), sr.shrink(4.0), if resp.hovered() { p.gold } else { p.ink });
                            if resp.clicked() {
                                scramble = true;
                            }
                            ui.add_space(6.0);
                            // the colours spread over the box's width (that of the tethers' row)
                            let full = TETHER_STYLES as f32 * 34.0 - 6.0;
                            let tile_w = (full - 2.0 * 6.0) / 3.0;
                            let (area, _) = ui.allocate_exact_size(vec2(full, 3.0 * 34.0 - 6.0), Sense::hover());
                            for (i, col) in BALLOON_COLOURS.iter().enumerate() {
                                let r = Rect::from_min_size(
                                    area.min + vec2((i % 3) as f32 * (tile_w + 6.0), (i / 3) as f32 * 34.0),
                                    vec2(tile_w, 28.0),
                                );
                                let resp = ui
                                    .interact(r, ui.scope_id().with(("balloon-colour", i)), Sense::click())
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text("The middle in this colour; again: another colour for the sides");
                                let on = own_colour.unwrap_or(0) % BALLOON_COLOURS.len() as i32 == i as i32;
                                ui.painter().rect_filled(r, 4.0, *col);
                                let ring = if on {
                                    Stroke::new(3.0, p.gold)
                                } else if resp.hovered() {
                                    Stroke::new(2.0, p.ink)
                                } else {
                                    Stroke::new(1.0, Color32::from_black_alpha(140))
                                };
                                ui.painter().rect_stroke(r, 4.0, ring, StrokeKind::Outside);
                                if resp.clicked() {
                                    picked_colour = Some(i as i32);
                                }
                            }
                            ui.add_space(8.0);
                            ui.label(egui::RichText::new("Tied with").font(text(18.0)).color(p.ink));
                            ui.add_space(6.0);
                            let (row, _) = ui.allocate_exact_size(vec2(TETHER_STYLES as f32 * 34.0 - 6.0, 40.0), Sense::hover());
                            for k in 0..TETHER_STYLES {
                                let r = Rect::from_min_size(row.min + vec2(k as f32 * 34.0, 0.0), vec2(28.0, 40.0));
                                let resp = ui
                                    .interact(r, ui.scope_id().with(("balloon-tether", k)), Sense::click())
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(["Two ropes", "One thick rope", "Two chains", "Two slack ropes", "A rope ladder"][k]);
                                let on = own_tether.unwrap_or(0) == k as i32;
                                ui.painter().rect_filled(r, 4.0, rgb(0x2A2418));
                                tether_icon(ui.painter(), r.shrink(5.0), k);
                                let ring = if on {
                                    Stroke::new(3.0, p.gold)
                                } else if resp.hovered() {
                                    Stroke::new(2.0, p.ink)
                                } else {
                                    Stroke::new(1.0, Color32::from_black_alpha(140))
                                };
                                ui.painter().rect_stroke(r, 4.0, ring, StrokeKind::Outside);
                                if resp.clicked() {
                                    picked_tether = Some(k as i32);
                                }
                            }
                        },
                    );
                });
            // a pick keeps the palette open (to try another); a click anywhere else closes it
            if let Some(i) = picked_colour {
                c.asks.push(Ask::BalloonColour(i));
            } else if let Some(k) = picked_tether {
                c.asks.push(Ask::BalloonTether(k));
            } else if scramble {
                let mut rnd = lg_app::java::JavaRandom::new(c.now);
                let n = BALLOON_COLOURS.len() as i32;
                let colour = own_colour.unwrap_or(0) % n;
                let tether = own_tether.unwrap_or(0);
                c.asks.push(Ask::BalloonColour((colour + 1 + rnd.next_int(n - 1)) % n));
                c.asks.push(Ask::BalloonTether((tether + 1 + rnd.next_int(TETHER_STYLES as i32 - 1)) % TETHER_STYLES as i32));
            } else if ui.input(|i| i.pointer.any_click() && i.pointer.interact_pos().is_some_and(|q| !shown.response.rect.contains(q))) {
                self.palette = None;
            }
        }
        if let Some(id) = open_item {
            crate::window::open_later(ui.ctx(), format!("Inventory:item:{id}"));
        }
    }
}

/// The member card's height: the small line, the name, the points, two lines, the bag counts.
fn self_card_height(painter: &egui::Painter) -> f32 {
    let f = text(18.0);
    14.0 + jtext::height(painter, &text(16.0))
        + jtext::height(painter, &crate::theme::head(44.0))
        + jtext::height(painter, &crate::theme::head(30.0))
        + 2.0 * jtext::height(painter, &f)
        + 10.0
        + jtext::height(painter, &crate::theme::head(30.0)).max(32.0)
        + 14.0
}

/// Under the road (the room below it): a kerb, a cobbled pavement and a verge of grass with bushes and tufts, rolling
/// to the right with the road's dashes (the verge a little faster: nearer), lit as the hour is (`night`: 0 day, 1 night).
fn under_road(p: &egui::Painter, r: Rect, dist: f32, night: f32) {
    let lit = |n: Color32, d: Color32| crate::scenery::mix(d, n, night);
    // the kerb
    p.rect_filled(Rect::from_min_size(r.min, vec2(r.width(), 5.0)), 0.0, lit(rgb(0x6B4E2E), rgb(0x9A7A50)));
    // the pavement: cobbles in staggered rows, nearer than the road so as fast as the bushes over it (slower, it
    // looked to be going forwards next to them)
    let pave = Rect::from_min_size(r.min + vec2(0.0, 5.0), vec2(r.width(), 22.0));
    p.rect_filled(pave, 0.0, lit(rgb(0x3A2A1C), rgb(0x6E5A44)));
    let stone = lit(rgb(0x55402B), rgb(0x8C7458));
    for row in 0..2 {
        let y = pave.top() + 2.0 + row as f32 * 10.0;
        let mut x = r.left() - 24.0 + (dist * 1.25 + row as f32 * 12.0).rem_euclid(24.0);
        while x < r.right() {
            p.rect_filled(Rect::from_min_size(pos2(x, y), vec2(20.0, 8.0)), 1.0, stone);
            x += 24.0;
        }
    }
    // the verge
    let verge = Rect::from_min_max(pos2(r.left(), pave.bottom() + 3.0), r.max);
    p.rect_filled(verge, 0.0, lit(rgb(0x22301C), rgb(0x4E7A36)));
    p.rect_filled(Rect::from_min_size(verge.min, vec2(r.width(), 2.0)), 0.0, lit(rgb(0x2E3E22), rgb(0x66944A)));
    // bushes and tufts in a pattern repeating every 640 px across and every 170 px down (a taller window shows more of
    // it, nothing stretched), each band down shifted along so the bands do not line up
    const PERIOD: f32 = 640.0;
    const BAND: f32 = 170.0;
    let mut rnd = lg_app::java::JavaRandom::new(11);
    let things: Vec<(f32, f32, i32)> =
        (0..22).map(|_| (rnd.next_int(640) as f32, rnd.next_int(1000) as f32 / 1000.0, rnd.next_int(10))).collect();
    let (bush, bush_lit, tuft) = (lit(rgb(0x1E3A22), rgb(0x3F7A3A)), lit(rgb(0x2C4E2C), rgb(0x5A9A4E)), lit(rgb(0x3A5228), rgb(0x7AB050)));
    let bands = ((verge.height() - 14.0) / BAND).ceil().max(1.0) as i32;
    for band in 0..bands {
        let mut base = r.left() - PERIOD + (dist * 1.25 + band as f32 * PERIOD * 0.382).rem_euclid(PERIOD);
        while base < r.right() + 60.0 {
            for (x0, fy, kind) in &things {
                let (x, y) = (base + x0, verge.top() + 12.0 + band as f32 * BAND + fy * (BAND - 14.0));
                if y > verge.bottom() - 10.0 {
                    continue;
                }
                if *kind < 3 {
                    let s = 9.0 + *kind as f32 * 3.0;
                    p.circle_filled(pos2(x, y), s, bush);
                    p.circle_filled(pos2(x + s * 0.9, y + 2.0), s * 0.8, bush);
                    p.circle_filled(pos2(x - s * 0.3, y - s * 0.3), s * 0.45, bush_lit);
                } else {
                    for (dx, h) in [(-3.0, 6.0), (0.0, 9.0), (3.0, 6.0)] {
                        p.line_segment([pos2(x + dx * 0.4, y + 4.0), pos2(x + dx, y + 4.0 - h)], Stroke::new(2.0, tuft));
                    }
                }
            }
            base += PERIOD;
        }
    }
}

#[cfg(test)]
mod tests {
    /// The wagon shows the latest finds; a full wagon goes up whole; an item found again shows on the wagon but is
    /// on the balloon only once.
    #[test]
    fn the_wagon_holds_the_latest_finds() {
        use super::*;
        // finds of these items, oldest first, listed newest first (as the server sends them)
        let finds = |ids: &[i32]| -> Vec<CaravanItem> {
            let mut v: Vec<CaravanItem> = ids
                .iter()
                .enumerate()
                .map(|(k, id)| CaravanItem {
                    item_id: *id,
                    time: format!("2026-01-01T{:02}:{:02}:{:02}", k / 3600, k / 60 % 60, k % 60),
                    ..Default::default()
                })
                .collect();
            v.reverse();
            v
        };
        let (first, later) = (PILE_COLS * 15, WIDE_COLS * 15);
        let mut ids: Vec<i32> = (1..=first as i32).collect();
        // a full first wagon stays down
        assert_eq!(loads(&finds(&ids)), (Vec::new(), ids.clone()));
        // one more: the whole wagon goes up, the new one starts the next
        ids.push(1000);
        let (up, wagon) = loads(&finds(&ids));
        assert_eq!((up.len(), wagon), (first, vec![1000]));
        // found again: item 5 (on the balloon) shows on the wagon; a copy of 1000 (on the wagon) changes nothing
        ids.extend([5, 1000]);
        let (up, wagon) = loads(&finds(&ids));
        assert_eq!((up.len(), wagon), (first, vec![1000, 5]));
        // the wider wagon full, then one more: its load goes up, 5 not a second time
        ids.extend(2000..2000 + (later - 2) as i32);
        ids.push(3000);
        let (up, wagon) = loads(&finds(&ids));
        assert_eq!((up.len(), wagon), (first + later - 1, vec![3000]));
        assert_eq!(up.iter().filter(|id| **id == 5).count(), 1);
    }

    #[test]
    fn colours_as_java() {
        use super::*;
        assert_eq!(darker(rgb(0xF4E6C6)), Color32::from_rgb(170, 161, 138));
        assert_eq!(brighter(rgb(0x4CD15A)), Color32::from_rgb(108, 255, 128));
    }

    /// A member with this many enchanted items of each rarity (green, blue, purple, gold).
    fn hoarder(per: [usize; 4]) -> super::CaravanMember {
        use super::*;
        let mut items = Vec::new();
        for (r, n) in per.iter().enumerate() {
            items.extend((0..*n).map(|k| CaravanItem { item_id: k as i32, enchants: r as i32 + 1, ..Default::default() }));
        }
        CaravanMember { id: 3, items, ..Default::default() }
    }

    #[test]
    fn the_gold_chest_keeps_one_to_four_and_counts_the_rest() {
        use super::*;
        // within 50 enchanted items: a stone per item, none go out
        assert_eq!(Scene::hoard(&hoarder([10, 10, 0, 0])), ([0, 10, 10, 0, 0], [0; 5]));
        // gold chest: 90 green = 9 stones: two lots of four went out, one stays
        assert_eq!(Scene::hoard(&hoarder([90, 0, 0, 0])), ([0, 1, 0, 0, 0], [0, 2, 0, 0, 0]));
        // 80 = 8 stones: one lot went out, four stay
        assert_eq!(Scene::hoard(&hoarder([0, 80, 0, 400])), ([0, 0, 4, 0, 4], [0, 0, 1, 0, 9]));
    }
}
