//! A chord chart: who plays with whom. Each player is an arc on a ring, as long as the runs they had together with
//! the others; a band joins two players, as wide at each end as their runs together. Each player wears their
//! character's picture outside the ring. Hovering a player (their arc or picture) lights their bands and dims the
//! rest, and tells with whom they played how often; hovering a band tells its pair.

use crate::theme::{Palette, fixed};
use crate::widgets;
use egui::{Color32, Pos2, Sense, Ui, epaint::Mesh, pos2, vec2};
use std::f32::consts::TAU;

/// One player: their name, picture and colour.
pub struct Node {
    pub name: String,
    pub icon: Option<egui::TextureHandle>,
    pub colour: Color32,
}

/// The colours the players take, in order (the app's colours first).
pub fn colours(p: &Palette) -> [Color32; 10] {
    let hex = |c: u32| Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8);
    [
        p.gold,
        fixed::BLUE,
        fixed::RED,
        fixed::GREEN,
        fixed::PURPLE,
        hex(0x2A9D8F),
        hex(0xD9822B),
        hex(0xC2577F),
        hex(0x5C7AA6),
        hex(0x8A8F3C),
    ]
}

/// A player's own colour, from their name: the same in every Gobbler, whoever's chart it is.
/// The colours to pick from: the balloons' (as in the caravan), inner and outer gores together (the nine pastels and
/// the first balloon's sage sides), then deeper ones of the same for when more players are shown than that.
const SET: [u32; 20] = [
    0xC98A9A, 0xE9B48F, 0xE8D58A, 0xA3D3AE, 0x8FCFC6, 0x95BEDD, 0xB3A3D9, 0xD7A8CF, 0xE79F94, 0x9FB3AC, 0x90636E, 0xA78166, 0xA79963,
    0x75977D, 0x66958E, 0x6B889F, 0x80759C, 0x9A7895, 0xA6726A, 0x72807B,
];

fn hex(c: u32) -> Color32 {
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

/// The place in [`SET`] a name likes best, the same for everyone.
fn liked(name: &str) -> usize {
    let mut h = name.trim().to_lowercase().bytes().fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193));
    // mixed well, so names alike still land far apart
    h ^= h >> 16;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    h = h.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 16;
    (h % SET.len() as u32) as usize
}

/// How far apart two colours look (a weighted RGB distance).
fn apart(a: u32, b: u32) -> f32 {
    let (r1, g1, b1) = (((a >> 16) & 255) as f32, ((a >> 8) & 255) as f32, (a & 255) as f32);
    let (r2, g2, b2) = (((b >> 16) & 255) as f32, ((b >> 8) & 255) as f32, (b & 255) as f32);
    let rm = (r1 + r2) / 2.0;
    ((2.0 + rm / 256.0) * (r1 - r2).powi(2) + 4.0 * (g1 - g2).powi(2) + (2.0 + (255.0 - rm) / 256.0) * (b1 - b2).powi(2)).sqrt()
}

/// A player's own colour, the same in every Gobbler.
pub fn colour_of(name: &str) -> Color32 {
    hex(SET[liked(name)])
}

/// Colours for players shown together, the first ones first: each keeps their own colour unless one already shown
/// has it or one much alike; then the next free one far enough from all taken (or, when none is, the farthest).
pub fn colours_of(names: &[&str]) -> Vec<Color32> {
    colours_avoiding(names, &[])
}

/// The Gobbler users' colours in the charts: each the nearest free one of a vivid wheel (red, orange, yellow, green,
/// teal, blue, indigo, purple, pink; then each again deeper) to their balloon's middle colour, so two never share one.
/// Taken in the order of their balloons' hues (then member ids), so everyone gets the same in every chart and Gobbler.
/// `players`: (name, balloon middle, member id).
pub fn vivid(players: &[(String, Color32, i64)]) -> std::collections::HashMap<String, Color32> {
    const WHEEL: [f32; 9] = [0.0, 28.0, 50.0, 120.0, 172.0, 210.0, 240.0, 280.0, 320.0];
    // the bright ring first; the deeper one counts as a little further away
    let slots: Vec<(f32, f32, f32)> = WHEEL.iter().map(|h| (*h, 0.75, 0.92)).chain(WHEEL.iter().map(|h| (*h, 0.85, 0.58))).collect();
    let apart = |a: f32, b: f32| {
        let d = (a - b).rem_euclid(360.0);
        d.min(360.0 - d)
    };
    let mut order: Vec<&(String, Color32, i64)> = players.iter().collect();
    order.sort_by(|a, b| hue(a.1).total_cmp(&hue(b.1)).then(a.2.cmp(&b.2)).then(a.0.cmp(&b.0)));
    let mut used = vec![false; slots.len()];
    let mut out = std::collections::HashMap::new();
    for (name, middle, _) in order {
        let h = hue(*middle);
        let cost = |i: usize| apart(slots[i].0, h) + if i >= WHEEL.len() { 21.6 } else { 0.0 };
        let near = |free: bool| (0..slots.len()).filter(|i| !free || !used[*i]).min_by(|a, b| cost(*a).total_cmp(&cost(*b)));
        // more players than colours: the nearest again
        let Some(i) = near(true).or_else(|| near(false)) else { continue };
        used[i] = true;
        let (h, s, v) = slots[i];
        out.insert(name.clone(), hsv(h, s, v));
    }
    out
}

/// A colour's hue in degrees (0 for greys).
fn hue(c: Color32) -> f32 {
    let (r, g, b) = (c.r() as f32 / 255.0, c.g() as f32 / 255.0, c.b() as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    if d <= 0.0 {
        return 0.0;
    }
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h * 60.0
}

/// The colour of hue `h` (degrees), saturation `s` and value `v`; cyan and teal glare on the dark pages, so they come
/// calmer and deeper (the most at 180 degrees).
fn hsv(h: f32, s: f32, v: f32) -> Color32 {
    let k = (1.0 - (h - 180.0).abs() / 40.0).max(0.0);
    let (s, v) = (s * (1.0 - 0.15 * k), v * (1.0 - 0.28 * k));
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match (h.rem_euclid(360.0) / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    let q = |f: f32| ((f + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(q(r), q(g), q(b))
}

/// [`colours_of`], also kept far from colours already taken elsewhere (`avoid`: players' own balloons, say).
pub fn colours_avoiding(names: &[&str], avoid: &[Color32]) -> Vec<Color32> {
    // how far apart at least: from one another, and (further) from the balloons shown
    const FAR: f32 = 60.0;
    const FAR_FROM_BALLOONS: f32 = 110.0;
    let rgb = |c: Color32| (u32::from(c.r()) << 16) | (u32::from(c.g()) << 8) | u32::from(c.b());
    let avoid: Vec<u32> = avoid.iter().map(|c| rgb(*c)).collect();
    let mut taken: Vec<usize> = Vec::with_capacity(names.len());
    for name in names {
        let start = liked(name);
        let free: Vec<usize> = (0..SET.len()).map(|k| (start + k) % SET.len()).filter(|k| !taken.contains(k)).collect();
        // how well a colour keeps away: 1 or more is far enough from all
        let room = |k: usize| {
            let others = taken.iter().map(|t| apart(SET[k], SET[*t])).fold(f32::INFINITY, f32::min) / FAR;
            let balloons = avoid.iter().map(|t| apart(SET[k], *t)).fold(f32::INFINITY, f32::min) / FAR_FROM_BALLOONS;
            others.min(balloons)
        };
        let pick =
            free.iter().copied().find(|k| room(*k) >= 1.0).or_else(|| free.iter().copied().max_by(|a, b| room(*a).total_cmp(&room(*b))));
        // more players than colours: theirs again
        taken.push(pick.unwrap_or(start));
    }
    taken.into_iter().map(|k| hex(SET[k])).collect()
}

const ICON: f32 = 34.0;
/// The room kept outside the pictures for the names: above and below the ring, and to its sides; and how far apart
/// two pictures stand at least, so their names (beside or over them) do not run into each other.
const NAME_H: f32 = 18.0;
const NAME_W: f32 = 96.0;
const APART: f32 = 96.0;
/// The ring's width, and the gap between the arcs (radians).
const RING_W: f32 = 12.0;
const GAP: f32 = 0.05;
/// Points along a band's side and an arc.
const STEPS: usize = 28;

fn at(c: Pos2, r: f32, a: f32) -> Pos2 {
    c + vec2(a.cos(), a.sin()) * r
}

/// A band's side from `p0` to `p1` (on the circle `r` around `c`), bent toward the centre: as far as through it for
/// ends across the circle (as the bands always were), less the closer the ends lie, so a short span (the inner edge
/// between neighbours) dips about as deep as it is wide instead of a long spike.
fn side(c: Pos2, r: f32, p0: Pos2, p1: Pos2, t: f32) -> Pos2 {
    let mid = pos2((p0.x + p1.x) / 2.0, (p0.y + p1.y) / 2.0);
    let k = (p0.distance(p1) / (2.0 * r)).clamp(0.0, 1.0).powf(0.6);
    bezier(p0, mid + (c - mid) * k, p1, t)
}

fn bezier(p0: Pos2, c: Pos2, p1: Pos2, t: f32) -> Pos2 {
    let u = 1.0 - t;
    pos2(u * u * p0.x + 2.0 * u * t * c.x + t * t * p1.x, u * u * p0.y + 2.0 * u * t * c.y + t * t * p1.y)
}

/// A filled band between the arcs [a0, a1] and [b0, b1] of the circle `r` around `c`, its sides bent through the
/// middle; its colour fading from `ca` at the first end to `cb` at the other (each at `alpha`).
fn band(mesh: &mut Mesh, c: Pos2, r: f32, (a0, a1): (f32, f32), (b0, b1): (f32, f32), (ca, cb): (Color32, Color32), alpha: f32) {
    let along = |t: f32| crate::radar::mix(ca, cb, t).gamma_multiply(alpha);
    let (pa0, pa1, pb0, pb1) = (at(c, r, a0), at(c, r, a1), at(c, r, b0), at(c, r, b1));
    let side_l = |t: f32| side(c, r, pa0, pb1, t);
    let side_r = |t: f32| side(c, r, pa1, pb0, t);
    let base = mesh.vertices.len() as u32;
    for k in 0..=STEPS {
        let t = k as f32 / STEPS as f32;
        // eased, so each end keeps its player's colour a while before the blend
        let colour = along(t * t * (3.0 - 2.0 * t));
        mesh.colored_vertex(side_l(t), colour);
        mesh.colored_vertex(side_r(t), colour);
    }
    for k in 0..STEPS as u32 {
        let (l0, r0, l1, r1) = (base + 2 * k, base + 2 * k + 1, base + 2 * k + 2, base + 2 * k + 3);
        mesh.add_triangle(l0, r0, r1);
        mesh.add_triangle(l0, r1, l1);
    }
    // the slivers between each end's chord and its arc
    for (s, e, colour) in [(a0, a1, along(0.0)), (b0, b1, along(1.0))] {
        let mid = mesh.vertices.len() as u32;
        mesh.colored_vertex(pos2((at(c, r, s).x + at(c, r, e).x) / 2.0, (at(c, r, s).y + at(c, r, e).y) / 2.0), colour);
        let n = 8;
        for k in 0..=n {
            mesh.colored_vertex(at(c, r, s + (e - s) * k as f32 / n as f32), colour);
        }
        for k in 0..n as u32 {
            mesh.add_triangle(mid, mid + 1 + k, mid + 2 + k);
        }
    }
}

/// An arc of the ring, from `a0` to `a1`, between the radii `r0` and `r1`.
fn arc(mesh: &mut Mesh, c: Pos2, (r0, r1): (f32, f32), (a0, a1): (f32, f32), colour: Color32) {
    let base = mesh.vertices.len() as u32;
    for k in 0..=STEPS {
        let a = a0 + (a1 - a0) * k as f32 / STEPS as f32;
        mesh.colored_vertex(at(c, r0, a), colour);
        mesh.colored_vertex(at(c, r1, a), colour);
    }
    for k in 0..STEPS as u32 {
        let (i0, o0, i1, o1) = (base + 2 * k, base + 2 * k + 1, base + 2 * k + 2, base + 2 * k + 3);
        mesh.add_triangle(i0, o0, o1);
        mesh.add_triangle(i0, o1, i1);
    }
}

/// Whether `q` lies in the band's shape (tested against its outline).
fn in_band(q: Pos2, c: Pos2, r: f32, (a0, a1): (f32, f32), (b0, b1): (f32, f32)) -> bool {
    let (pa0, pa1, pb0, pb1) = (at(c, r, a0), at(c, r, a1), at(c, r, b0), at(c, r, b1));
    let mut poly: Vec<Pos2> = Vec::new();
    for k in 0..=8 {
        poly.push(at(c, r, a0 + (a1 - a0) * k as f32 / 8.0));
    }
    for k in 0..=STEPS {
        poly.push(side(c, r, pa1, pb0, k as f32 / STEPS as f32));
    }
    for k in 0..=8 {
        poly.push(at(c, r, b0 + (b1 - b0) * k as f32 / 8.0));
    }
    for k in 0..=STEPS {
        poly.push(side(c, r, pb1, pa0, k as f32 / STEPS as f32));
    }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (pi, pj) = (poly[i], poly[j]);
        if (pi.y > q.y) != (pj.y > q.y) && q.x < (pj.x - pi.x) * (q.y - pi.y) / (pj.y - pi.y) + pi.x {
            inside = !inside;
        }
        j = i;
    }
    inside
}

/// The chart, `h` tall and as wide as the room. `m[i][j]`: the runs `nodes[i]` and `nodes[j]` had together.
pub fn chord(ui: &mut Ui, p: &Palette, id: &str, nodes: &[Node], m: &[Vec<u32>], h: f32, what: &dyn Fn(u32) -> String) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    let painter = ui.painter_at(rect.expand(4.0));
    let n = nodes.len();
    let totals: Vec<u32> = (0..n).map(|i| m[i].iter().sum()).collect();
    let all: u32 = totals.iter().sum();
    if n < 2 || all == 0 {
        return;
    }
    let c = rect.center();
    // room outside the ring for the pictures and, past them, the names
    let outer = (h / 2.0 - ICON - 14.0 - NAME_H).min(rect.width() / 2.0 - ICON - 14.0 - NAME_W);
    let inner = outer - RING_W;
    let r = inner - 3.0;
    // each player's arc from the top, clockwise; within it a piece for each other player, in the players' order
    let room = TAU - GAP * n as f32;
    let mut start = vec![0.0f32; n];
    let mut piece = vec![vec![(0.0f32, 0.0f32); n]; n];
    let mut a = -TAU / 4.0 + GAP / 2.0;
    for i in 0..n {
        start[i] = a;
        // the pieces in the order the others lie as seen from here: the one before this player first, the one after
        // it last; so each band leaves toward its player and the fans do not cross
        for k in (0..n).rev() {
            let j = (i + k) % n;
            let w = room * m[i][j] as f32 / all as f32;
            piece[i][j] = (a, a + w);
            a += w;
        }
        a += GAP;
    }
    let span = |i: usize| (start[i], start[i] + room * totals[i] as f32 / all as f32);
    // what the pointer is on: a player (arc or picture), else a band
    let pointer = resp.hover_pos();
    // each picture at its arc's middle, pushed along the ring where they would touch (clockwise, from the top)
    let icon_r = outer + ICON / 2.0 + 8.0;
    let least = (APART / icon_r).min(TAU / n as f32 * 0.9);
    let mut mids: Vec<f32> = (0..n).map(|i| (span(i).0 + span(i).1) / 2.0).collect();
    for i in 1..n {
        mids[i] = mids[i].max(mids[i - 1] + least);
    }
    // past the full turn: the last ones pulled back, and those before them as far as needed
    let end = mids[0] + TAU - least;
    if mids[n - 1] > end {
        mids[n - 1] = end;
        for i in (0..n - 1).rev() {
            mids[i] = mids[i].min(mids[i + 1] - least);
        }
    }
    let icon_at = |i: usize| at(c, icon_r, mids[i]);
    let mut hovered: Option<usize> = None;
    let mut hovered_band: Option<(usize, usize)> = None;
    if let Some(q) = pointer {
        let d = q - c;
        let dist = d.length();
        let mut ang = d.y.atan2(d.x);
        while ang < -TAU / 4.0 {
            ang += TAU;
        }
        hovered = (0..n).find(|i| {
            let (s, e) = span(*i);
            ((inner - 2.0..=outer + 4.0).contains(&dist) && (s..=e).contains(&ang)) || icon_at(*i).distance(q) <= ICON / 2.0 + 4.0
        });
        if hovered.is_none() && dist < r {
            'find: for i in 0..n {
                for j in i + 1..n {
                    if m[i][j] > 0 && in_band(q, c, r, piece[i][j], piece[j][i]) {
                        hovered_band = Some((i, j));
                        break 'find;
                    }
                }
            }
        }
    }
    let t = ui.ctx().animate_bool_with_time(ui.scope_id().with((id, "chord-hover")), hovered.is_some() || hovered_band.is_some(), 0.15);
    let mut mesh = Mesh::default();
    // the bands, the narrow ones on top; each in the colour of its player with more runs
    let mut bands: Vec<(usize, usize)> = (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))).filter(|(i, j)| m[*i][*j] > 0).collect();
    bands.sort_by_key(|(i, j)| std::cmp::Reverse(m[*i][*j]));
    for (i, j) in &bands {
        let lit = hovered.is_some_and(|h| h == *i || h == *j) || hovered_band == Some((*i, *j));
        let alpha = if lit { 0.82 } else { 0.55 - 0.45 * t };
        band(&mut mesh, c, r, piece[*i][*j], piece[*j][*i], (nodes[*i].colour, nodes[*j].colour), alpha);
    }
    for i in 0..n {
        let lit = hovered.is_none_or(|h| h == i) && hovered_band.is_none_or(|(a, b)| a == i || b == i);
        let colour = if lit { nodes[i].colour } else { nodes[i].colour.gamma_multiply(1.0 - 0.6 * t) };
        arc(&mut mesh, c, (inner, outer), span(i), colour);
    }
    painter.add(egui::Shape::mesh(mesh));
    // the players' pictures outside the ring
    for (i, node) in nodes.iter().enumerate() {
        let ic = icon_at(i);
        let big = if hovered == Some(i) { 1.15 } else { 1.0 };
        let ir = egui::Rect::from_center_size(ic, vec2(ICON, ICON) * big);
        match &node.icon {
            Some(tex) => {
                painter.image(tex.id(), ir, crate::detail::uv(), Color32::WHITE);
            }
            None => {
                painter.circle_filled(ic, ICON / 3.0, node.colour);
            }
        }
        // the name past the picture: beside it on the sides, over or under it at the top and bottom
        let lit = hovered.is_none_or(|h| h == i) && hovered_band.is_none_or(|(a, b)| a == i || b == i);
        let ink = if lit { p.ink } else { p.ink_muted };
        let (dx, dy) = (mids[i].cos(), mids[i].sin());
        let side = dx.abs() > 0.5;
        let np = if side {
            ic + vec2(dx.signum() * (ICON / 2.0 * big + 6.0), 0.0)
        } else {
            ic + vec2(0.0, dy.signum() * (ICON / 2.0 * big + 3.0))
        };
        let align = if side {
            if dx > 0.0 { egui::Align2::LEFT_CENTER } else { egui::Align2::RIGHT_CENTER }
        } else if dy > 0.0 {
            egui::Align2::CENTER_TOP
        } else {
            egui::Align2::CENTER_BOTTOM
        };
        painter.text(np, align, &node.name, egui::FontId::proportional(13.0), ink);
    }
    // the hover's words
    if let Some(i) = hovered {
        let mut with: Vec<(usize, u32)> = (0..n).filter(|j| m[i][*j] > 0).map(|j| (j, m[i][j])).collect();
        with.sort_by_key(|(_, k)| std::cmp::Reverse(*k));
        let mut tip = nodes[i].name.to_string();
        for (j, k) in with {
            tip.push_str(&format!("\nwith {}: {}", nodes[j].name, what(k)));
        }
        widgets::tip(ui, rect, (id, "chord-node", i), &tip);
    } else if let Some((i, j)) = hovered_band {
        widgets::tip(ui, rect, (id, "chord-band", i, j), &format!("{} and {}: {}", nodes[i].name, nodes[j].name, what(m[i][j])));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vivid_colours_are_never_shared_and_stay_near_the_balloon() {
        let c = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
        let mids = [0xC98A9A, 0xD7A8CF, 0x8FCFC6, 0xD7A8CF, 0xC98A9A, 0xE9B48F, 0xE9B48F, 0x95BEDD, 0xE79F94, 0xC98A9A, 0xD7A8CF, 0xC98A9A];
        let players: Vec<(String, Color32, i64)> = mids.iter().enumerate().map(|(i, m)| (format!("p{i}"), c(*m), i as i64)).collect();
        let got = vivid(&players);
        let mut all: Vec<Color32> = got.values().copied().collect();
        all.sort_by_key(|c| c.to_array());
        all.dedup();
        assert_eq!(all.len(), players.len(), "{got:?}");
        // the seafoam balloon gets the (calmed) teal, the sky one the blue
        assert!((hue(got["p2"]) - 172.0).abs() < 2.0 && got["p2"].g() < 200);
        assert!((hue(got["p7"]) - 210.0).abs() < 2.0);
        // reused when there are more players than colours
        let many: Vec<(String, Color32, i64)> = (0..25).map(|i| (format!("q{i}"), c(0xC98A9A), i)).collect();
        assert_eq!(vivid(&many).len(), 25);
    }
}
