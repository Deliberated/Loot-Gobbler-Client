//! A layout drawn as SVG, for looking at while working on it: boxes with their names, each edge in its tag's
//! colour (dashed and dotted as their kind), junction dots and hop arcs.

use crate::{Graph, Kind, Layout};
use std::fmt::Write as _;

const COLOURS: [&str; 6] = ["#3FC4D6", "#5A8CF0", "#E0679C", "#7FD05A", "#F08A3A", "#9A8AF0"];
const HOP: f64 = 7.0;

pub fn to_svg(g: &Graph, l: &Layout, title: &str) -> String {
    let mut x0 = f64::MAX;
    let mut y0 = f64::MAX;
    let mut x1 = f64::MIN;
    let mut y1 = f64::MIN;
    for r in &l.nodes {
        x0 = x0.min(r.x);
        y0 = y0.min(r.y);
        x1 = x1.max(r.right());
        y1 = y1.max(r.bottom());
    }
    for p in l.edges.iter().flatten() {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    if x0 > x1 {
        (x0, y0, x1, y1) = (0.0, 0.0, 0.0, 0.0);
    }
    let (ox, oy) = (20.0 - x0, 40.0 - y0);
    let mut s = String::new();
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{:.0}" height="{:.0}" font-family="monospace"><rect width="100%" height="100%" fill="#2e2318"/><text x="10" y="22" fill="#f2c230" font-size="14">{}</text>"##,
        x1 - x0 + 40.0,
        y1 - y0 + 60.0,
        escape(title)
    );
    for (i, r) in l.nodes.iter().enumerate() {
        let name = g.nodes.get(i).map_or("", |n| n.name.as_str());
        let _ = write!(
            s,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="8" fill="#3c2f20" stroke="#c9a54a"/><text x="{:.1}" y="{:.1}" fill="#e8dcc0" font-size="11">{}</text>"##,
            r.x + ox,
            r.y + oy,
            r.w,
            r.h,
            r.x + ox + 6.0,
            r.y + oy + 14.0,
            escape(name)
        );
    }
    for (k, line) in l.edges.iter().enumerate() {
        let Some(e) = g.edges.get(k) else { continue };
        if line.len() < 2 {
            continue;
        }
        // the line, with an arc over each of its hops
        let mut d = format!("M {:.1} {:.1}", line[0].x + ox, line[0].y + oy);
        for w in line.windows(2) {
            let (a, b) = (w[0], w[1]);
            let mut hops: Vec<f64> = l
                .hops
                .iter()
                .filter(|h| h.edge == k && (a.y - b.y).abs() < 1e-6 && (h.at.y - a.y).abs() < 0.5)
                .filter(|h| h.at.x > a.x.min(b.x) && h.at.x < a.x.max(b.x))
                .map(|h| h.at.x)
                .collect();
            let dir = if b.x >= a.x { 1.0 } else { -1.0 };
            hops.sort_by(|p, q| (p * dir).total_cmp(&(q * dir)));
            for hx in hops {
                let _ = write!(
                    d,
                    " L {:.1} {:.1} A {HOP} {HOP} 0 0 {} {:.1} {:.1}",
                    hx - dir * HOP + ox,
                    a.y + oy,
                    if dir > 0.0 { 1 } else { 0 },
                    hx + dir * HOP + ox,
                    a.y + oy
                );
            }
            let _ = write!(d, " L {:.1} {:.1}", b.x + ox, b.y + oy);
        }
        let dash = match e.kind {
            Kind::Solid => "",
            Kind::Dashed => r#" stroke-dasharray="6 4""#,
            Kind::Dotted => r#" stroke-dasharray="1.5 4" stroke-linecap="round""#,
        };
        let _ = write!(s, r#"<path d="{d}" fill="none" stroke="{}" stroke-width="2"{dash}/>"#, COLOURS[e.tag as usize % COLOURS.len()]);
        // its arrowhead
        let (a, b) = (line[line.len() - 2], line[line.len() - 1]);
        let len = ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt().max(1e-6);
        let (ux, uy) = ((b.x - a.x) / len, (b.y - a.y) / len);
        let _ = write!(
            s,
            r#"<polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="{}"/>"#,
            b.x + ox,
            b.y + oy,
            b.x - ux * 9.0 - uy * 5.0 + ox,
            b.y - uy * 9.0 + ux * 5.0 + oy,
            b.x - ux * 9.0 + uy * 5.0 + ox,
            b.y - uy * 9.0 - ux * 5.0 + oy,
            COLOURS[e.tag as usize % COLOURS.len()]
        );
    }
    for j in &l.junctions {
        let _ = write!(s, r##"<circle cx="{:.1}" cy="{:.1}" r="3.5" fill="#f2c230"/>"##, j.at.x + ox, j.at.y + oy);
    }
    s.push_str("</svg>");
    s
}

fn escape(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
