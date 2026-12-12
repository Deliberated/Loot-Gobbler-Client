//! A stacked area chart: each player a band as thick as their count that day, the bands stacked (the most active
//! lowest), so the top edge is the day's total. Hovering a day marks it and lists who played how much; the band under
//! the pointer lights up.

use crate::theme::Palette;
use egui::{Align2, Color32, Rect, Sense, Ui, pos2, vec2};

pub struct Series {
    pub name: String,
    pub colour: Color32,
    /// One count per day, oldest first.
    pub counts: Vec<u32>,
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const AXIS_W: f32 = 44.0;
const LABEL_H: f32 = 22.0;
const LEGEND_ROW: f32 = 22.0;

/// Draws the chart `h` high (its legend below it): `first` the first day's start (ms), `days` of them.
pub fn daily(ui: &mut Ui, p: &Palette, id: &str, zone: &lg_app::localtime::Zone, first: i64, days: usize, series: &[Series], h: f32) {
    let w = ui.available_width();
    let small = crate::widgets::small();
    let f = egui::FontId::proportional(12.0);
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let painter = ui.painter_at(rect.expand(4.0));
    if days == 0 {
        return;
    }
    let totals: Vec<u32> = (0..days).map(|d| series.iter().map(|s| s.counts.get(d).copied().unwrap_or(0)).sum()).collect();
    let top = totals.iter().copied().max().unwrap_or(0).max(1) as f32;
    // a step for the grid: 1, 2, 5, 10, 20, 50 ... with at most 5 lines
    let step = [1.0f32, 2.0, 5.0, 10.0, 20.0, 25.0, 50.0, 100.0, 200.0, 500.0].into_iter().find(|s| top / s <= 5.0).unwrap_or(1000.0);
    let max = (top / step).ceil() * step;
    let plot = Rect::from_min_max(pos2(rect.left() + AXIS_W, rect.top() + 18.0), pos2(rect.right(), rect.bottom() - LABEL_H));
    let y = |v: f32| plot.bottom() - v / max * plot.height();
    let mut g = 0.0;
    while g <= max + 1e-3 {
        painter.line_segment(
            [pos2(plot.left(), y(g)), pos2(plot.right(), y(g))],
            egui::Stroke::new(1.0, p.line.gamma_multiply(if g == 0.0 { 1.0 } else { 0.5 })),
        );
        crate::jtext::draw(&painter, pos2(plot.left() - 8.0, y(g)), Align2::RIGHT_CENTER, &format!("{g:.0}"), &small, p.ink_soft);
        g += step;
    }
    // each day a point: the first at the left edge, the last at the right
    let x = |d: usize| if days > 1 { plot.left() + d as f32 / (days - 1) as f32 * plot.width() } else { plot.center().x };
    let col = plot.width() / days.max(2).saturating_sub(1) as f32;
    // a date under every few days, so they do not run into each other
    let every = ((46.0 / col).ceil() as usize).max(1);
    let date = |d: usize| {
        let (_, m, day, ..) = zone.fields(first + d as i64 * 86_400_000 + 43_200_000);
        format!("{day} {}", MONTHS[(m as usize).clamp(1, 12) - 1])
    };
    let hover = ui.rect_contains_pointer(plot.expand2(vec2(col / 2.0, 18.0))).then(|| ui.ctx().pointer_hover_pos()).flatten();
    let on = hover.map(|q| (((q.x - plot.left()) / col).round().max(0.0) as usize).min(days - 1));
    // each band's lower and upper edge per day
    let count = |s: &Series, d: usize| s.counts.get(d).copied().unwrap_or(0) as f32;
    let mut below = vec![0.0f32; days];
    let mut bands: Vec<(Vec<f32>, Vec<f32>)> = Vec::with_capacity(series.len());
    for s in series {
        let above: Vec<f32> = (0..days).map(|d| below[d] + count(s, d)).collect();
        bands.push((below.clone(), above.clone()));
        below = above;
    }
    // the band under the pointer (between the day points: along the edges)
    let lit = hover.filter(|q| plot.contains(*q)).and_then(|q| {
        let t = ((q.x - plot.left()) / col).clamp(0.0, (days - 1) as f32);
        let (d0, d1) = (t.floor() as usize, (t.ceil() as usize).min(days - 1));
        let f = t - d0 as f32;
        let at = |e: &[f32]| y(e[d0] + (e[d1] - e[d0]) * f);
        bands.iter().position(|(lo, hi)| q.y <= at(lo) && q.y >= at(hi) && at(lo) - at(hi) > 0.5)
    });
    // the bands, each with a lighter top edge
    for (k, (s, (lo, hi))) in series.iter().zip(&bands).enumerate() {
        let fill = if lit == Some(k) { crate::radar::mix(s.colour, Color32::WHITE, 0.2) } else { s.colour };
        // one mesh for the band (pieces drawn one by one would show seams where they meet)
        let mut mesh = egui::Mesh::default();
        for d in 0..days {
            mesh.colored_vertex(pos2(x(d), y(lo[d])), fill);
            mesh.colored_vertex(pos2(x(d), y(hi[d])), fill);
        }
        for d in 0..days.saturating_sub(1) {
            let i = (d * 2) as u32;
            mesh.add_triangle(i, i + 2, i + 3);
            mesh.add_triangle(i, i + 3, i + 1);
        }
        painter.add(mesh);
        if days == 1 && hi[0] > lo[0] {
            painter.rect_filled(Rect::from_min_max(pos2(x(0) - 8.0, y(hi[0])), pos2(x(0) + 8.0, y(lo[0]))), 0.0, fill);
        }
        let edge: Vec<_> = (0..days).map(|d| pos2(x(d), y(hi[d]))).collect();
        painter.add(egui::Shape::line(edge, egui::Stroke::new(1.5, crate::radar::mix(fill, Color32::WHITE, 0.3))));
    }
    for d in 0..days {
        if d % every == (days - 1) % every {
            let align = if d == 0 {
                Align2::LEFT_TOP
            } else if d + 1 == days {
                Align2::RIGHT_TOP
            } else {
                Align2::CENTER_TOP
            };
            crate::jtext::draw(&painter, pos2(x(d), plot.bottom() + 5.0), align, &date(d), &small, p.ink_soft);
        }
    }
    // the day hovered: a line down, each player's top marked, who played how much
    if let Some(d) = on {
        let cx = x(d);
        painter.line_segment([pos2(cx, plot.top()), pos2(cx, plot.bottom())], egui::Stroke::new(1.0, p.ink.gamma_multiply(0.5)));
        for (s, (lo, hi)) in series.iter().zip(&bands) {
            if hi[d] > lo[d] {
                painter.circle(pos2(cx, y(hi[d])), 3.5, s.colour, egui::Stroke::new(1.5, p.ink));
            }
        }
        painter.text(pos2(cx, y(below[d]) - 8.0), Align2::CENTER_BOTTOM, below[d].to_string(), f.clone(), p.ink);
        let mut lines: Vec<String> = vec![format!("{}: {} dungeons", date(d), below[d])];
        let mut who: Vec<(&str, u32)> =
            series.iter().map(|s| (s.name.as_str(), s.counts.get(d).copied().unwrap_or(0))).filter(|w| w.1 > 0).collect();
        who.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        lines.extend(who.iter().map(|(n, c)| format!("{n}: {c}")));
        crate::widgets::quick_tip(
            ui,
            Rect::from_center_size(pos2(cx, plot.center().y), vec2(col.max(8.0), plot.height())),
            (id, d),
            &lines.join("\n"),
        );
    }
    // the legend: each player's colour and name, in rows
    let legend: Vec<&Series> = series.iter().filter(|s| s.counts.iter().any(|c| *c > 0)).collect();
    let mut x = rect.left() + AXIS_W;
    let mut rows = 1;
    let widths: Vec<f32> = legend.iter().map(|s| crate::jtext::width(&painter, &s.name, &small) + 34.0).collect();
    for wd in &widths {
        if x + wd > rect.right() {
            rows += 1;
            x = rect.left() + AXIS_W;
        }
        x += wd;
    }
    let (lr, _) = ui.allocate_exact_size(vec2(w, rows as f32 * LEGEND_ROW + 6.0), Sense::hover());
    let painter = ui.painter();
    let (mut x, mut ly) = (lr.left() + AXIS_W, lr.top() + 6.0 + LEGEND_ROW / 2.0);
    for (s, wd) in legend.iter().zip(&widths) {
        if x + wd > lr.right() {
            x = lr.left() + AXIS_W;
            ly += LEGEND_ROW;
        }
        painter.rect_filled(Rect::from_center_size(pos2(x + 6.0, ly), vec2(12.0, 12.0)), 2.0, s.colour);
        crate::jtext::draw(painter, pos2(x + 18.0, ly), Align2::LEFT_CENTER, &s.name, &small, p.ink_soft);
        x += wd;
    }
}
