//! A sankey chart: whom you play with the most. You are one bar at the left; a band flows from it to each player at
//! the right, as wide as your runs together, its colour fading from yours into theirs. Each player wears their
//! character's picture beside their bar, with their name and runs. Hovering a band or a player lights theirs and dims
//! the rest.

use crate::chord::Node;
use crate::theme::Palette;
use crate::widgets;
use egui::{Color32, Pos2, Rect, Sense, Ui, epaint::Mesh, pos2, vec2};

const BAR: f32 = 12.0;
const ICON: f32 = 30.0;
/// Room at the left for your picture and name, at the right for each player's picture, name and runs.
const LEFT: f32 = 92.0;
const RIGHT: f32 = 170.0;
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
pub fn sankey(ui: &mut Ui, p: &Palette, id: &str, you: &Node, nodes: &[Node], values: &[u32], h: f32, what: &dyn Fn(u32) -> String) -> Option<usize> {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let painter = ui.painter_at(rect.expand(4.0));
    let n = nodes.len().min(values.len());
    let total: u32 = values[..n].iter().sum();
    if n == 0 || total == 0 {
        return None;
    }
    let x0 = rect.left() + LEFT;
    let x1 = rect.right() - RIGHT;
    let room = (h - 8.0 - GAP * (n as f32 - 1.0)).max(n as f32);
    let scale = room / total as f32;
    // the players' bars, top to bottom; your bar as tall as their flows, in the middle
    let mut right = Vec::with_capacity(n);
    let mut y = rect.top() + 4.0;
    for v in &values[..n] {
        let hh = (*v as f32 * scale).max(1.0);
        right.push((y, y + hh));
        y += hh + GAP;
    }
    let you_top = rect.center().y - room / 2.0;
    let mut left = Vec::with_capacity(n);
    let mut ly = you_top;
    for (i, v) in values[..n].iter().enumerate() {
        let hh = (*v as f32 * scale).max(1.0);
        left.push((ly, ly + hh));
        ly += hh;
        let _ = i;
    }
    // the labels at their bars' middles, pushed apart where they would touch, kept inside
    let mut label_y: Vec<f32> = right.iter().map(|(a, b)| (a + b) / 2.0).collect();
    for i in 1..n {
        label_y[i] = label_y[i].max(label_y[i - 1] + LABEL_H);
    }
    let bottom = rect.bottom() - LABEL_H / 2.0;
    if label_y[n - 1] > bottom {
        label_y[n - 1] = bottom;
        for i in (0..n - 1).rev() {
            label_y[i] = label_y[i].min(label_y[i + 1] - LABEL_H);
        }
    }
    let label_rect = |i: usize| Rect::from_min_size(pos2(x1 + BAR + 4.0, label_y[i] - LABEL_H / 2.0), vec2(RIGHT - BAR - 4.0, LABEL_H));
    // what the pointer is on: a player (bar or label), else a band
    let mut hovered: Option<usize> = None;
    if let Some(q) = resp.hover_pos() {
        hovered = (0..n).find(|&i| {
            let (a, b) = right[i];
            label_rect(i).contains(q) || (q.x >= x1 - 2.0 && q.x <= x1 + BAR + 2.0 && q.y >= a && q.y <= b)
        });
        if hovered.is_none() && q.x > x0 + BAR && q.x < x1 {
            hovered = (0..n).rev().find(|&i| {
                let t = ((q.x - x0 - BAR) / (x1 - x0 - BAR)).clamp(0.0, 1.0);
                // the edge's x is close to linear in t: a few steps refine it
                let mut s = t;
                for _ in 0..4 {
                    let px = edge(x0 + BAR, 0.0, x1, 0.0, s).x;
                    s = (s + (q.x - px) / (x1 - x0 - BAR)).clamp(0.0, 1.0);
                }
                let top = edge(x0 + BAR, left[i].0, x1, right[i].0, s).y;
                let bot = edge(x0 + BAR, left[i].1, x1, right[i].1, s).y;
                q.y >= top && q.y <= bot
            });
        }
    }
    let t_hover = ui.ctx().animate_bool_with_time(ui.scope_id().with((id, "sankey-hover")), hovered.is_some(), 0.15);
    let mut mesh = Mesh::default();
    for i in 0..n {
        let lit = hovered.is_none_or(|h| h == i);
        let alpha = if hovered == Some(i) { 0.85 } else if lit { 0.6 } else { 0.6 - 0.45 * t_hover };
        let base = mesh.vertices.len() as u32;
        for k in 0..=STEPS {
            let t = k as f32 / STEPS as f32;
            let colour = crate::radar::mix(you.colour, nodes[i].colour, t * t * (3.0 - 2.0 * t)).gamma_multiply(alpha);
            mesh.colored_vertex(edge(x0 + BAR, left[i].0, x1, right[i].0, t), colour);
            mesh.colored_vertex(edge(x0 + BAR, left[i].1, x1, right[i].1, t), colour);
        }
        for k in 0..STEPS as u32 {
            let (a, b, c, d) = (base + 2 * k, base + 2 * k + 1, base + 2 * k + 2, base + 2 * k + 3);
            mesh.add_triangle(a, b, d);
            mesh.add_triangle(a, d, c);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
    // your bar and the players' bars
    painter.rect_filled(Rect::from_min_max(pos2(x0, you_top), pos2(x0 + BAR, you_top + room)), 3.0, you.colour);
    for i in 0..n {
        let lit = hovered.is_none_or(|h| h == i);
        let colour = if lit { nodes[i].colour } else { nodes[i].colour.gamma_multiply(1.0 - 0.6 * t_hover) };
        painter.rect_filled(Rect::from_min_max(pos2(x1, right[i].0), pos2(x1 + BAR, right[i].1)), 2.0, colour);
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
        let lit = hovered.is_none_or(|h| h == i);
        let (ink, soft) = if lit { (p.ink, p.ink_soft) } else { (p.ink_muted, p.ink_muted) };
        // a thin line from the bar to the label where they were pushed apart
        let mid = (right[i].0 + right[i].1) / 2.0;
        if (mid - label_y[i]).abs() > 2.0 {
            painter.line_segment([pos2(x1 + BAR + 1.0, mid), pos2(lr.left() + 2.0, label_y[i])], egui::Stroke::new(1.0, p.line));
        }
        icon_at(&painter, node, pos2(lr.left() + 6.0 + ICON / 2.0, label_y[i]), ICON);
        let tx = lr.left() + 6.0 + ICON + 6.0;
        painter.text(pos2(tx, label_y[i] - 1.0), egui::Align2::LEFT_BOTTOM, &node.name, f.clone(), ink);
        painter.text(pos2(tx, label_y[i] + 1.0), egui::Align2::LEFT_TOP, what(values[i]), egui::FontId::proportional(11.0), soft);
    }
    if let Some(i) = hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        widgets::tip(ui, rect, (id, "sankey", i), &format!("{} and {}: {}
Click: your dungeons with them", you.name, nodes[i].name, what(values[i])));
    }
    hovered.filter(|_| resp.clicked())
}
