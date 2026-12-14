//! The loot caravan's surroundings (mockup, switched on by [`SCENERY`]): the country it travels through passing by
//! (trees of all heights, forests, deserts, the road changing with them; bushes in front) and a day and night that
//! take 30 minutes, from the full hour on: a morning dawn from :00 and :30, dusk at :15 and :45.
//!
//! Everything is placed by where it is along the way (the same for everyone), drawn in the backdrop's pixels. The
//! caravan heads left, so the country drifts right past it: the road 2 px per animation step, the far trees at less
//! than half of that, the clouds slower still, the bushes in front a little faster.

use egui::{Color32, Pos2, Rect, Stroke, pos2, vec2};

const fn rgb(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// Whether the surroundings and the day and night are drawn (else the plain night).
pub static SCENERY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Pictures: this much further along the way (road pixels), to show another country.
pub static AHEAD: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);

fn ahead() -> f32 {
    AHEAD.load(std::sync::atomic::Ordering::Relaxed) as f32
}

pub fn on() -> bool {
    SCENERY.load(std::sync::atomic::Ordering::Relaxed)
}

/// The backdrop's height (as `guild::backdrop` draws it) and where its road starts.
const HEIGHT: f32 = 440.0;
const ROAD_TOP: f32 = HEIGHT - 112.0;
/// How long a stretch of one kind of country is along the way (road pixels).
const STRETCH: f32 = 2600.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Biome {
    Plains,
    Forest,
    Desert,
}

/// The country at a place along the way: plains, forest, forest, plains, desert, desert, and so on.
fn biome_at(w: f32) -> Biome {
    const ORDER: [Biome; 6] = [Biome::Plains, Biome::Forest, Biome::Forest, Biome::Plains, Biome::Desert, Biome::Desert];
    ORDER[((w / STRETCH).floor() as i64).rem_euclid(ORDER.len() as i64) as usize]
}

/// The light at a moment (ms since 1970): how dark (0 day, 1 night), how much of dawn's or dusk's glow, the sky's
/// colour, and the sun's way across the sky (0 to 1) while it is up.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub night: f32,
    pub glow: f32,
    pub sky: Color32,
    pub sun: Option<f32>,
}

const NIGHT_SKY: Color32 = rgb(0x141B2B);
/// How dark the morning is (0 broad day, 1 night).
const MORNING: f32 = 0.3;
const DAY_SKY: Color32 = rgb(0x6FA8DC);
const GLOW_SKY: Color32 = rgb(0xE0885A);

fn ease(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// The light of the 30 minute day: the first half day (from dawn at the full or half hour), the second night.
pub fn light(now_ms: i64) -> Light {
    if !on() {
        return Light { night: 1.0, glow: 0.0, sky: NIGHT_SKY, sun: None };
    }
    let t = (now_ms.rem_euclid(1_800_000)) as f32 / 1_800_000.0;
    const EDGE: f32 = 0.06;
    // dark: falling into the day around dawn (the full or half hour), rising into the night around dusk
    let night = if (0.5 - EDGE..0.5 + EDGE).contains(&t) {
        ease((t - (0.5 - EDGE)) / (2.0 * EDGE))
    } else if t >= 1.0 - EDGE {
        1.0 - ease((t - (1.0 - EDGE)) / (2.0 * EDGE))
    } else if t < EDGE {
        1.0 - ease((t + EDGE) / (2.0 * EDGE))
    } else if t < 0.5 {
        0.0
    } else {
        1.0
    };
    // no plain day: the light half is a long morning dawn, a little dim, its glow at the horizon all through
    let night = MORNING + (1.0 - MORNING) * night;
    let glow = (1.0 - night) / (1.0 - MORNING);
    // the sky above a soft morning blue (night dark after dusk); the glow rises from the horizon (`sun` draws it)
    let sky = mix(DAY_SKY, NIGHT_SKY, night);
    let sun = (t < 0.5).then_some(t / 0.5);
    Light { night, glow, sky, sun }
}

/// A colour seen in this light: darker and bluer at night, warmer at dawn and dusk.
fn lit(c: Color32, l: &Light) -> Color32 {
    let dark = mix(c, rgb(0x10141F), l.night * 0.6);
    mix(dark, GLOW_SKY, l.glow * 0.15)
}

/// The sky's glow at dawn and dusk (orange at the horizon, fading upwards) and the sun, before the hills (`r` the
/// backdrop's rect at scale 1).
pub fn sun(p: &egui::Painter, r: Rect, l: &Light) {
    if l.glow > 0.0 {
        let (top, bottom) = (r.top() + ROAD_TOP - 260.0, r.top() + ROAD_TOP);
        let mut mesh = egui::Mesh::default();
        let warm = GLOW_SKY.gamma_multiply(0.85 * l.glow);
        // (the glow across all there is to see, also past `r`)
        let (l0, r0) = (r.left().min(p.clip_rect().left()), r.right().max(p.clip_rect().right()));
        mesh.colored_vertex(pos2(l0, top), Color32::TRANSPARENT);
        mesh.colored_vertex(pos2(r0, top), Color32::TRANSPARENT);
        mesh.colored_vertex(pos2(r0, bottom), warm);
        mesh.colored_vertex(pos2(l0, bottom), warm);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        p.add(egui::Shape::mesh(mesh));
    }
    let Some(u) = l.sun else { return };
    let x = r.left() + r.width() * (0.08 + 0.84 * u);
    // low over the hills all morning
    let y = r.top() + ROAD_TOP - 40.0 - (std::f32::consts::PI * u).sin() * 70.0;
    let c = mix(rgb(0xFFE38A), rgb(0xFF9A4A), l.glow);
    p.circle_filled(pos2(x, y), 34.0, c.gamma_multiply(0.18));
    p.circle_filled(pos2(x, y), 22.0, c);
}

/// The day's clouds, far away and slow, behind the hills: white puffs of all sizes, fading out at dusk.
pub fn clouds(p: &egui::Painter, r: Rect, dist: f32, l: &Light) {
    let day = 1.0 - l.night;
    if day <= 0.02 {
        return;
    }
    const SPEED: f32 = 0.12;
    const CHUNK: f32 = 300.0;
    let from = -(dist + ahead()) * SPEED;
    let first = ((from - 200.0) / CHUNK).floor() as i64;
    let last = ((from + r.width() + 200.0) / CHUNK).ceil() as i64;
    let white = mix(Color32::WHITE, GLOW_SKY, l.glow * 0.5);
    for c in first..=last {
        let mut rnd = lg_app::java::JavaRandom::new(c.wrapping_mul(97_531) ^ 0xC10D);
        if rnd.next_int(5) < 2 {
            continue;
        }
        let x = r.left() + c as f32 * CHUNK + rnd.next_int(CHUNK as i32) as f32 - from;
        let y = r.top() + ROAD_TOP - 150.0 - rnd.next_int(170) as f32;
        let size = 18.0 + rnd.next_int(26) as f32;
        let puffs = 3 + rnd.next_int(3);
        let shade = white.gamma_multiply(0.85 * day);
        let body = white.gamma_multiply(day);
        // a flat bottom, puffs on top: a shade below, the white over it
        for (col, dy) in [(mix(white, rgb(0x9AB0C8), 0.5).gamma_multiply(0.7 * day), 4.0), (shade, 1.0), (body, 0.0)] {
            for k in 0..puffs {
                let fx = (k as f32 - (puffs - 1) as f32 / 2.0) * size * 0.9;
                let rr = size * (0.75 + 0.35 * ((k * 7 + c as i32).rem_euclid(3)) as f32 / 2.0);
                p.circle_filled(pos2(x + fx, y + dy - rr * 0.35), rr, col);
            }
            let w = size * 0.9 * puffs as f32;
            p.rect_filled(
                Rect::from_min_max(pos2(x - w / 2.0, y + dy - size * 0.4), pos2(x + w / 2.0, y + dy + size * 0.35)),
                size * 0.35,
                col,
            );
        }
    }
}

/// What passes behind the caravan, after the hills: the far trees (or cacti and rocks), and the road in its
/// country's colour with its dashes. `dist`: how far along the way (road pixels).
pub fn back(p: &egui::Painter, r: Rect, dist: f32, l: &Light) {
    let dist = dist + ahead();
    let horizon = r.top() + ROAD_TOP;
    // the far things: less than half as fast as the road
    const SPEED: f32 = 0.45;
    const CHUNK: f32 = 110.0;
    let from = -dist * SPEED;
    let first = ((from - 60.0) / CHUNK).floor() as i64;
    let last = ((from + r.width() + 60.0) / CHUNK).ceil() as i64;
    for c in first..=last {
        let mut rnd = lg_app::java::JavaRandom::new(c.wrapping_mul(2_654_435_761) ^ 0x5EED);
        let base = c as f32 * CHUNK;
        let biome = biome_at(base / SPEED);
        let n = match biome {
            Biome::Forest => 4,
            Biome::Plains => i32::from(rnd.next_int(3) == 0),
            Biome::Desert => i32::from(rnd.next_int(2) == 0) + i32::from(rnd.next_int(4) == 0),
        };
        for _ in 0..n {
            let x = r.left() + base + rnd.next_int(CHUNK as i32) as f32 - from;
            // all heights: most smaller, some towering
            let r = rnd.next_int(1000) as f32 / 1000.0;
            let size = 0.4 + 1.5 * r * r;
            let kind = rnd.next_int(10);
            match biome {
                Biome::Forest if kind < 6 => pine(p, pos2(x, horizon + 2.0), 115.0 * size, l),
                Biome::Forest | Biome::Plains => oak(p, pos2(x, horizon + 2.0), 88.0 * size, l),
                Biome::Desert if kind < 6 => cactus(p, pos2(x, horizon + 2.0), 70.0 * size, l),
                Biome::Desert => rock(p, pos2(x, horizon + 2.0), 32.0 * size, l),
            }
        }
    }
    // the road in its country's colour (sand in the desert), blending at the borders
    let road = |w: f32| {
        let colour = |b: Biome| if b == Biome::Desert { rgb(0x9A7A4A) } else { rgb(0x4A3522) };
        let here = colour(biome_at(w));
        let into = (w.rem_euclid(STRETCH) - (STRETCH - 160.0)) / 160.0;
        if into > 0.0 { mix(here, colour(biome_at(w + 160.0)), ease(into)) } else { here }
    };
    let mut x = 0.0;
    while x < r.width() {
        let c = lit(road(x - dist), l);
        p.rect_filled(Rect::from_min_max(pos2(r.left() + x, horizon), pos2(r.left() + x + 6.0, r.bottom())), 0.0, c);
        p.rect_filled(Rect::from_min_size(pos2(r.left() + x, horizon), vec2(6.0, 4.0)), 0.0, darker(c, 0.75));
        x += 6.0;
    }
    // the dashes, as the backdrop's
    let mut x = -52.0 + (dist).rem_euclid(52.0);
    while x < r.width() {
        let c = darker(lit(road(x - dist), l), 0.72);
        p.rect_filled(Rect::from_min_size(pos2(r.left() + x, r.top() + HEIGHT - 50.0), vec2(26.0, 4.0)), 0.0, c);
        x += 52.0;
    }
    let mut x = -40.0 + (dist).rem_euclid(40.0);
    while x < r.width() {
        let c = darker(lit(road(x - dist), l), 0.55);
        p.rect_filled(Rect::from_min_size(pos2(r.left() + x, r.top() + HEIGHT - 22.0), vec2(14.0, 4.0)), 0.0, c);
        x += 40.0;
    }
}

/// What passes in front of the caravan: a few bushes of the country, a little faster than the road.
pub fn front(p: &egui::Painter, r: Rect, dist: f32, l: &Light) {
    let dist = dist + ahead();
    const SPEED: f32 = 1.25;
    const CHUNK: f32 = 170.0;
    let from = -dist * SPEED;
    let ground = r.bottom() - 4.0;
    let first = ((from - 40.0) / CHUNK).floor() as i64;
    let last = ((from + r.width() + 40.0) / CHUNK).ceil() as i64;
    for c in first..=last {
        let mut rnd = lg_app::java::JavaRandom::new(c.wrapping_mul(40_503) ^ 0xB054);
        if rnd.next_int(3) == 0 {
            continue;
        }
        let base = c as f32 * CHUNK;
        let x = r.left() + base + rnd.next_int(CHUNK as i32) as f32 - from;
        let size = 0.8 + (rnd.next_int(100) as f32 / 100.0).powf(1.4) * 1.2;
        match biome_at(base / SPEED) {
            Biome::Desert => {
                if rnd.next_int(2) == 0 {
                    shrub(p, pos2(x, ground), 26.0 * size, l);
                } else {
                    cactus(p, pos2(x, ground + 2.0), 30.0 * size, l);
                }
            }
            _ => bush(p, pos2(x, ground), 24.0 * size, rnd.next_int(3), l),
        }
    }
}

fn darker(c: Color32, k: f32) -> Color32 {
    Color32::from_rgb((f32::from(c.r()) * k) as u8, (f32::from(c.g()) * k) as u8, (f32::from(c.b()) * k) as u8)
}

const OUTLINE: Color32 = rgb(0x1A140E);

/// A pine: a trunk and three tiers of needles, `h` tall, its foot at `at`.
fn pine(p: &egui::Painter, at: Pos2, h: f32, l: &Light) {
    let green = lit(rgb(0x2E5A3A), l);
    let trunk = lit(rgb(0x4A3220), l);
    p.rect_filled(Rect::from_min_max(pos2(at.x - 3.0, at.y - h * 0.22), pos2(at.x + 3.0, at.y)), 0.0, trunk);
    for k in 0..3 {
        let top = at.y - h + k as f32 * h * 0.22;
        let w = h * (0.22 + k as f32 * 0.09);
        let tri = vec![pos2(at.x, top), pos2(at.x + w, top + h * 0.42), pos2(at.x - w, top + h * 0.42)];
        p.add(egui::Shape::convex_polygon(tri, if k % 2 == 0 { green } else { darker(green, 0.85) }, Stroke::new(1.5, OUTLINE)));
    }
}

/// A round leafy tree, `h` tall.
fn oak(p: &egui::Painter, at: Pos2, h: f32, l: &Light) {
    let leaves = lit(rgb(0x3F6E34), l);
    let trunk = lit(rgb(0x5A3E26), l);
    p.rect_filled(Rect::from_min_max(pos2(at.x - 4.0, at.y - h * 0.45), pos2(at.x + 4.0, at.y)), 0.0, trunk);
    let r = h * 0.3;
    for (dx, dy, k) in [(-0.6, 0.0, 1.0), (0.6, 0.05, 0.95), (0.0, -0.45, 1.05)] {
        let c = pos2(at.x + dx * r, at.y - h * 0.62 + dy * r);
        p.circle_filled(c, r * k + 1.5, OUTLINE);
    }
    for (dx, dy, k) in [(-0.6, 0.0, 1.0), (0.6, 0.05, 0.95), (0.0, -0.45, 1.05)] {
        let c = pos2(at.x + dx * r, at.y - h * 0.62 + dy * r);
        p.circle_filled(c, r * k, leaves);
    }
    p.circle_filled(pos2(at.x - r * 0.3, at.y - h * 0.75), r * 0.35, mix(leaves, Color32::WHITE, 0.12));
}

/// A saguaro cactus with two arms, `h` tall.
fn cactus(p: &egui::Painter, at: Pos2, h: f32, l: &Light) {
    let green = lit(rgb(0x5A8A4A), l);
    let w = (h * 0.22).max(5.0);
    let stem = Rect::from_min_max(pos2(at.x - w / 2.0, at.y - h), pos2(at.x + w / 2.0, at.y));
    p.rect_filled(stem.expand(1.5), w / 2.0, OUTLINE);
    p.rect_filled(stem, w / 2.0, green);
    for (side, up) in [(-1.0f32, 0.55f32), (1.0, 0.4)] {
        let arm_x = at.x + side * w * 1.3;
        let arm = Rect::from_min_max(pos2(arm_x - w * 0.4, at.y - h * (up + 0.35)), pos2(arm_x + w * 0.4, at.y - h * up));
        let joint = Rect::from_min_max(pos2(at.x.min(arm_x), at.y - h * up - w * 0.4), pos2(at.x.max(arm_x), at.y - h * up + w * 0.4));
        for (rr, c) in [(1.5, OUTLINE), (0.0, green)] {
            p.rect_filled(arm.expand(rr), w * 0.4, c);
            p.rect_filled(joint.expand(rr), w * 0.4, c);
        }
    }
}

/// A desert rock, `h` tall.
fn rock(p: &egui::Painter, at: Pos2, h: f32, l: &Light) {
    let c = lit(rgb(0x8A7A66), l);
    let r = Rect::from_min_max(pos2(at.x - h, at.y - h), pos2(at.x + h * 1.2, at.y));
    p.rect_filled(r.expand(1.5), h * 0.45, OUTLINE);
    p.rect_filled(r, h * 0.45, c);
    p.rect_filled(Rect::from_min_size(r.min + vec2(h * 0.4, h * 0.2), vec2(h * 0.6, h * 0.2)), 3.0, mix(c, Color32::WHITE, 0.15));
}

/// A leafy bush (three kinds of green), `h` tall.
fn bush(p: &egui::Painter, at: Pos2, h: f32, kind: i32, l: &Light) {
    let base = [rgb(0x3F7A3A), rgb(0x2F6A44), rgb(0x5A8A34)][kind.rem_euclid(3) as usize];
    let c = lit(base, l);
    let blobs = [(-0.8f32, -0.45f32, 0.6f32), (0.0, -0.7, 0.75), (0.8, -0.45, 0.6)];
    for (dx, dy, k) in blobs {
        p.circle_filled(pos2(at.x + dx * h, at.y + dy * h), h * k + 1.5, OUTLINE);
    }
    for (dx, dy, k) in blobs {
        p.circle_filled(pos2(at.x + dx * h, at.y + dy * h), h * k, c);
    }
    if kind == 2 {
        // with berries
        for (dx, dy) in [(-0.5f32, -0.6f32), (0.3, -0.9), (0.7, -0.4)] {
            p.circle_filled(pos2(at.x + dx * h, at.y + dy * h), 2.0, lit(rgb(0xC83A4A), l));
        }
    }
}

/// A dry desert shrub: thin brown twigs fanning out, `h` tall.
fn shrub(p: &egui::Painter, at: Pos2, h: f32, l: &Light) {
    let c = lit(rgb(0x8A6A3A), l);
    for k in 0..7 {
        let a = std::f32::consts::PI * (0.15 + 0.7 * k as f32 / 6.0);
        let tip = pos2(at.x - a.cos() * h, at.y - a.sin() * h);
        p.line_segment([at, tip], Stroke::new(3.5, OUTLINE));
        p.line_segment([at, tip], Stroke::new(2.0, c));
    }
}
