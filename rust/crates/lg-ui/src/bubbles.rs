//! A proportional area chart: each part a bubble as big (in area) as its value, packed around the biggest in the
//! middle. The biggest stands out in the theme's gold, the rest in warm tones made from it (gold, orange, amber,
//! bronze); each wears its picture, the bigger ones their value too. The pointer coming near swells a bubble, the
//! more the nearer (fully at its edge, no more over it); hovering one tells its name and value.

use crate::theme::Palette;
use egui::{Color32, Pos2, Rect, Sense, Ui, pos2, vec2};

pub struct Bubble {
    pub name: String,
    pub value: f64,
    /// Its picture: a portal's object id (made at the size it is drawn, so its pixels and outline stay even).
    pub portal: Option<i32>,
}

/// The gap kept between two bubbles (in the packing's own units, before scaling).
const GAP: f32 = 0.06;
/// How much bigger a bubble grows with the pointer over it, how far around it the pointer starts it growing (in
/// its radii, plus some pixels), and how quickly it follows.
const SWELL: f32 = 0.22;
const NEAR_R: f32 = 0.9;
const NEAR_PX: f32 = 36.0;
const EASE_S: f32 = 0.14;
/// The least radius a bubble opens to (the small ones grow to it, to be read and hit).
const MIN_OPEN_R: f32 = 30.0;
/// The room kept between bubbles pushed apart, in pixels.
const PUSH_GAP: f32 = 2.0;

/// Where the bubbles go once the swollen ones pressed their neighbours away: from where they rest, overlapping
/// pairs moved apart (the more swollen one the less), kept inside `room`, a few rounds.
fn push_apart(home: &[Pos2], radii: &[f32], swell: &[f32], room: Rect) -> Vec<Pos2> {
    let mut at = home.to_vec();
    if swell.iter().all(|t| *t < 0.001) {
        return at;
    }
    let n = at.len();
    for _ in 0..24 {
        let mut moved = false;
        for a in 0..n {
            for b in a + 1..n {
                let d = at[b] - at[a];
                let want = radii[a] + radii[b] + PUSH_GAP;
                let len = d.length();
                if len >= want {
                    continue;
                }
                let dir = if len > 0.01 { d / len } else { vec2(1.0, 0.0) };
                // the swollen one holds its ground
                let (wa, wb) = (1.0 / (1.0 + 8.0 * swell[a]), 1.0 / (1.0 + 8.0 * swell[b]));
                let over = want - len;
                at[a] -= dir * over * wa / (wa + wb);
                at[b] += dir * over * wb / (wa + wb);
                moved = true;
            }
        }
        for (c, r) in at.iter_mut().zip(radii) {
            let (lo, hi) = (room.min + vec2(*r, *r), room.max - vec2(*r, *r));
            *c = pos2(c.x.clamp(lo.x, hi.x.max(lo.x)), c.y.clamp(lo.y, hi.y.max(lo.y)));
        }
        if !moved {
            break;
        }
    }
    at
}

/// The warm tones for the rest, each the theme's gold mixed with a warm hue.
fn tones(p: &Palette) -> [Color32; 5] {
    let mix = crate::scenery::mix;
    [
        mix(p.gold, Color32::from_rgb(0xE0, 0x7A, 0x2A), 0.55), // orange
        mix(p.gold, Color32::from_rgb(0xC9, 0x8B, 0x3C), 0.6),  // honey
        mix(p.gold, Color32::from_rgb(0xF2, 0xB1, 0x34), 0.5),  // amber
        mix(p.gold, Color32::from_rgb(0x9C, 0x5A, 0x26), 0.6),  // bronze
        mix(p.gold, Color32::from_rgb(0xD9, 0x53, 0x2F), 0.4),  // ember
    ]
}

/// Circles of the radii given (the biggest first), packed: each placed where it touches two placed ones (or the first
/// one) nearest the middle without overlapping any. Their centres, around (0, 0).
fn pack(radii: &[f32], wide: f32) -> Vec<Pos2> {
    // how far from the middle, as an ellipse `wide` times as wide as high: the pack grows into an oval
    let reach = |c: Pos2| (c.x * c.x + (c.y * wide) * (c.y * wide)).sqrt();
    let mut at: Vec<Pos2> = Vec::with_capacity(radii.len());
    for (i, &r) in radii.iter().enumerate() {
        if i == 0 {
            at.push(Pos2::ZERO);
            continue;
        }
        if i == 1 {
            at.push(pos2(radii[0] + r + GAP, 0.0));
            continue;
        }
        let free = |c: Pos2| (0..i).all(|k| c.distance(at[k]) >= radii[k] + r + GAP - 1e-4);
        let mut best: Option<Pos2> = None;
        let mut consider = |c: Pos2| {
            if free(c) && best.is_none_or(|b| reach(c) < reach(b)) {
                best = Some(c);
            }
        };
        for a in 0..i {
            for b in a + 1..i {
                // touching both a and b: the two crossings of the circles around them
                let (ra, rb) = (radii[a] + r + GAP, radii[b] + r + GAP);
                let d = at[a].distance(at[b]);
                if d < 1e-4 || d > ra + rb || d < (ra - rb).abs() {
                    continue;
                }
                let x = (d * d + ra * ra - rb * rb) / (2.0 * d);
                let h = (ra * ra - x * x).max(0.0).sqrt();
                let dir = (at[b] - at[a]) / d;
                let mid = at[a] + dir * x;
                let n = vec2(-dir.y, dir.x);
                consider(mid + n * h);
                consider(mid - n * h);
            }
        }
        // none found (cannot happen with two or more placed, but to be safe): at the right of everything
        let c = best.unwrap_or_else(|| {
            let right = (0..i).map(|k| at[k].x + radii[k]).fold(0.0, f32::max);
            pos2(right + r + GAP, 0.0)
        });
        at.push(c);
    }
    at
}

/// Draws the chart `h` high; `tell` says a value (e.g. "12 runs").
#[allow(clippy::too_many_arguments)]
pub fn bubbles(
    ui: &mut Ui,
    p: &Palette,
    icons: &mut crate::icons::Icons,
    data: &lg_gamedata::GameData,
    id: &str,
    parts: &[Bubble],
    h: f32,
    tell: &dyn Fn(f64) -> String,
) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    let mut order: Vec<usize> = (0..parts.len()).filter(|i| parts[*i].value > 0.0).collect();
    order.sort_by(|a, b| parts[*b].value.total_cmp(&parts[*a].value));
    if order.is_empty() {
        return;
    }
    // area as the value: the radius its square root (the biggest 1)
    let top = parts[order[0]].value;
    let radii: Vec<f32> = order.iter().map(|i| (parts[*i].value / top).sqrt() as f32).collect();
    // an oval as wide as the room is (a circle in a square room, at most three times as wide as high)
    let at = pack(&radii, (rect.width() / h * 0.65).clamp(1.0, 3.0));
    // the pack scaled to fit, centred
    let (mut lo, mut hi) = (pos2(f32::MAX, f32::MAX), pos2(f32::MIN, f32::MIN));
    for (c, r) in at.iter().zip(&radii) {
        lo = lo.min(*c - vec2(*r, *r));
        hi = hi.max(*c + vec2(*r, *r));
    }
    // room kept at the edges for the bubbles that swell there
    let room = rect.shrink(6.0);
    let scale = (room.width() / (hi.x - lo.x)).min(room.height() / (hi.y - lo.y)) / (1.0 + SWELL * 0.6);
    let mid = lo + (hi - lo) / 2.0;
    let place = |c: Pos2| room.center() + (c - mid) * scale;
    let painter = ui.painter_at(rect);
    let hover = resp.hover_pos();
    let tones = tones(p);
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    // each bubble's swell, eased towards how near the pointer is (measured from where it rests, so the pushing below
    // does not feed back)
    let n = order.len();
    let home: Vec<Pos2> = (0..n).map(|k| place(at[k])).collect();
    let mut swell = vec![0.0f32; n];
    // whether its swell has come to rest (then its picture is drawn crisp at its size; while moving, smoothly scaled)
    let mut settled = vec![true; n];
    let mut grown = vec![0.0f32; n];
    for (k, &i) in order.iter().enumerate() {
        let (c, r) = (home[k], radii[k] * scale);
        let near = hover.map_or(0.0, |q| {
            let d = q.distance(c) - r;
            // grows only while coming closer: full at its edge, no more once over it
            (1.0 - d.max(0.0) / (r * NEAR_R + NEAR_PX)).clamp(0.0, 1.0).powi(2)
        });
        let t = ui.ctx().animate_value_with_time(egui::Id::unique("bubble").with((id, i)), near, EASE_S);
        swell[k] = t;
        settled[k] = (t - near).abs() < 0.002;
        // grown: a share bigger, the small ones at least big enough to read and hit
        grown[k] = r + t * ((r * (1.0 + SWELL)).max(MIN_OPEN_R) - r);
    }
    let centres = push_apart(&home, &grown, &swell, room);
    let mut drawn: Vec<(usize, usize, Pos2, f32, f32)> = Vec::with_capacity(n); // (rank, part, centre, radius, swell)
    let mut lit: Option<(usize, Pos2, f32)> = None;
    for (k, &i) in order.iter().enumerate() {
        let (c, r) = (centres[k], grown[k]);
        // the hit: the one under the pointer, the most swollen if two touch it
        if hover.is_some_and(|q| q.distance(c) <= r)
            && lit.is_none_or(|l| swell[order.iter().position(|o| *o == l.0).unwrap_or(0)] < swell[k])
        {
            lit = Some((i, c, r));
        }
        drawn.push((k, i, c, r, swell[k]));
    }
    // the swollen ones drawn last, over their neighbours
    drawn.sort_by(|a, b| a.4.total_cmp(&b.4));
    for &(k, i, c, r, t) in &drawn {
        let base = if k == 0 { p.gold } else { tones[(k - 1) % tones.len()] };
        let on = lit.is_some_and(|l| l.0 == i);
        let fill = crate::scenery::mix(base, Color32::WHITE, 0.18 * t);
        if t > 0.02 {
            painter.circle_filled(c + vec2(0.0, 2.0 * t), r, Color32::from_black_alpha((60.0 * t) as u8));
        }
        painter.circle_filled(c, r, fill);
        // the picture, as big as fits (at most 64, growing with the bubble); the value under it in the bigger ones
        let size = (r * 1.1).min(64.0 * (1.0 + SWELL * t));
        let show_value = r >= 34.0;
        let icon_c = if show_value { c - vec2(0.0, 8.0) } else { c };
        if size >= 12.0
            && let Some(pid) = parts[i].portal
        {
            if settled[k] {
                // at rest: made at its size, on the screen's pixels (every pixel the same size, the outline even)
                if let Some((tex, _)) = icons.portal(ui.ctx(), data, pid, size.round()) {
                    let ppp = ui.ctx().pixels_per_point();
                    let [tw, th] = tex.size();
                    let room = vec2(tw as f32, th as f32) / ppp;
                    let min = ((icon_c - room / 2.0) * ppp).round() / ppp;
                    painter.image(tex.id(), Rect::from_min_size(min, room), uv, Color32::WHITE);
                }
            } else if let Some((tex, s)) = icons.portal_smooth(ui.ctx(), data, pid) {
                // growing or shrinking: the big picture scaled smoothly
                painter.image(tex.id(), Rect::from_center_size(icon_c, vec2(size, size) * s), uv, Color32::WHITE);
            }
        }
        if show_value {
            let f = egui::FontId::proportional(12.0);
            painter.text(
                icon_c + vec2(0.0, size / 2.0 + 2.0),
                egui::Align2::CENTER_TOP,
                tell(parts[i].value),
                f,
                Color32::from_black_alpha(200),
            );
        }
        if on {
            painter.circle_stroke(c, r, egui::Stroke::new(1.5, p.ink));
        }
    }
    if let Some((i, c, r)) = lit {
        let t = format!("{}: {}", parts[i].name, tell(parts[i].value));
        crate::widgets::quick_tip(ui, Rect::from_center_size(c, vec2(r * 2.0, r * 2.0)), (id, i), &t);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_circles_never_overlap() {
        let radii: Vec<f32> =
            [100.0f32, 60.0, 40.0, 33.0, 20.0, 18.0, 12.0, 9.0, 5.0, 4.0, 2.0, 1.0].iter().map(|v| (v / 100.0).sqrt()).collect();
        let at = pack(&radii, 1.0);
        for a in 0..at.len() {
            for b in a + 1..at.len() {
                assert!(at[a].distance(at[b]) >= radii[a] + radii[b] + GAP - 1e-3, "{a} and {b} overlap");
            }
        }
        // packed tightly: all within a few biggest radii of the middle
        assert!(at.iter().zip(&radii).all(|(c, r)| c.to_vec2().length() + r < 3.5));
    }
}
