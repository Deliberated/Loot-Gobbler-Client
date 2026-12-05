//! The hard rules a layout must keep, each as a check listing where it is broken:
//!
//! 1. Only level and upright segments.
//! 2. No segment passes through a box.
//! 3. Different flows never share a collinear stretch (nor touch).
//! 4. Edges of one flow share a trunk and branch as late as possible (once apart, never together again); a flow's
//!    edges from several sources into one target join and stay together (once together, never apart again).
//! 5. No hops within a flow: its edges never cross each other (a branch is a junction).
//! 6. Hops only where two different flows cross: exactly one, clear of corners and ends. The less important line gives
//!    way (it hops, level or upright): dashed to solid, dotted to both; between two of a kind the hop is on the level
//!    segment.
//! 7. The same input gives the same output (see the tests: [`crate::layout`] run twice).

use crate::{Graph, Kind, Layout, Point, Rect};

/// How far a hop keeps from a corner or an end of its line (its radius and a little room).
pub const HOP_CLEAR: f64 = 10.0;
const EPS: f64 = 0.5;

/// Where edges `i` and `j` cross, which of them hops: the less important line gives way (dashed to solid, dotted to
/// solid and dashed); between two of a kind, the one crossing on its level segment.
pub(crate) fn hopper(g: &Graph, i: usize, j: usize, i_level: bool) -> usize {
    let rank = |k: Kind| match k {
        Kind::Solid => 0,
        Kind::Dashed => 1,
        Kind::Dotted => 2,
    };
    let (ri, rj) = (rank(g.edges[i].kind), rank(g.edges[j].kind));
    if ri != rj {
        if ri > rj { i } else { j }
    } else if i_level {
        i
    } else {
        j
    }
}

pub(crate) type Seg = (Point, Point);

pub(crate) fn segs(l: &[Point]) -> impl Iterator<Item = Seg> + '_ {
    l.windows(2).map(|w| (w[0], w[1]))
}

pub(crate) fn level(s: Seg) -> bool {
    (s.0.y - s.1.y).abs() < 1e-6
}

pub(crate) fn upright(s: Seg) -> bool {
    (s.0.x - s.1.x).abs() < 1e-6
}

fn within(v: f64, a: f64, b: f64) -> bool {
    v > a.min(b) + EPS && v < a.max(b) - EPS
}

/// Where a level and an upright segment cross inside both (not at an end).
pub(crate) fn crossing(s: Seg, t: Seg) -> Option<Point> {
    let (h, u) = if level(s) && upright(t) {
        (s, t)
    } else if upright(s) && level(t) {
        (t, s)
    } else {
        return None;
    };
    let p = Point::new(u.0.x, h.0.y);
    (within(p.x, h.0.x, h.1.x) && within(p.y, u.0.y, u.1.y)).then_some(p)
}

/// How long two collinear segments run together.
pub(crate) fn overlap(s: Seg, t: Seg) -> f64 {
    let run = |a0: f64, a1: f64, b0: f64, b1: f64| (a0.max(a1).min(b0.max(b1)) - a0.min(a1).max(b0.min(b1))).max(0.0);
    if level(s) && level(t) && (s.0.y - t.0.y).abs() < EPS {
        return run(s.0.x, s.1.x, t.0.x, t.1.x);
    }
    if upright(s) && upright(t) && (s.0.x - t.0.x).abs() < EPS {
        return run(s.0.y, s.1.y, t.0.y, t.1.y);
    }
    0.0
}

/// Whether a point lies on a segment (ends included).
pub(crate) fn on(p: Point, s: Seg) -> bool {
    let (x0, x1, y0, y1) = (s.0.x.min(s.1.x), s.0.x.max(s.1.x), s.0.y.min(s.1.y), s.0.y.max(s.1.y));
    (level(s) && (p.y - s.0.y).abs() < EPS && p.x >= x0 - EPS && p.x <= x1 + EPS)
        || (upright(s) && (p.x - s.0.x).abs() < EPS && p.y >= y0 - EPS && p.y <= y1 + EPS)
}

pub(crate) fn through(s: Seg, r: Rect) -> bool {
    let (x0, x1, y0, y1) = (s.0.x.min(s.1.x), s.0.x.max(s.1.x), s.0.y.min(s.1.y), s.0.y.max(s.1.y));
    x1 > r.x + EPS && x0 < r.right() - EPS && y1 > r.y + EPS && y0 < r.bottom() - EPS
}

/// Where each rule is broken (empty: kept).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Report {
    pub orthogonal: Vec<String>,
    pub through_box: Vec<String>,
    pub flows_apart: Vec<String>,
    pub trunks: Vec<String>,
    pub no_hops_within_flow: Vec<String>,
    pub hops: Vec<String>,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.count() == 0
    }

    pub fn count(&self) -> usize {
        self.orthogonal.len()
            + self.through_box.len()
            + self.flows_apart.len()
            + self.trunks.len()
            + self.no_hops_within_flow.len()
            + self.hops.len()
    }

    /// The counts by rule (1 to 6).
    pub fn counts(&self) -> [usize; 6] {
        [
            self.orthogonal.len(),
            self.through_box.len(),
            self.flows_apart.len(),
            self.trunks.len(),
            self.no_hops_within_flow.len(),
            self.hops.len(),
        ]
    }
}

/// Checks rules 1 to 6.
pub fn check(g: &Graph, l: &Layout) -> Report {
    let mut r = Report::default();
    let n = g.edges.len().min(l.edges.len());
    // 1, 2
    for k in 0..n {
        for (i, s) in segs(&l.edges[k]).enumerate() {
            if !level(s) && !upright(s) {
                r.orthogonal.push(format!("edge {k} segment {i} is slanted"));
            }
            for (b, rect) in l.nodes.iter().enumerate() {
                if through(s, *rect) {
                    r.through_box.push(format!("edge {k} segment {i} passes through box {b} ({})", g.nodes[b].name));
                }
            }
        }
    }
    // 3, 5, 6: pairs of edges
    let mut crossings: Vec<(usize, usize, Point)> = Vec::new();
    for i in 0..n {
        for j in i + 1..n {
            let same = g.edges[i].flow == g.edges[j].flow;
            for s in segs(&l.edges[i]) {
                for t in segs(&l.edges[j]) {
                    if !same {
                        if overlap(s, t) > EPS {
                            r.flows_apart.push(format!("edges {i} and {j} (different flows) share a stretch"));
                        } else if crossing(s, t).is_none() {
                            // touching: an end of one on the other
                            let touch = [s.0, s.1].iter().any(|p| on(*p, t)) || [t.0, t.1].iter().any(|p| on(*p, s));
                            if touch {
                                r.flows_apart.push(format!("edges {i} and {j} (different flows) touch"));
                            }
                        }
                    }
                    if let Some(p) = crossing(s, t) {
                        if same {
                            r.no_hops_within_flow.push(format!("edges {i} and {j} of one flow cross at ({:.0}, {:.0})", p.x, p.y));
                        } else {
                            crossings.push((i, j, p));
                        }
                    }
                }
            }
        }
    }
    // 4: a flow's edges leave together, and once apart never meet again
    let mut flows: std::collections::BTreeMap<u32, Vec<usize>> = Default::default();
    for (k, e) in g.edges.iter().enumerate().take(n) {
        flows.entry(e.flow).or_default().push(k);
    }
    for ks in flows.values() {
        for (a, &i) in ks.iter().enumerate() {
            for &j in &ks[a + 1..] {
                // from different sources: the same check from the end (they arrive together, joined)
                let joined = g.edges[i].from != g.edges[j].from;
                let back = |v: &Vec<Point>| -> Vec<Point> { v.iter().rev().copied().collect() };
                let (li, lj) = if joined { (back(&l.edges[i]), back(&l.edges[j])) } else { (l.edges[i].clone(), l.edges[j].clone()) };
                if li.is_empty() || lj.is_empty() {
                    continue;
                }
                if (li[0].x - lj[0].x).abs() > EPS || (li[0].y - lj[0].y).abs() > EPS {
                    let how = if joined { "arrive at" } else { "leave from" };
                    r.trunks.push(format!("edges {i} and {j} of one flow {how} different points"));
                    continue;
                }
                // the common start, then nothing shared after it
                let mut k = 1;
                while k < li.len() && k < lj.len() && (li[k].x - lj[k].x).abs() < EPS && (li[k].y - lj[k].y).abs() < EPS {
                    k += 1;
                }
                let rest_i: Vec<Seg> = segs(&li[k - 1..]).skip(1).collect();
                let rest_j: Vec<Seg> = segs(&lj[k - 1..]).skip(1).collect();
                if rest_i.iter().any(|s| rest_j.iter().any(|t| overlap(*s, *t) > EPS)) {
                    let what = if joined { "part again after joining" } else { "come together again after branching" };
                    r.trunks.push(format!("edges {i} and {j} of one flow {what}"));
                }
            }
        }
    }
    // 5: no hop of a line over its own flow (a line of the flow crossing it there; one running along it, on the
    // same trunk, is not hopped over)
    for h in &l.hops {
        let flow = g.edges.get(h.edge).map(|e| e.flow);
        let mine: Vec<Seg> = l.edges.get(h.edge).map(|e| segs(e).collect()).unwrap_or_default();
        let over_own = (0..n).any(|k| {
            k != h.edge
                && Some(g.edges[k].flow) == flow
                && segs(&l.edges[k])
                    .any(|t| mine.iter().any(|s| crossing(*s, t).is_some_and(|p| (p.x - h.at.x).abs() < EPS && (p.y - h.at.y).abs() < EPS)))
        });
        if over_own {
            r.no_hops_within_flow.push(format!("a hop of edge {} over its own flow", h.edge));
        }
    }
    // 6: each crossing of two flows one hop, on a level stretch, clear of corners and ends; no other hops
    for (i, j, p) in &crossings {
        let at: Vec<&crate::Hop> =
            l.hops.iter().filter(|h| (h.edge == *i || h.edge == *j) && (h.at.x - p.x).abs() < EPS && (h.at.y - p.y).abs() < EPS).collect();
        match at.len() {
            0 => r.hops.push(format!("edges {i} and {j} cross at ({:.0}, {:.0}) without a hop", p.x, p.y)),
            1 => {
                let h = at[0];
                let line = &l.edges[h.edge];
                let i_level = segs(&l.edges[*i]).any(|s| level(s) && on(*p, s));
                if h.edge != hopper(g, *i, *j, i_level) {
                    r.hops.push(format!("the hop at ({:.0}, {:.0}) is on the line that should not give way", p.x, p.y));
                }
                let near = line.iter().any(|q| (q.x - h.at.x).abs() + (q.y - h.at.y).abs() < HOP_CLEAR);
                if near {
                    r.hops.push(format!("the hop at ({:.0}, {:.0}) is too near a corner or an end", p.x, p.y));
                }
            }
            _ => r.hops.push(format!("two hops where edges {i} and {j} cross")),
        }
    }
    for h in &l.hops {
        if !crossings.iter().any(|(i, j, p)| (h.edge == *i || h.edge == *j) && (h.at.x - p.x).abs() < EPS && (h.at.y - p.y).abs() < EPS) {
            r.hops.push(format!("a hop of edge {} where nothing crosses", h.edge));
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Hop, Kind};

    #[test]
    fn the_less_important_line_hops() {
        let e = |kind, flow| crate::Edge { from: 0, to: 1, kind, flow, tag: 0 };
        let g = crate::Graph { nodes: Vec::new(), edges: vec![e(Kind::Solid, 0), e(Kind::Dashed, 1), e(Kind::Dotted, 2)] };
        // whichever runs level there: the dashed gives way to the solid, the dotted to both
        for level in [true, false] {
            assert_eq!(hopper(&g, 0, 1, level), 1);
            assert_eq!(hopper(&g, 1, 0, level), 1);
            assert_eq!(hopper(&g, 0, 2, level), 2);
            assert_eq!(hopper(&g, 1, 2, level), 2);
        }
        // two of a kind: the level one
        let g = crate::Graph { nodes: Vec::new(), edges: vec![e(Kind::Dashed, 0), e(Kind::Dashed, 1)] };
        assert_eq!(hopper(&g, 0, 1, true), 0);
        assert_eq!(hopper(&g, 0, 1, false), 1);
    }

    /// Two flows: A to B level, C to D upright through the middle of A-B's line.
    fn two() -> Graph {
        let mut g = Graph::default();
        for (name, layer) in [("A", 0), ("B", 1), ("C", 0), ("D", 1)] {
            g.node(name, 20.0, 20.0, Some(layer));
        }
        g.edge(0, 1, Kind::Solid, 0);
        g.edge(2, 3, Kind::Solid, 1);
        g
    }

    fn rects() -> Vec<Rect> {
        vec![
            Rect { x: 0.0, y: 40.0, w: 20.0, h: 20.0 },
            Rect { x: 200.0, y: 40.0, w: 20.0, h: 20.0 },
            Rect { x: 0.0, y: 0.0, w: 20.0, h: 20.0 },
            Rect { x: 200.0, y: 100.0, w: 20.0, h: 20.0 },
        ]
    }

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y)
    }

    fn good() -> Layout {
        Layout {
            nodes: rects(),
            edges: vec![vec![p(20.0, 50.0), p(200.0, 50.0)], vec![p(20.0, 10.0), p(100.0, 10.0), p(100.0, 110.0), p(200.0, 110.0)]],
            junctions: Vec::new(),
            hops: vec![Hop { edge: 0, at: p(100.0, 50.0) }],
        }
    }

    #[test]
    fn a_good_layout_keeps_every_rule() {
        assert_eq!(check(&two(), &good()), Report::default());
    }

    #[test]
    fn finds_slanted_segments() {
        let mut l = good();
        l.edges[0] = vec![p(20.0, 50.0), p(200.0, 52.0)];
        assert!(!check(&two(), &l).orthogonal.is_empty());
    }

    #[test]
    fn finds_lines_through_boxes() {
        let mut l = good();
        l.nodes[2] = Rect { x: 90.0, y: 30.0, w: 20.0, h: 30.0 };
        assert!(!check(&two(), &l).through_box.is_empty());
    }

    #[test]
    fn finds_flows_sharing_a_stretch() {
        let mut l = good();
        l.edges[1] = vec![p(20.0, 50.0), p(100.0, 50.0), p(100.0, 110.0), p(200.0, 110.0)];
        l.hops.clear();
        assert!(!check(&two(), &l).flows_apart.is_empty());
    }

    #[test]
    fn finds_a_flow_not_on_one_trunk() {
        let mut g = two();
        g.edges[1].flow = 0;
        g.edges[1].from = 0;
        let mut l = good();
        // the same flow, but leaving from another point
        l.edges[1] = vec![p(20.0, 45.0), p(60.0, 45.0), p(60.0, 110.0), p(200.0, 110.0)];
        l.hops.clear();
        assert!(!check(&g, &l).trunks.is_empty());
    }

    #[test]
    fn finds_a_flow_crossing_itself_and_hops_within_it() {
        let mut g = two();
        g.edges[1].flow = 0;
        let l = good();
        let r = check(&g, &l);
        assert!(!r.no_hops_within_flow.is_empty());
    }

    #[test]
    fn a_hop_on_a_shared_trunk_is_not_over_its_own_flow() {
        // A's flow 0 runs to B and on a shared trunk to E; C-D (flow 1) crosses the trunk: both trunk edges hop
        let mut g = two();
        let e = g.node("E", 20.0, 20.0, Some(1));
        g.edges.push(crate::Edge { from: 0, to: e, kind: Kind::Solid, flow: 0, tag: 0 });
        let mut l = good();
        l.nodes.push(Rect { x: 200.0, y: 0.0, w: 20.0, h: 20.0 });
        l.edges.push(vec![p(20.0, 50.0), p(150.0, 50.0), p(150.0, 10.0), p(200.0, 10.0)]);
        l.hops.push(Hop { edge: 2, at: p(100.0, 50.0) });
        let r = check(&g, &l);
        assert!(r.no_hops_within_flow.is_empty() && r.hops.is_empty(), "{r:#?}");
    }

    #[test]
    fn finds_missing_misplaced_and_stray_hops() {
        let mut l = good();
        l.hops.clear();
        assert!(!check(&two(), &l).hops.is_empty(), "a crossing without a hop");
        let mut l = good();
        l.hops = vec![Hop { edge: 1, at: p(100.0, 50.0) }];
        assert!(!check(&two(), &l).hops.is_empty(), "a hop on an upright stretch");
        let mut l = good();
        l.edges[0] = vec![p(20.0, 50.0), p(104.0, 50.0), p(104.0, 56.0), p(200.0, 56.0)];
        assert!(!check(&two(), &l).hops.is_empty(), "a hop near a corner");
        let mut l = good();
        l.hops.push(Hop { edge: 0, at: p(150.0, 50.0) });
        assert!(!check(&two(), &l).hops.is_empty(), "a hop where nothing crosses");
    }

    #[test]
    fn a_dotted_line_gives_way() {
        // edge 1 dotted, crossing the solid edge 0 on its upright stretch: the dotted one hops there
        let mut g = two();
        g.edges[1].kind = Kind::Dotted;
        let mut l = good();
        assert!(!check(&g, &l).hops.is_empty(), "the solid line hops over a dotted one");
        l.hops = vec![Hop { edge: 1, at: p(100.0, 50.0) }];
        assert_eq!(check(&g, &l), Report::default());
    }
}
