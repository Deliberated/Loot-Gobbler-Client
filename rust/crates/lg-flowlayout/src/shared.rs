//! How many edges of its flow each stretch of a line carries (a trunk carries all the edges on it), for drawing
//! merged lines thicker: each edge's line cut into runs of stretches carrying the same number.

use crate::rules::{on, segs};
use crate::{Graph, Layout, Point};

/// A run of an edge's line: its points and how many edges of the flow run along it.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub points: Vec<Point>,
    pub carries: usize,
}

fn same(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() < 0.5 && (a.y - b.y).abs() < 0.5
}

/// Each edge's line as runs. A line is first cut wherever another line of its flow joins or leaves it, so shared
/// stretches match exactly; then each stretch is counted.
pub fn runs(g: &Graph, l: &Layout) -> Vec<Vec<Run>> {
    let n = g.edges.len().min(l.edges.len());
    // each line cut at the other lines' points of its flow lying on it
    let cut: Vec<Vec<Point>> = (0..n)
        .map(|k| {
            let flow = g.edges[k].flow;
            let others: Vec<Point> =
                (0..n).filter(|&j| j != k && g.edges[j].flow == flow).flat_map(|j| l.edges[j].iter().copied()).collect();
            let mut out: Vec<Point> = Vec::new();
            for s in segs(&l.edges[k]) {
                if out.is_empty() {
                    out.push(s.0);
                }
                let mut inside: Vec<Point> = others.iter().copied().filter(|p| on(*p, s) && !same(*p, s.0) && !same(*p, s.1)).collect();
                let d = |p: &Point| (p.x - s.0.x).abs() + (p.y - s.0.y).abs();
                inside.sort_by(|a, b| d(a).total_cmp(&d(b)));
                inside.dedup_by(|a, b| same(*a, *b));
                out.extend(inside);
                out.push(s.1);
            }
            out
        })
        .collect();
    // each stretch: how many lines of the flow have it
    let carries = |k: usize, a: Point, b: Point| {
        let flow = g.edges[k].flow;
        (0..n)
            .filter(|&j| g.edges[j].flow == flow)
            .filter(|&j| cut[j].windows(2).any(|w| (same(w[0], a) && same(w[1], b)) || (same(w[0], b) && same(w[1], a))))
            .count()
            .max(1)
    };
    (0..n)
        .map(|k| {
            let mut runs: Vec<Run> = Vec::new();
            for w in cut[k].windows(2) {
                let c = carries(k, w[0], w[1]);
                match runs.last_mut() {
                    Some(r) if r.carries == c => r.points.push(w[1]),
                    _ => runs.push(Run { points: vec![w[0], w[1]], carries: c }),
                }
            }
            runs
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, fixtures, layout};

    #[test]
    fn a_trunk_carries_its_edges() {
        let mut g = Graph::default();
        for name in ["A", "B", "C"] {
            g.node(name, 10.0, 10.0, None);
        }
        g.edge(0, 1, Kind::Solid, 0);
        g.edge(0, 2, Kind::Solid, 0);
        let p = Point::new;
        let l = Layout {
            nodes: Vec::new(),
            edges: vec![vec![p(0.0, 0.0), p(100.0, 0.0)], vec![p(0.0, 0.0), p(50.0, 0.0), p(50.0, 40.0), p(100.0, 40.0)]],
            junctions: Vec::new(),
            hops: Vec::new(),
        };
        let r = runs(&g, &l);
        // the first: the trunk (two), then alone (one)
        assert_eq!(r[0].iter().map(|x| x.carries).collect::<Vec<_>>(), vec![2, 1]);
        assert_eq!(r[0][0].points, vec![p(0.0, 0.0), p(50.0, 0.0)]);
        assert_eq!(r[1].iter().map(|x| x.carries).collect::<Vec<_>>(), vec![2, 1]);
    }

    #[test]
    fn a_fan_out_shares_its_start() {
        let g = fixtures::fan_out();
        let r = runs(&g, &layout(&g, &Default::default()));
        assert!(r.iter().all(|e| e[0].carries == 3), "{r:?}");
    }
}
