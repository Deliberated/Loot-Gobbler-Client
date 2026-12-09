//! A line chart: one series of points left to right, its line running dark gold to gold, a dot on each point; the y
//! axis on a nice range with recessive grid lines, the x axis labelled under the points (thinned out when crowded).
//! Hovering near a point lights it and tells its words. Each point has a slot of its own; past [`SLOTS`] the
//! chart scrolls sideways.

use crate::theme::Palette;
use crate::widgets;
use egui::{Align2, Pos2, Sense, Ui, pos2, vec2};

use crate::radar::mix;

/// A point: its label under the x axis, its value, its words in the hover.
pub struct Point {
    pub label: String,
    pub value: f64,
    pub tip: String,
    /// A forecast, not yet a point of its own: drawn hollow, joined to the one before by a dashed line.
    pub forecast: bool,
}

/// A range around `lo..hi` that starts and ends on whole steps, and the step (1, or 0.5 for a narrow range).
fn nice(lo: f64, hi: f64) -> (f64, f64, f64) {
    let step = if hi - lo < 1.5 { 0.5 } else { 1.0 };
    let lo = ((lo - step * 0.5) / step).floor() * step;
    let hi = ((hi + step * 0.5) / step).ceil() * step;
    (lo.max(0.0), hi, step)
}

/// Points the chart has room for; fewer stand where they would on a full chart, from the left.
pub const SLOTS: usize = 20;
/// Room at each end of the plot, for the markers of the points scrolled out of view.
const END: f32 = 34.0;

/// The chart `h` tall, as wide as there is room; `fmt` writes a value on the y axis. Each point has its own slot,
/// [`SLOTS`] of them over the width: fewer points fill the slots from the left, more scroll sideways (drag, or the
/// sideways wheel), opening on the newest. The points out of view are shown at each end as one hollow marker at
/// the height of their average.
///
/// Hovering a point lights it with a glow behind; `detail`, when given, draws its hover (else its `tip`).
/// Gives the point clicked, if any.
pub fn line_chart(
    ui: &mut Ui,
    p: &Palette,
    id: &str,
    points: &[Point],
    h: f32,
    fmt: &dyn Fn(f64) -> String,
    detail: Option<&dyn Fn(&mut Ui, usize)>,
) -> Option<usize> {
    let w = ui.available_width();
    let n = points.len();
    let more = n.saturating_sub(SLOTS) as f32;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), if more > 0.0 { Sense::click_and_drag() } else { Sense::click() });
    if n == 0 {
        return None;
    }
    let painter = ui.painter_at(rect.expand(6.0));
    let font = widgets::small();
    // the range from every point, so it holds still while scrolling
    let (lo, hi, step) = nice(
        points.iter().map(|x| x.value).fold(f64::MAX, f64::min),
        points.iter().map(|x| x.value).fold(f64::MIN, f64::max),
    );
    let label_w = [lo, hi].iter().map(|v| crate::jtext::width(&painter, &fmt(*v), &font)).fold(0.0f32, f32::max);
    let label_h = crate::jtext::height(&painter, &font);
    let (x0, x1) = (rect.left() + label_w + 12.0, rect.right() - 16.0);
    let spacing = (x1 - x0 - 2.0 * END) / (SLOTS - 1) as f32;
    // x labels wider than a slot turn aslant, each ending at its point, so every point keeps its label
    let widest = points.iter().map(|x| crate::jtext::width(&painter, &x.label, &font)).fold(0.0f32, f32::max) + 10.0;
    let slant = widest > spacing;
    let (sin, cos) = SLANT.sin_cos();
    let under = if slant { (widest - 10.0) * sin + label_h * cos } else { label_h };
    let plot = egui::Rect::from_min_max(pos2(x0, rect.top() + 8.0), pos2(x1, rect.bottom() - under - 10.0));
    let y_of = |v: f64| plot.bottom() - ((v - lo) / (hi - lo).max(1e-9)) as f32 * plot.height();

    // how far back from the newest, in points: dragging and the sideways wheel move it, letting go settles on a point
    let key = ui.make_persistent_id(("line-chart-back", id));
    let mut back: f32 = ui.data(|d| d.get_temp(key)).unwrap_or(0.0);
    let dragging = resp.dragged();
    if more > 0.0 {
        if dragging {
            back += resp.drag_delta().x / spacing;
        }
        if resp.hovered() {
            back += ui.input(|i| i.smooth_scroll_delta.x) / spacing;
        }
        back = back.clamp(0.0, more);
        if !dragging {
            back = back.round();
        }
        ui.data_mut(|d| d.insert_temp(key, back));
        if resp.hovered() {
            ui.ctx().set_cursor_icon(if dragging { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
        }
    }
    let shown = ui.ctx().animate_value_with_time(key.with("shown"), back, if dragging { 0.0 } else { 0.15 });
    // the first slot's point, fractional while moving
    let start = (more - shown).max(0.0);
    let x_of = |i: usize| plot.left() + END + (i as f32 - start) * spacing;
    let in_view = |i: usize| {
        let x = x_of(i);
        x >= plot.left() + END - 0.5 && x <= plot.right() - END + 0.5
    };

    // grid and y labels
    let mut v = lo;
    while v <= hi + 1e-9 {
        let y = y_of(v);
        painter.line_segment([pos2(plot.left(), y), pos2(plot.right(), y)], egui::Stroke::new(1.0, p.line.gamma_multiply(0.6)));
        crate::jtext::draw(&painter, pos2(plot.left() - 8.0, y), Align2::RIGHT_CENTER, &fmt(v), &font, p.ink_muted);
        v += step;
    }
    // the axes
    let axis = egui::Stroke::new(2.0, p.ink_muted);
    painter.line_segment([plot.left_top(), plot.left_bottom()], axis);
    painter.line_segment([plot.left_bottom(), plot.right_bottom()], axis);

    let visible: Vec<usize> = (0..n).filter(|i| in_view(*i)).collect();
    // x labels: level under their points, or aslant ending at them; thinned out only when even aslant they would
    // touch (the same points labelled wherever the chart is scrolled)
    let every = if slant { ((label_h * 0.6) / (spacing * sin).max(1.0)).ceil() as usize } else { 1 }.max(1);
    for &i in &visible {
        if i % every == 0 {
            if slant {
                slanted(&painter, pos2(x_of(i) + 4.0, plot.bottom() + 6.0), &points[i].label, &font, p.ink_muted);
            } else {
                crate::jtext::draw(&painter, pos2(x_of(i), plot.bottom() + 6.0), Align2::CENTER_TOP, &points[i].label, &font, p.ink_muted);
            }
        }
    }

    // the points out of view at each end: one marker each, at their average
    let edge = |range: std::ops::Range<usize>, x: f32| -> Option<(Pos2, String)> {
        // a forecast out of view is no point to average in
        let range = range.start..range.end.min(points.iter().rposition(|q| !q.forecast).map_or(0, |k| k + 1)).max(range.start);
        if range.is_empty() {
            return None;
        }
        let avg = points[range.clone()].iter().map(|q| q.value).sum::<f64>() / range.len() as f64;
        let first = &points[range.start].label;
        let last = &points[range.end - 1].label;
        let words = if range.len() == 1 {
            format!("1 earlier point out of view ({last} ago): {}", fmt(avg))
        } else {
            format!("{} points out of view ({first} to {last} ago): average {}", range.len(), fmt(avg))
        };
        Some((pos2(x, y_of(avg)), words))
    };
    let (first, last) = (visible.first().copied().unwrap_or(0), visible.last().copied().unwrap_or(n - 1));
    let left = edge(0..first, plot.left() + END * 0.4);
    let right = edge(last + 1..n, plot.right() - END * 0.4).map(|(q, t)| (q, t.replacen("earlier", "later", 1)));

    // the line, dark gold to gold, then the dots
    let colour = |i: usize| if n == 1 { p.gold } else { mix(p.gold_dark, p.gold, i as f32 / (n - 1) as f32) };
    let line = |a: Pos2, b: Pos2, c| painter.line_segment([a, b], egui::Stroke::new(2.5, c));
    for pair in visible.windows(2) {
        let (a, b) = (pos2(x_of(pair[0]), y_of(points[pair[0]].value)), pos2(x_of(pair[1]), y_of(points[pair[1]].value)));
        if points[pair[1]].forecast {
            dashed(&painter, a, b, egui::Stroke::new(2.5, p.gold));
        } else {
            line(a, b, mix(colour(pair[0]), colour(pair[1]), 0.5));
        }
    }
    let faint = egui::Stroke::new(1.5, p.ink_muted.gamma_multiply(0.7));
    if let Some((q, _)) = &left {
        dashed(&painter, *q, pos2(x_of(first), y_of(points[first].value)), faint);
    }
    if let Some((q, _)) = &right {
        dashed(&painter, pos2(x_of(last), y_of(points[last].value)), *q, faint);
    }

    // the hover: the nearest dot or end marker
    let mut targets: Vec<(Pos2, Option<usize>)> = visible.iter().map(|&i| (pos2(x_of(i), y_of(points[i].value)), Some(i))).collect();
    targets.extend(left.iter().chain(right.iter()).map(|(q, _)| (*q, None)));
    let lit = resp
        .hover_pos()
        .filter(|h| !dragging && plot.expand(12.0).contains(*h))
        .and_then(|h| targets.iter().min_by(|a, b| (a.0.x - h.x).abs().total_cmp(&(b.0.x - h.x).abs())).copied());
    // the lit point glows from behind, rising and fading
    for &i in &visible {
        let q = pos2(x_of(i), y_of(points[i].value));
        let glow = ui.ctx().animate_bool_with_time(key.with(("glow", i)), lit.is_some_and(|(_, w)| w == Some(i)), 0.2);
        if glow > 0.01 {
            crate::radar::mist(&painter, q, 22.0, p.gold, glow);
        }
    }
    for &i in &visible {
        let q = pos2(x_of(i), y_of(points[i].value));
        let r = if lit.is_some_and(|(at, _)| at == q) { 7.0 } else { 5.0 };
        if points[i].forecast {
            painter.circle(q, r, p.paper, egui::Stroke::new(2.0, p.gold));
        } else {
            painter.circle(q, r, colour(i), egui::Stroke::new(2.0, p.paper));
        }
    }
    for (q, _) in left.iter().chain(right.iter()) {
        let r = if lit.is_some_and(|(at, _)| at == *q) { 7.0 } else { 5.0 };
        painter.circle(*q, r, p.paper, egui::Stroke::new(2.0, p.ink_muted));
    }
    // with `detail`: a box right above the lit point (below it when the point is high), as the fame graph's open
    // stacks look, fading in and out
    // each point its own box: moving from one to the next, the old one folds back into its point as the new one
    // opens out of its own
    if let Some(draw) = detail {
        let on = lit.and_then(|(_, w)| w);
        for i in 0..n {
            let t = ui.ctx().animate_bool_with_time(key.with(("box", i)), on == Some(i), 0.18);
            if t <= 0.0 || !in_view(i) {
                continue;
            }
            let q = pos2(x_of(i), y_of(points[i].value));
            let above = q.y > plot.top() + plot.height() * 0.4;
            let (anchor, pivot) = if above { (q - vec2(0.0, 20.0), Align2::CENTER_BOTTOM) } else { (q + vec2(0.0, 20.0), Align2::CENTER_TOP) };
            let ground = egui::Color32::from_rgb(p.header.r(), p.header.g(), p.header.b());
            // it opens out of the point and closes back into it: growing from under half its size as it fades in, eased
            let e = 1.0 - (1.0 - t) * (1.0 - t);
            let scale = 0.4 + 0.6 * e;
            let grow = egui::emath::TSTransform::from_translation(q.to_vec2())
                * egui::emath::TSTransform::from_scaling(scale)
                * egui::emath::TSTransform::from_translation(-q.to_vec2());
            let area = key.with(("box-area", i));
            ui.ctx().set_transform_layer(egui::LayerId::new(egui::Order::Tooltip, area), grow);
            if t < 1.0 {
                ui.ctx().request_repaint();
            }
            egui::Area::new(area)
                .order(egui::Order::Tooltip)
                .fixed_pos(anchor)
                .pivot(pivot)
                .interactable(false)
                .show(ui.ctx(), |ui| {
                    ui.set_opacity(e);
                    egui::Frame::new()
                        .fill(ground)
                        .stroke(egui::Stroke::new(1.0, p.gold.gamma_multiply(0.6)))
                        .corner_radius(6.0)
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
                            draw(ui, i);
                        });
                });
        }
    }
    if let Some((q, which)) = lit {
        match (which, detail) {
            (Some(_), Some(_)) => {}
            (Some(i), None) => widgets::quick_tip(ui, rect, ("line-chart", id), &points[i].tip),
            (None, _) => {
                let words = left.iter().chain(right.iter()).find(|(at, _)| *at == q).map(|(_, t)| t.clone()).unwrap_or_default();
                widgets::quick_tip(ui, rect, ("line-chart", id), &words);
            }
        }
    }
    if detail.is_some() && lit.is_some_and(|(_, w)| w.is_some()) && !dragging {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    // a click on the chart picks the point nearest it
    if resp.clicked() { lit.and_then(|(_, w)| w) } else { None }
}

/// How far x labels turn when they are wider than a slot (radians; rising to the right).
const SLANT: f32 = 0.7;

/// `t` aslant, rising to the right at [`SLANT`], its top right corner at `end`.
fn slanted(painter: &egui::Painter, end: Pos2, t: &str, font: &egui::FontId, colour: egui::Color32) {
    let (sin, cos) = SLANT.sin_cos();
    let w = crate::jtext::width(painter, t, font);
    // along the text's line, and down its height, after the turn
    let along = vec2(cos, -sin);
    let start = end - along * w;
    let mut x = 0.0;
    for c in t.chars() {
        let g = painter.layout_no_wrap(c.to_string(), font.clone(), colour);
        let a = g.size().x.round();
        painter.add(egui::epaint::TextShape::new(start + along * x, g, colour).with_angle(-SLANT));
        x += a;
    }
}

/// A dashed line from `a` to `b`.
fn dashed(painter: &egui::Painter, a: Pos2, b: Pos2, stroke: egui::Stroke) {
    let len = (b - a).length();
    if len < 1.0 {
        return;
    }
    let dir = (b - a) / len;
    let mut t = 0.0;
    while t < len {
        painter.line_segment([a + dir * t, a + dir * (t + 4.0).min(len)], stroke);
        t += 8.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_on_whole_steps() {
        assert_eq!(nice(5.8, 6.6), (5.5, 7.0, 0.5));
        assert_eq!(nice(3.2, 7.9), (2.0, 9.0, 1.0));
        assert_eq!(nice(0.1, 0.4), (0.0, 1.0, 0.5));
    }
}
