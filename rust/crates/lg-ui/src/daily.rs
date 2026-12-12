//! A summed stacked bar chart: one bar per day, each player a part of it as tall as their count that day, the day's
//! total on top. Hovering a day lists who played how much.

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
    let col = plot.width() / days as f32;
    let bar_w = (col * 0.7).clamp(3.0, 28.0);
    // a date under every few days, so they do not run into each other
    let every = ((46.0 / col).ceil() as usize).max(1);
    let date = |d: usize| {
        let (_, m, day, ..) = zone.fields(first + d as i64 * 86_400_000 + 43_200_000);
        format!("{day} {}", MONTHS[(m as usize).clamp(1, 12) - 1])
    };
    let hover = ui.rect_contains_pointer(plot.expand2(vec2(0.0, 18.0))).then(|| ui.ctx().pointer_hover_pos()).flatten();
    for d in 0..days {
        let cx = plot.left() + (d as f32 + 0.5) * col;
        let on = hover.is_some_and(|q| (q.x - cx).abs() <= col / 2.0);
        if on {
            painter.rect_filled(
                Rect::from_min_max(pos2(cx - col / 2.0, plot.top()), pos2(cx + col / 2.0, plot.bottom())),
                0.0,
                p.gold.gamma_multiply(0.07),
            );
        }
        // the players stacked from the bottom, the most active lowest; a thin gap between them
        let mut v = 0.0;
        let parts: Vec<&Series> = series.iter().filter(|s| s.counts.get(d).copied().unwrap_or(0) > 0).collect();
        for (k, s) in parts.iter().enumerate() {
            let n = s.counts[d] as f32;
            let (y0, y1) = (y(v), y(v + n));
            let r = Rect::from_min_max(pos2(cx - bar_w / 2.0, y1), pos2(cx + bar_w / 2.0, y0 - if k > 0 { 1.0 } else { 0.0 }));
            let round = if k + 1 == parts.len() { egui::CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 } } else { egui::CornerRadius::ZERO };
            painter.rect_filled(r, round, if on { crate::radar::mix(s.colour, Color32::WHITE, 0.15) } else { s.colour });
            v += n;
        }
        // the day's total on top
        if totals[d] > 0 && col >= 16.0 {
            painter.text(pos2(cx, y(v) - 3.0), Align2::CENTER_BOTTOM, totals[d].to_string(), f.clone(), p.ink_soft);
        }
        if d % every == (days - 1) % every {
            crate::jtext::draw(&painter, pos2(cx, plot.bottom() + 5.0), Align2::CENTER_TOP, &date(d), &small, p.ink_soft);
        }
        if on {
            let mut lines: Vec<String> = vec![format!("{}: {} dungeons", date(d), totals[d])];
            let mut who: Vec<(&str, u32)> = parts.iter().map(|s| (s.name.as_str(), s.counts[d])).collect();
            who.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            lines.extend(who.iter().map(|(n, c)| format!("{n}: {c}")));
            crate::widgets::quick_tip(
                ui,
                Rect::from_min_max(pos2(cx - col / 2.0, plot.top()), pos2(cx + col / 2.0, plot.bottom())),
                (id, d),
                &lines.join("\n"),
            );
        }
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
