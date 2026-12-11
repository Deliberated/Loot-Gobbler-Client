//! A radar chart: one series over 3 or more axes on one scale (0 to the largest value), its rings and spokes
//! recessive, the shape filled softly in the app's gold with a dark-gold-to-gold outline and a dot on each axis;
//! hovering near an axis tells its value; an icon grows as the pointer comes near, and on it its point on the
//! shape lights up with a gold glow.

use crate::theme::Palette;
use crate::widgets;
use egui::{Color32, Pos2, Sense, Ui, epaint::Mesh, pos2, vec2};

const RINGS: usize = 4;
/// A label longer than this is cut, its full name in the hover.
const LABEL_CHARS: usize = 16;

pub(crate) fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

fn short(name: &str) -> String {
    if name.chars().count() <= LABEL_CHARS {
        return name.to_string();
    }
    let cut: String = name.chars().take(LABEL_CHARS - 1).collect();
    format!("{}…", cut.trim_end())
}

/// The picture an axis wears instead of its name, at most this big.
const ICON: f32 = 36.0;

/// An axis: its name (in the hover; outside the rings when it has no icon), value, and icon with how much bigger than
/// [`ICON`] it is drawn (a portal's boost; 1 otherwise).
pub struct Axis {
    pub name: String,
    pub value: f64,
    pub icon: Option<(egui::TextureHandle, f32)>,
}

/// The mist's full reach around an icon's centre.
const MIST_R: f32 = ICON * 0.95;
/// How strong a mist is just outside its icon (1 on the icon), and how strong a mist that is on is at least: it starts
/// where it can already be seen behind the icon.
const NEAR_GLOW: f32 = 0.8;
const MIN_GLOW: f32 = 0.35;
/// How much bigger an icon grows with the pointer on it.
const GROW: f32 = 0.35;
/// How long the mist takes to rise or fade (s).
const GLOW_S: f32 = 0.3;

/// The mist of something the pointer may come near: `dist` from its centre, full within `inner`, nothing beyond
/// `reach` (between them it falls off evenly with the distance). Animated: it glows up when the pointer comes in reach
/// and fades out when it leaves. Gives (how strong, how big: 0 to 1); strength 0: none.
pub(crate) fn proximity_glow(ui: &Ui, id: egui::Id, dist: Option<f32>, inner: f32, reach: f32) -> (f32, f32) {
    let level = match dist {
        Some(d) if d <= inner => 1.0,
        Some(d) => NEAR_GLOW * (1.0 - (d - inner) / (reach - inner).max(1.0)).clamp(0.0, 1.0),
        None => 0.0,
    };
    let shown = ui.ctx().animate_bool_with_time(id.with("on"), level > 0.0, GLOW_S);
    let size = ui.ctx().animate_value_with_time(id.with("level"), level, GLOW_S);
    (shown * (MIN_GLOW + (1.0 - MIN_GLOW) * size), size)
}

/// A soft round glow behind an icon: `colour` strongest in the middle, fading out to nothing at `radius`; `strength`
/// 0 to 1.
pub(crate) fn mist(painter: &egui::Painter, c: Pos2, radius: f32, colour: Color32, strength: f32) {
    const STEPS: usize = 48;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(c, colour.gamma_multiply(0.7 * strength));
    for k in 0..STEPS {
        let a = k as f32 * std::f32::consts::TAU / STEPS as f32;
        let (s, co) = a.sin_cos();
        let (r, rm) = (radius, radius * 0.5);
        mesh.colored_vertex(pos2(c.x + rm * co, c.y + rm * s), colour.gamma_multiply(0.4 * strength));
        mesh.colored_vertex(pos2(c.x + r * co, c.y + r * s), Color32::TRANSPARENT);
    }
    for k in 0..STEPS {
        let (mid, out) = (1 + 2 * k as u32, 2 + 2 * k as u32);
        let (mid2, out2) = (1 + 2 * ((k + 1) % STEPS) as u32, 2 + 2 * ((k + 1) % STEPS) as u32);
        mesh.add_triangle(0, mid, mid2);
        mesh.add_triangle(mid, out, out2);
        mesh.add_triangle(mid, out2, mid2);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// The chart `size` tall, as wide as there is room: `axes` clockwise from the top, `tell` the words for an axis's
/// value in the hover. Fewer than 3 axes draw nothing.
pub fn radar(ui: &mut Ui, p: &Palette, id: &str, axes: &[Axis], size: f32, tell: &dyn Fn(f64) -> String) {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, size), Sense::hover());
    let n = axes.len();
    if n < 3 {
        return;
    }
    // not clipped to the chart: the mist around an icon may reach past it
    let painter = ui.painter().clone();
    let font = widgets::small();
    // room around the rings for the labels
    let label_w = axes
        .iter()
        .map(|a| if a.icon.is_some() { ICON } else { crate::jtext::width(&painter, &short(&a.name), &font) })
        .fold(0.0f32, f32::max);
    let label_h = if axes.iter().all(|a| a.icon.is_some()) { ICON } else { 20.0 };
    // with icons: room for the whole mist around the top and bottom ones
    let label_room = if label_h >= ICON { ICON / 2.0 + 6.0 + MIST_R } else { label_h + 8.0 };
    let r = ((size / 2.0) - label_room).min(w / 2.0 - label_w - 10.0).max(30.0);
    let c = rect.center();
    let max = axes.iter().map(|a| a.value).fold(0.0f64, f64::max).max(1e-9);
    let at = |i: usize, k: f32| -> Pos2 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / n as f32;
        pos2(c.x + k * r * a.cos(), c.y + k * r * a.sin())
    };
    // the axis nearest the pointer, when over the chart
    let lit = resp.hover_pos().filter(|h| h.distance(c) <= r + ICON + 12.0).map(|h| {
        let a = (h.y - c.y).atan2(h.x - c.x) + std::f32::consts::FRAC_PI_2;
        let step = std::f32::consts::TAU / n as f32;
        ((a.rem_euclid(std::f32::consts::TAU) / step).round() as usize) % n
    });
    // rings and spokes
    let grid = egui::Stroke::new(1.0, p.line);
    for ring in 1..=RINGS {
        let k = ring as f32 / RINGS as f32;
        let pts: Vec<Pos2> = (0..n).map(|i| at(i, k)).collect();
        painter.add(egui::Shape::closed_line(pts, grid));
    }
    for i in 0..n {
        painter.line_segment([c, at(i, 1.0)], grid);
    }
    // the shape: a fan of triangles from the middle (it need not be convex), then its outline and dots
    let pts: Vec<Pos2> = axes.iter().enumerate().map(|(i, a)| at(i, (a.value / max) as f32)).collect();
    let colour = |i: usize| mix(p.gold_dark, p.gold, i as f32 / (n - 1) as f32);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(c, p.gold.gamma_multiply(0.18));
    for (i, q) in pts.iter().enumerate() {
        mesh.colored_vertex(*q, colour(i).gamma_multiply(0.3));
    }
    for i in 0..n {
        mesh.add_triangle(0, 1 + i as u32, 1 + ((i + 1) % n) as u32);
    }
    painter.add(egui::Shape::mesh(mesh));
    for i in 0..n {
        let j = (i + 1) % n;
        painter.line_segment([pts[i], pts[j]], egui::Stroke::new(2.0, mix(colour(i), colour(j), 0.5)));
    }
    // each icon grows as the pointer comes near it (from 2/3 of the way from the next icon), and on the icon
    // itself a glow rises behind it and its point on the shape lights up
    let icon_ring = r + ICON / 2.0 + 6.0;
    let near = (2.0 / 3.0 * 2.0 * icon_ring * (std::f32::consts::PI / n as f32).sin()).max(ICON / 2.0 + 4.0);
    let on_icon = ICON / 2.0 + 2.0;
    let hover = ui.ctx().pointer_hover_pos();
    let states: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            if axes[i].icon.is_none() {
                return (0.0, 0.0);
            }
            let o = at(i, 1.0);
            let mid = o + (o - c).normalized() * (ICON / 2.0 + 6.0);
            let d = hover.map(|h| h.distance(mid));
            let close =
                d.map_or(0.0, |d| if d <= on_icon { 1.0 } else { (1.0 - (d - on_icon) / (near - on_icon).max(1.0)).clamp(0.0, 1.0) });
            let key = ui.scope_id().with(("radar-icon", id, i));
            let grow = ui.ctx().animate_value_with_time(key.with("grow"), close, 0.15);
            let glow = ui.ctx().animate_bool_with_time(key.with("glow"), d.is_some_and(|d| d <= on_icon), GLOW_S);
            (grow, glow)
        })
        .collect();
    for (i, q) in pts.iter().enumerate() {
        let glow = states[i].1;
        if glow > 0.01 {
            mist(&painter, *q, 18.0, p.gold, glow);
        }
        painter.circle(*q, 4.0 + 3.0 * glow, mix(colour(i), p.gold, glow), egui::Stroke::new(2.0, p.paper));
    }
    // the labels just outside the rings, pushed away from the middle by where they stand: the icon, else the name
    for (i, axis) in axes.iter().enumerate() {
        let o = at(i, 1.0);
        let d = (o - c).normalized();
        if let Some((t, k)) = &axis.icon {
            let mid = o + d * (ICON / 2.0 + 6.0);
            let room = egui::Rect::from_center_size(mid, vec2(ICON, ICON));
            let grow = states[i].0;
            let uv = egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            painter.image(t.id(), egui::Rect::from_center_size(mid, room.size() * *k * (1.0 + GROW * grow)), uv, Color32::WHITE);
            continue;
        }
        let anchor = egui::Align2([
            if d.x > 0.3 {
                egui::Align::Min
            } else if d.x < -0.3 {
                egui::Align::Max
            } else {
                egui::Align::Center
            },
            if d.y > 0.3 {
                egui::Align::Min
            } else if d.y < -0.3 {
                egui::Align::Max
            } else {
                egui::Align::Center
            },
        ]);
        let colour = if lit == Some(i) { p.ink } else { p.ink_soft };
        crate::jtext::draw(&painter, o + d * 10.0, anchor, &short(&axis.name), &font, colour);
    }
    if let Some(i) = lit {
        let a = &axes[i];
        widgets::quick_tip(ui, rect, ("radar", id), &format!("{}: {}", a.name, tell(a.value)));
    }
}
