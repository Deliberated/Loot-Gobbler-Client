//! A proportional area chart: each part a bubble as big (in area) as its value, packed around the biggest in the
//! middle. The biggest stands out in gold, the rest share one colour; each wears its picture, the bigger ones their
//! value too. Hovering one tells its name and value.

use crate::theme::Palette;
use egui::{Color32, Pos2, Rect, Sense, TextureHandle, Ui, pos2, vec2};

pub struct Bubble {
    pub name: String,
    pub value: f64,
    /// Its picture, and how much of the picture's room it should fill.
    pub icon: Option<(TextureHandle, f32)>,
}

/// The gap kept between two bubbles (in the packing's own units, before scaling).
const GAP: f32 = 0.06;
/// The rest's colour (the most in gold).
const REST: Color32 = Color32::from_rgb(0x3F, 0xB8, 0xAF);

/// Circles of the radii given (the biggest first), packed: each placed where it touches two placed ones (or the first
/// one) nearest the middle without overlapping any. Their centres, around (0, 0).
fn pack(radii: &[f32]) -> Vec<Pos2> {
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
            if free(c) && best.is_none_or(|b| c.to_vec2().length() < b.to_vec2().length()) {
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
pub fn bubbles(ui: &mut Ui, p: &Palette, id: &str, parts: &[Bubble], h: f32, tell: &dyn Fn(f64) -> String) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    let mut order: Vec<usize> = (0..parts.len()).filter(|i| parts[*i].value > 0.0).collect();
    order.sort_by(|a, b| parts[*b].value.total_cmp(&parts[*a].value));
    if order.is_empty() {
        return;
    }
    // area as the value: the radius its square root (the biggest 1)
    let top = parts[order[0]].value;
    let radii: Vec<f32> = order.iter().map(|i| (parts[*i].value / top).sqrt() as f32).collect();
    let at = pack(&radii);
    // the pack scaled to fit, centred
    let (mut lo, mut hi) = (pos2(f32::MAX, f32::MAX), pos2(f32::MIN, f32::MIN));
    for (c, r) in at.iter().zip(&radii) {
        lo = lo.min(*c - vec2(*r, *r));
        hi = hi.max(*c + vec2(*r, *r));
    }
    let room = rect.shrink(6.0);
    let scale = (room.width() / (hi.x - lo.x)).min(room.height() / (hi.y - lo.y));
    let mid = lo + (hi - lo) / 2.0;
    let place = |c: Pos2| room.center() + (c - mid) * scale;
    let painter = ui.painter_at(rect);
    let hover = resp.hover_pos();
    let mut lit: Option<(usize, Pos2, f32)> = None;
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    for (k, &i) in order.iter().enumerate() {
        let (c, r) = (place(at[k]), radii[k] * scale);
        let on = hover.is_some_and(|q| q.distance(c) <= r);
        if on {
            lit = Some((i, c, r));
        }
        let base = if k == 0 { p.gold } else { REST };
        let fill = if on { crate::radar::mix(base, Color32::WHITE, 0.2) } else { base };
        painter.circle_filled(c, r, fill);
        // the picture, as big as fits (at most 48); the value under it in the bigger ones
        let size = (r * 1.1).min(48.0);
        let show_value = r >= 34.0;
        let icon_c = if show_value { c - vec2(0.0, 8.0) } else { c };
        if size >= 12.0
            && let Some((t, s)) = &parts[i].icon
        {
            painter.image(t.id(), Rect::from_center_size(icon_c, vec2(size, size) * *s), uv, Color32::WHITE);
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
    }
    if let Some((i, c, r)) = lit {
        painter.circle_stroke(c, r, egui::Stroke::new(1.5, p.ink));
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
        let at = pack(&radii);
        for a in 0..at.len() {
            for b in a + 1..at.len() {
                assert!(at[a].distance(at[b]) >= radii[a] + radii[b] + GAP - 1e-3, "{a} and {b} overlap");
            }
        }
        // packed tightly: all within a few biggest radii of the middle
        assert!(at.iter().zip(&radii).all(|(c, r)| c.to_vec2().length() + r < 3.5));
    }
}
