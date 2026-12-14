//! A treemap in two levels: groups (each outlined in its own of the app's colours), each split into its parts by size;
//! both laid out squarified (Bruls, Huizing, van Wijk) so the boxes stay near square. Parts given a cluster (an item's
//! type in its kind) sit together in a framed box of it, with its name where there is room: a level between. A part
//! shows its icon where it has room; hovering one tells its name and value.

use crate::theme::Palette;
use crate::widgets;
use egui::{Align2, Color32, Rect, Sense, TextureHandle, Ui, pos2, vec2};

/// The gap between boxes, and a group's frame around its parts (its name above them).
const GAP: f32 = 4.0;
const HEAD: f32 = 22.0;
const ICON: f32 = 96.0;

/// A part of a group: its name, size, icon.
pub struct Part {
    pub name: String,
    pub value: f64,
    pub icon: Option<TextureHandle>,
    /// The cluster it sits in within its group ("" for none).
    pub cluster: String,
}

/// The least share of the treemap a group takes, so a small one still shows its parts.
const MIN_SHARE: f64 = 0.05;
/// A cluster's name above its parts.
const CLUSTER_HEAD: f32 = 17.0;

pub struct Group {
    pub name: String,
    pub parts: Vec<Part>,
    /// Its colour, the same wherever it stands (it follows the group, not its size).
    pub colour: Color32,
}

impl Group {
    fn total(&self) -> f64 {
        self.parts.iter().map(|p| p.value).sum()
    }
}

/// The worst aspect ratio of a row of `areas` laid along a side `side` long.
fn worst(areas: &[f64], side: f64) -> f64 {
    let sum: f64 = areas.iter().sum();
    let (min, max) = areas.iter().fold((f64::MAX, 0.0f64), |(a, b), x| (a.min(*x), b.max(*x)));
    let s2 = side * side;
    let sum2 = sum * sum;
    (s2 * max / sum2).max(sum2 / (s2 * min))
}

/// The boxes for `values` (largest first works best) filling `r`, in the values' order.
pub fn squarify(values: &[f64], r: Rect) -> Vec<Rect> {
    let total: f64 = values.iter().sum();
    let mut out = Vec::with_capacity(values.len());
    if total <= 0.0 || r.width() <= 0.0 || r.height() <= 0.0 {
        return values.iter().map(|_| Rect::from_min_size(r.min, vec2(0.0, 0.0))).collect();
    }
    let scale = f64::from(r.width()) * f64::from(r.height()) / total;
    let areas: Vec<f64> = values.iter().map(|v| v * scale).collect();
    let mut free = r;
    let mut i = 0;
    while i < areas.len() {
        let side = f64::from(free.width().min(free.height()));
        // the row grows while it gets no worse
        let mut j = i + 1;
        while j < areas.len() && worst(&areas[i..=j], side) <= worst(&areas[i..j], side) {
            j += 1;
        }
        let row = &areas[i..j];
        let sum: f64 = row.iter().sum();
        if free.width() >= free.height() {
            // a column at the left
            let w = (sum / f64::from(free.height())) as f32;
            let mut y = free.top();
            for a in row {
                let h = (*a / f64::from(w.max(1e-6))) as f32;
                out.push(Rect::from_min_size(pos2(free.left(), y), vec2(w, h)));
                y += h;
            }
            free = Rect::from_min_max(pos2(free.left() + w, free.top()), free.max);
        } else {
            // a row at the top
            let h = (sum / f64::from(free.width())) as f32;
            let mut x = free.left();
            for a in row {
                let w = (*a / f64::from(h.max(1e-6))) as f32;
                out.push(Rect::from_min_size(pos2(x, free.top()), vec2(w, h)));
                x += w;
            }
            free = Rect::from_min_max(pos2(free.left(), free.top() + h), free.max);
        }
        i = j;
    }
    out
}

/// The treemap `h` tall, as wide as there is room. `groups` with their parts, laid out in their order; `tell`
/// the words for a value in the hover.
pub fn treemap(ui: &mut Ui, p: &Palette, id: &str, groups: &[Group], h: f32, tell: &dyn Fn(f64) -> String) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    // the groups in the order given (the parts and clusters inside by size)
    let order: Vec<&Group> = groups.iter().filter(|g| g.total() > 0.0).collect();
    if order.is_empty() {
        return;
    }
    let painter = ui.painter_at(rect.expand(2.0));
    let head = widgets::small();
    // a small group given room enough to show its parts: at least a twentieth of the whole (the rest as big as they are)
    let all: f64 = order.iter().map(|g| g.total()).sum();
    let boxes = squarify(&order.iter().map(|g| g.total().max(all * MIN_SHARE)).collect::<Vec<_>>(), rect);
    for (gi, (g, b)) in order.iter().zip(boxes).enumerate() {
        let b = b.shrink(GAP / 2.0);
        if b.width() < 2.0 || b.height() < 2.0 {
            continue;
        }
        let colour = g.colour;
        painter.rect(b, 0.0, p.header, egui::Stroke::new(2.0, colour), egui::StrokeKind::Inside);
        // the group's name and total above its parts, where there is room
        let has_head = b.height() > HEAD * 2.0 && b.width() > 60.0;
        if has_head {
            let total = tell(g.total());
            let name =
                crate::jtext::draw(&painter, pos2(b.left() + 8.0, b.top() + HEAD / 2.0 + 1.0), Align2::LEFT_CENTER, &g.name, &head, p.ink);
            // its total beside it where both fit
            let tw = crate::jtext::width(&painter, &total, &head);
            if name.right() + 10.0 + tw <= b.right() - 8.0 {
                crate::jtext::draw(
                    &painter,
                    pos2(b.right() - 8.0, b.top() + HEAD / 2.0 + 1.0),
                    Align2::RIGHT_CENTER,
                    &total,
                    &head,
                    p.ink_muted,
                );
            }
        }
        let inner =
            Rect::from_min_max(pos2(b.left() + GAP, b.top() + if has_head { HEAD } else { GAP }), pos2(b.right() - GAP, b.bottom() - GAP));
        // the clusters, largest first (one alone, or none: the parts straight in the group)
        let mut clusters: Vec<(&str, Vec<&Part>)> = Vec::new();
        for part in g.parts.iter().filter(|x| x.value > 0.0) {
            match clusters.iter_mut().find(|(n, _)| *n == part.cluster) {
                Some((_, v)) => v.push(part),
                None => clusters.push((part.cluster.as_str(), vec![part])),
            }
        }
        let sum = |v: &Vec<&Part>| v.iter().map(|x| x.value).sum::<f64>();
        clusters.sort_by(|a, b| sum(&b.1).total_cmp(&sum(&a.1)).then(a.0.cmp(b.0)));
        let framed = clusters.len() > 1;
        let spots = if framed { squarify(&clusters.iter().map(|(_, v)| sum(v)).collect::<Vec<_>>(), inner) } else { vec![inner] };
        let mut k = 0;
        for ((cname, parts), spot) in clusters.iter_mut().zip(spots) {
            let mut area = spot;
            if framed {
                let fb = spot.shrink(1.5);
                if fb.width() < 2.0 || fb.height() < 2.0 {
                    continue;
                }
                painter.rect(fb, 0.0, Color32::TRANSPARENT, egui::Stroke::new(1.0, colour.gamma_multiply(0.8)), egui::StrokeKind::Inside);
                let labelled = fb.height() > CLUSTER_HEAD * 2.0 && fb.width() > 56.0;
                if labelled {
                    let f = widgets::text(12.0);
                    crate::jtext::draw(
                        &painter,
                        pos2(fb.left() + 5.0, fb.top() + CLUSTER_HEAD / 2.0),
                        Align2::LEFT_CENTER,
                        cname,
                        &f,
                        p.ink_soft,
                    );
                }
                area = Rect::from_min_max(
                    pos2(fb.left() + 2.0, fb.top() + if labelled { CLUSTER_HEAD } else { 2.0 }),
                    fb.max - vec2(2.0, 2.0),
                );
            }
            parts.sort_by(|a, b| b.value.total_cmp(&a.value).then(a.name.cmp(&b.name)));
            let cells = squarify(&parts.iter().map(|x| x.value).collect::<Vec<_>>(), area);
            for (part, c) in parts.iter().zip(cells) {
                k += 1;
                let c = c.shrink(1.0);
                if c.width() < 1.0 || c.height() < 1.0 {
                    continue;
                }
                let hover = ui.rect_contains_pointer(c);
                painter.rect(
                    c,
                    0.0,
                    if hover { colour.gamma_multiply(0.35) } else { colour.gamma_multiply(0.12) },
                    egui::Stroke::new(1.0, colour.gamma_multiply(0.55)),
                    egui::StrokeKind::Inside,
                );
                // the icon grows with its cell (about two thirds of a big one, all of a small one),
                // in whole steps of the sprites' 8 pixels so they stay crisp
                let side = c.width().min(c.height()) - 4.0;
                let room = if side >= 48.0 { side * 0.65 } else { side };
                let size = Some(((room / 8.0).floor() * 8.0).min(ICON)).filter(|s| *s >= 8.0);
                if let (Some(t), Some(size)) = (&part.icon, size) {
                    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                    painter.image(t.id(), Rect::from_center_size(c.center(), vec2(size, size)), uv, Color32::WHITE);
                }
                let within = if cname.is_empty() { g.name.clone() } else { format!("{}, {cname}", g.name) };
                widgets::quick_tip(ui, c, ("treemap", id, gi, k), &format!("{}: {}\n{within}", part.name, tell(part.value)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fills_the_box_by_size() {
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(600.0, 400.0));
        let boxes = squarify(&[6.0, 6.0, 4.0, 3.0, 2.0, 2.0, 1.0], r);
        let area: f32 = boxes.iter().map(|b| b.area()).sum();
        assert!((area - r.area()).abs() < 1.0);
        // each as big as its share, all inside
        assert!((boxes[0].area() - r.area() * 6.0 / 24.0).abs() < 1.0);
        assert!(boxes.iter().all(|b| r.expand(0.01).contains_rect(*b)));
    }
}
