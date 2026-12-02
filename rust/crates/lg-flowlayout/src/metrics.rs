//! What a layout optimises, in this order: fewer crossings (one with a dotted line costing half), fewer bends,
//! shorter lines. A flow's shared trunk is
//! counted once: crossings are the places two flows cross, bends the distinct corners of each flow, length the ink
//! each flow puts down.

use crate::rules::{crossing, level, segs, upright};
use crate::{Graph, Kind, Layout};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Metrics {
    /// Where lines of two different flows cross.
    pub crossings: usize,
    /// The crossings weighed: two each, one where a dotted line (a could-also) is in it.
    pub weighted: usize,
    /// Corners, each flow's counted once.
    pub bends: usize,
    /// Drawn length, each flow's shared stretches counted once.
    pub length: f64,
}

impl std::fmt::Display for Metrics {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "crossings {:>3}  bends {:>3}  length {:>7.0}", self.crossings, self.bends, self.length)
    }
}

pub fn measure(g: &Graph, l: &Layout) -> Metrics {
    let n = g.edges.len().min(l.edges.len());
    let mut m = Metrics::default();
    // each place two flows cross, once (a trunk's edges cross there together)
    let mut seen: Vec<(i64, i64, u32, u32)> = Vec::new();
    let at = |v: f64| (v * 2.0).round() as i64;
    for i in 0..n {
        for j in i + 1..n {
            let (fi, fj) = (g.edges[i].flow, g.edges[j].flow);
            if fi == fj {
                continue;
            }
            for s in segs(&l.edges[i]) {
                for t in segs(&l.edges[j]) {
                    if let Some(p) = crossing(s, t) {
                        let k = (at(p.x), at(p.y), fi.min(fj), fi.max(fj));
                        if !seen.contains(&k) {
                            seen.push(k);
                            let dotted = g.edges[i].kind == Kind::Dotted || g.edges[j].kind == Kind::Dotted;
                            m.weighted += if dotted { 1 } else { 2 };
                        }
                    }
                }
            }
        }
    }
    m.crossings = seen.len();
    // per flow: its distinct corners, and its level and upright stretches merged
    let mut flows: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (k, e) in g.edges.iter().enumerate().take(n) {
        flows.entry(e.flow).or_default().push(k);
    }
    let key = |v: f64| (v * 2.0).round() as i64;
    for ks in flows.values() {
        let mut corners: Vec<(i64, i64)> = Vec::new();
        // by line: the intervals on it
        let mut rows: BTreeMap<(bool, i64), Vec<(f64, f64)>> = BTreeMap::new();
        for &k in ks {
            let line = &l.edges[k];
            for w in line.windows(3) {
                let c = (key(w[1].x), key(w[1].y));
                if !corners.contains(&c) {
                    corners.push(c);
                }
            }
            for s in segs(line) {
                if level(s) {
                    rows.entry((true, key(s.0.y))).or_default().push((s.0.x.min(s.1.x), s.0.x.max(s.1.x)));
                } else if upright(s) {
                    rows.entry((false, key(s.0.x))).or_default().push((s.0.y.min(s.1.y), s.0.y.max(s.1.y)));
                } else {
                    m.length += ((s.1.x - s.0.x).powi(2) + (s.1.y - s.0.y).powi(2)).sqrt();
                }
            }
        }
        m.bends += corners.len();
        for mut iv in rows.into_values() {
            iv.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (mut a, mut b) = iv[0];
            for (c, d) in iv.into_iter().skip(1) {
                if c <= b {
                    b = b.max(d);
                } else {
                    m.length += b - a;
                    (a, b) = (c, d);
                }
            }
            m.length += b - a;
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, Point};

    #[test]
    fn counts_a_crossing_of_a_trunk_once() {
        let mut g = Graph::default();
        for name in ["A", "B", "C", "D", "E"] {
            g.node(name, 10.0, 10.0, None);
        }
        g.edge(0, 1, Kind::Solid, 0);
        g.edge(0, 2, Kind::Solid, 0);
        g.edge(3, 4, Kind::Solid, 1);
        let p = Point::new;
        let l = Layout {
            nodes: Vec::new(),
            // the trunk (two edges) level along y 0, crossed by the other flow's upright line at x 30
            edges: vec![
                vec![p(0.0, 0.0), p(100.0, 0.0)],
                vec![p(0.0, 0.0), p(50.0, 0.0), p(50.0, 40.0), p(100.0, 40.0)],
                vec![p(30.0, -20.0), p(30.0, 20.0)],
            ],
            junctions: Vec::new(),
            hops: Vec::new(),
        };
        assert_eq!(measure(&g, &l).crossings, 1);
        assert_eq!(measure(&g, &l).weighted, 2);
    }

    #[test]
    fn a_dotted_crossing_weighs_half() {
        let mut g = Graph::default();
        for name in ["A", "B", "C", "D"] {
            g.node(name, 10.0, 10.0, None);
        }
        g.edge(0, 1, Kind::Solid, 0);
        g.edge(2, 3, Kind::Dotted, 1);
        let p = Point::new;
        let l = Layout {
            nodes: Vec::new(),
            edges: vec![vec![p(0.0, 0.0), p(100.0, 0.0)], vec![p(30.0, -20.0), p(30.0, 20.0)]],
            junctions: Vec::new(),
            hops: Vec::new(),
        };
        let m = measure(&g, &l);
        assert_eq!((m.crossings, m.weighted), (1, 1));
    }

    #[test]
    fn counts_a_shared_trunk_once() {
        let mut g = Graph::default();
        for name in ["A", "B", "C"] {
            g.node(name, 10.0, 10.0, None);
        }
        g.edge(0, 1, Kind::Solid, 0);
        g.edge(0, 2, Kind::Solid, 0);
        let p = Point::new;
        let l = Layout {
            nodes: Vec::new(),
            // both along (0,0)-(50,0); then one on to (100,0), one down to (50,40) and on to (100,40)
            edges: vec![vec![p(0.0, 0.0), p(100.0, 0.0)], vec![p(0.0, 0.0), p(50.0, 0.0), p(50.0, 40.0), p(100.0, 40.0)]],
            junctions: Vec::new(),
            hops: Vec::new(),
        };
        let m = measure(&g, &l);
        assert_eq!((m.crossings, m.bends), (0, 2));
        assert!((m.length - (100.0 + 40.0 + 50.0)).abs() < 1e-6, "{}", m.length);
    }
}
