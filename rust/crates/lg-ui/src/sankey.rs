//! A sankey chart: whom you play with the most. You are one bar at the left; a band flows from it to each player at
//! the right, as wide as your runs together, its colour fading from yours into theirs. Each player wears their
//! character's picture at the end of their band, with their name and runs. A player (band, bar or picture) can be
//! clicked; nothing lights up on hover.

use crate::chord::Node;
use crate::theme::Palette;
use egui::{Color32, Pos2, Rect, Sense, Ui, epaint::Mesh, pos2, vec2};

const BAR: f32 = 12.0;
const ICON: f32 = 30.0;
/// Room at the left for your picture and name, at the right for each player's picture, name and runs.
const LEFT: f32 = 92.0;
const RIGHT: f32 = 170.0;
/// How much further left every other thin band ends (room for its picture and name before the other column); every
/// band's bend is done by there.
const SHIFT: f32 = 160.0;
/// The gap between the players' bars, and how far apart their labels stand at least.
const GAP: f32 = 8.0;
const LABEL_H: f32 = 34.0;
const STEPS: usize = 32;

/// A point on a band's edge from (x0, y0) to (x1, y1): an S, level at both ends.
fn edge(x0: f32, y0: f32, x1: f32, y1: f32, t: f32) -> Pos2 {
    let u = 1.0 - t;
    let xm = (x0 + x1) / 2.0;
    // cubic with the controls level with each end, halfway across
    let x = u * u * u * x0 + 3.0 * u * u * t * xm + 3.0 * u * t * t * xm + t * t * t * x1;
    let y = u * u * u * y0 + 3.0 * u * u * t * y0 + 3.0 * u * t * t * y1 + t * t * t * y1;
    pos2(x, y)
}

#[allow(clippy::too_many_arguments)]
/// Draws the chart; a player (band, bar or label) clicked: their number.
pub fn sankey(
    ui: &mut Ui,
    p: &Palette,
    _id: &str,
    you: &Node,
    nodes: &[Node],
    values: &[u32],
    h: f32,
    what: &dyn Fn(u32) -> String,
) -> Option<usize> {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let painter = ui.painter_at(rect.expand(4.0));
    let n = nodes.len().min(values.len());
    let total: u32 = values[..n].iter().sum();
    if n == 0 || total == 0 {
        return None;
    }
    let x0 = rect.left() + LEFT;
    let x1 = rect.right() - RIGHT;
    // each player's band ends with their character right there: thick ones at the right, thin ones by turns further
    // left (the first thin after a thick one so) and at the right. Each is placed as high as it can go with no two
    // bands touching and no label over another label or over a band passing it; the scale is the biggest that fits.
    let xc = x1 - SHIFT;
    let place = |scale: f32| {
        let mut mids: Vec<f32> = Vec::with_capacity(n);
        let mut bands: Vec<f32> = Vec::with_capacity(n);
        let mut lefts: Vec<bool> = Vec::with_capacity(n);
        let mut run = 0;
        let top = rect.top() + 4.0;
        for (i, v) in values[..n].iter().enumerate() {
            let band = (*v as f32 * scale).max(1.0);
            let thin = band < LABEL_H;
            run = if thin { run + 1 } else { 0 };
            let left = thin && run % 2 == 1;
            let half = band / 2.0;
            let mut mid = top + half.max(LABEL_H / 2.0);
            for j in 0..i {
                let (mj, bj, lj) = (mids[j], bands[j] / 2.0, lefts[j]);
                let gap = if bands[j] >= LABEL_H || band >= LABEL_H { GAP } else { 2.0 };
                // the bands apart
                mid = mid.max(mj + bj + gap + half);
                if left == lj {
                    // labels in one column apart
                    mid = mid.max(mj + LABEL_H + 2.0);
                } else if left {
                    // a band at the right passes under this label
                    mid = mid.max(mj + bj + 2.0 + LABEL_H / 2.0);
                } else {
                    // this band passes under a label at the left
                    mid = mid.max(mj + LABEL_H / 2.0 + 2.0 + half);
                }
            }
            mids.push(mid);
            bands.push(band);
            lefts.push(left);
        }
        let bottom = (0..n).map(|i| mids[i] + (bands[i] / 2.0).max(LABEL_H / 2.0)).fold(top, f32::max);
        (mids, bands, lefts, bottom - top)
    };
    let room = h - 8.0;
    let (mut lo, mut hi) = (0.0f32, room / total as f32);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if place(mid).3 <= room { lo = mid } else { hi = mid }
    }
    let scale = lo;
    let (label_y, bands, lefts, _) = place(scale);
    let right: Vec<(f32, f32)> = (0..n).map(|i| (label_y[i] - bands[i] / 2.0, label_y[i] + bands[i] / 2.0)).collect();
    let ends: Vec<f32> = lefts.iter().map(|l| if *l { xc } else { x1 }).collect();
    // your bar as tall as all the flows, in the middle
    let flows: f32 = values[..n].iter().map(|v| (*v as f32 * scale).max(1.0)).sum();
    let you_top = rect.center().y - flows / 2.0;
    let room = flows;
    let mut left = Vec::with_capacity(n);
    let mut ly = you_top;
    for v in &values[..n] {
        let hh = (*v as f32 * scale).max(1.0);
        left.push((ly, ly + hh));
        ly += hh;
    }
    let label_rect =
        |i: usize| Rect::from_min_size(pos2(ends[i] + BAR + 4.0, label_y[i] - LABEL_H / 2.0), vec2(SHIFT - BAR - 8.0, LABEL_H));
    // what the pointer is on: a player (bar or label), else a band
    let mut hovered: Option<usize> = None;
    if let Some(q) = resp.hover_pos() {
        hovered = (0..n).find(|&i| {
            let (a, b) = right[i];
            let xe = ends[i];
            label_rect(i).contains(q) || (q.x >= xe - 2.0 && q.x <= xe + BAR + 2.0 && q.y >= a && q.y <= b)
        });
        if hovered.is_none() && q.x > x0 + BAR {
            hovered = (0..n).rev().find(|&i| {
                if q.x >= ends[i] {
                    return false;
                }
                if q.x >= xc {
                    return q.y >= right[i].0 && q.y <= right[i].1;
                }
                // the edge's x is close to linear in t: a few steps refine it
                let mut s = ((q.x - x0 - BAR) / (xc - x0 - BAR)).clamp(0.0, 1.0);
                for _ in 0..4 {
                    let px = edge(x0 + BAR, 0.0, xc, 0.0, s).x;
                    s = (s + (q.x - px) / (xc - x0 - BAR)).clamp(0.0, 1.0);
                }
                let top = edge(x0 + BAR, left[i].0, xc, right[i].0, s).y;
                let bot = edge(x0 + BAR, left[i].1, xc, right[i].1, s).y;
                q.y >= top && q.y <= bot
            });
        }
    }
    // not lit up on hover: only clickable
    let mut mesh = Mesh::default();
    for i in 0..n {
        let alpha = 0.65;
        let base = mesh.vertices.len() as u32;
        // the bend done before the labels at the left, then straight on (to the right ones)
        let length = ends[i] - x0 - BAR;
        let tint = |x: f32| {
            let t = ((x - x0 - BAR) / length).clamp(0.0, 1.0);
            crate::radar::mix(you.colour, nodes[i].colour, t * t * (3.0 - 2.0 * t)).gamma_multiply(alpha)
        };
        let mut steps = STEPS as u32;
        for k in 0..=STEPS {
            let t = k as f32 / STEPS as f32;
            let (a, b) = (edge(x0 + BAR, left[i].0, xc, right[i].0, t), edge(x0 + BAR, left[i].1, xc, right[i].1, t));
            let colour = tint(a.x);
            mesh.colored_vertex(a, colour);
            mesh.colored_vertex(b, colour);
        }
        if ends[i] > xc + 1.0 {
            for k in 1..=8 {
                let x = xc + (ends[i] - xc) * k as f32 / 8.0;
                mesh.colored_vertex(pos2(x, right[i].0), tint(x));
                mesh.colored_vertex(pos2(x, right[i].1), tint(x));
            }
            steps += 8;
        }
        for k in 0..steps {
            let (a, b, c, d) = (base + 2 * k, base + 2 * k + 1, base + 2 * k + 2, base + 2 * k + 3);
            mesh.add_triangle(a, b, d);
            mesh.add_triangle(a, d, c);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
    // your bar and the players' bars
    painter.rect_filled(Rect::from_min_max(pos2(x0, you_top), pos2(x0 + BAR, you_top + room)), 3.0, you.colour);
    for i in 0..n {
        painter.rect_filled(Rect::from_min_max(pos2(ends[i], right[i].0), pos2(ends[i] + BAR, right[i].1)), 2.0, nodes[i].colour);
    }
    // you at the left
    let f = egui::FontId::proportional(13.0);
    let yc = rect.center().y;
    let icon_at = |painter: &egui::Painter, node: &Node, c: Pos2, size: f32| match &node.icon {
        Some(tex) => {
            painter.image(tex.id(), Rect::from_center_size(c, vec2(size, size)), crate::detail::uv(), Color32::WHITE);
        }
        None => {
            painter.circle_filled(c, size / 3.0, node.colour);
        }
    };
    icon_at(&painter, you, pos2(x0 - 8.0 - ICON / 2.0, yc - 10.0), ICON + 6.0);
    painter.text(pos2(x0 - 8.0 - ICON / 2.0, yc + ICON / 2.0 + 2.0), egui::Align2::CENTER_TOP, &you.name, f.clone(), p.ink);
    // each player at the right: picture, name, runs
    for (i, node) in nodes.iter().enumerate().take(n) {
        let lr = label_rect(i);
        let (ink, soft) = (p.ink, p.ink_soft);
        icon_at(&painter, node, pos2(lr.left() + 6.0 + ICON / 2.0, label_y[i]), ICON);
        let tx = lr.left() + 6.0 + ICON + 6.0;
        painter.text(pos2(tx, label_y[i] - 1.0), egui::Align2::LEFT_BOTTOM, &node.name, f.clone(), ink);
        painter.text(pos2(tx, label_y[i] + 1.0), egui::Align2::LEFT_TOP, what(values[i]), egui::FontId::proportional(11.0), soft);
    }
    if hovered.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    hovered.filter(|_| resp.clicked())
}
