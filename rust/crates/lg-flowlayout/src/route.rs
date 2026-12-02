//! Orthogonal routing. In each gap between two layers every flow leaving a port gets a lane of its own: its trunk
//! runs level out of the port to the lane, upright along it, and branches off level to each vertex it goes to
//! (junctions where it splits). Different flows never share a lane, so they never share a stretch. The lanes of a gap
//! are ordered to cross the fewest lines, never so that one flow's level stretch would run along another's; a gap is
//! as wide as its lanes need. An edge inside a layer leaves and enters on the right sides and turns in a lane next to
//! the layer.

use crate::coords::{Ports, steps};
use crate::layered::Layered;
use crate::{Graph, Junction, Options, Point, Rect};
use std::collections::BTreeMap;

/// Room per lane in a gap.
const LANE: f64 = 16.0;

/// A flow leaving one port into a gap: the port's height, and the heights it reaches across the gap (per vertex).
#[derive(Debug, Clone)]
struct Group {
    flow: u32,
    from: usize,
    y: f64,
    to: Vec<(usize, f64)>,
}

impl Group {
    fn upright(&self) -> bool {
        self.to.iter().any(|t| (t.1 - self.y).abs() > 0.5)
    }
    fn span(&self) -> (f64, f64) {
        self.to.iter().fold((self.y, self.y), |(lo, hi), t| (lo.min(t.1), hi.max(t.1)))
    }
}

/// What routing returns: the boxes' rectangles (now the gaps are known), the polylines, the junctions.
pub(crate) struct Routed {
    pub rects: Vec<Rect>,
    pub edges: Vec<Vec<Point>>,
    pub junctions: Vec<Junction>,
}

/// How often the lines of an order of lanes cross, plus a heavy cost for any order making two flows' level stretches
/// run along each other (a group leaving at the height another arrives at must turn left of it).
fn cost(groups: &[&Group], order: &[usize]) -> usize {
    let mut k = 0;
    for (pi, &i) in order.iter().enumerate() {
        for &j in &order[pi + 1..] {
            // i turns left of j
            let (a, b) = (groups[i], groups[j]);
            let (alo, ahi) = a.span();
            let (blo, bhi) = b.span();
            // b's line in crosses a's upright stretch; a's lines out cross b's (never within one flow: its lines
            // from two sources only join)
            let w = if a.flow == b.flow { 1000 } else { 1 };
            if a.upright() && b.y > alo + 0.5 && b.y < ahi - 0.5 {
                k += w;
            }
            if b.upright() {
                k += w * a.to.iter().filter(|t| t.1 > blo + 0.5 && t.1 < bhi - 0.5).count();
            }
            // b leaving at a height a arrives at: b's line in would run along a's line out
            if a.to.iter().any(|t| (t.1 - b.y).abs() < 0.5) {
                k += 1000;
            }
        }
    }
    k
}

/// The order of a gap's lanes crossing the fewest (every order up to seven lanes; more: by the heights they leave at).
fn lane_order(groups: &[&Group]) -> Vec<usize> {
    let n = groups.len();
    let mut best: Vec<usize> = (0..n).collect();
    best.sort_by(|a, b| groups[*a].y.total_cmp(&groups[*b].y).then(a.cmp(b)));
    if !(2..=7).contains(&n) {
        return best;
    }
    let mut best_cost = cost(groups, &best);
    let mut perm: Vec<usize> = best.clone();
    let mut c = vec![0usize; n];
    let mut i = 0;
    while i < n {
        if c[i] < i {
            if i % 2 == 0 {
                perm.swap(0, i);
            } else {
                perm.swap(c[i], i);
            }
            let k = cost(groups, &perm);
            if k < best_cost {
                best_cost = k;
                best = perm.clone();
            }
            c[i] += 1;
            i = 0;
        } else {
            c[i] = 0;
            i += 1;
        }
    }
    best
}

/// Adds a point to a polyline, leaving out repeats and points in the middle of a straight stretch.
pub(crate) fn push(pts: &mut Vec<Point>, p: Point) {
    if pts.last().is_some_and(|q| (q.x - p.x).abs() < 1e-9 && (q.y - p.y).abs() < 1e-9) {
        return;
    }
    if pts.len() >= 2 {
        let (a, b) = (pts[pts.len() - 2], pts[pts.len() - 1]);
        let straight = ((a.x - b.x).abs() < 1e-9 && (b.x - p.x).abs() < 1e-9) || ((a.y - b.y).abs() < 1e-9 && (b.y - p.y).abs() < 1e-9);
        if straight {
            pts.pop();
        }
    }
    pts.push(p);
}

pub(crate) fn route(g: &Graph, l: &Layered, order: &[Vec<usize>], cy: &[f64], pt: &Ports, o: &Options) -> Routed {
    let nl = order.len();
    let mut width = vec![0.0f64; nl];
    for v in &l.vertices {
        width[v.layer as usize] = width[v.layer as usize].max(v.w);
    }
    let st = steps(g, l);
    // the groups of each gap: a flow leaving a vertex
    let mut gaps: Vec<Vec<Group>> = vec![Vec::new(); nl.saturating_sub(1)];
    for &(a, b, f) in &st {
        let ly = l.vertices[a].layer as usize;
        let y = cy[a] + pt.out[&(a, b, f)];
        let to = (b, cy[b] + pt.into[&(a, b, f)]);
        match gaps[ly].iter_mut().find(|gr| gr.from == a && gr.flow == f) {
            Some(gr) => gr.to.push(to),
            None => gaps[ly].push(Group { flow: f, from: a, y, to: vec![to] }),
        }
    }
    // edges inside a layer: in the gap after it, next to it
    let mut flats_of: Vec<Vec<usize>> = vec![Vec::new(); nl];
    for &k in &l.flat {
        flats_of[l.vertices[g.edges[k].from].layer as usize].push(k);
    }
    // each gap's lanes: the edges inside the layer first, then the groups turning there, in the best order
    let mut lanes_of: Vec<Vec<usize>> = Vec::with_capacity(gaps.len());
    let mut gap_w = vec![o.layer_gap; nl];
    for (ly, groups) in gaps.iter().enumerate() {
        let turning: Vec<usize> = (0..groups.len()).filter(|&i| groups[i].upright()).collect();
        let refs: Vec<&Group> = turning.iter().map(|&i| &groups[i]).collect();
        let ord: Vec<usize> = lane_order(&refs).into_iter().map(|i| turning[i]).collect();
        let m = flats_of[ly].len() + ord.len();
        gap_w[ly] = o.layer_gap.max((m + 1) as f64 * LANE);
        lanes_of.push(ord);
    }
    if let Some(last) = flats_of.last()
        && !last.is_empty()
    {
        gap_w[nl - 1] = o.layer_gap.max((last.len() + 1) as f64 * LANE);
    }
    let mut x = vec![0.0f64; nl];
    for ly in 1..nl {
        x[ly] = x[ly - 1] + width[ly - 1] + gap_w[ly - 1];
    }
    let rects: Vec<Rect> = l
        .vertices
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let ly = v.layer as usize;
            let w = if v.node.is_some() { v.w } else { width[ly] };
            Rect { x: x[ly], y: cy[i] - v.h / 2.0, w, h: v.h }
        })
        .collect();
    // each lane's x
    let lane_x = |ly: usize, i: usize| {
        let m = flats_of[ly].len() + lanes_of.get(ly).map_or(0, |v| v.len());
        x[ly] + width[ly] + (i + 1) as f64 * gap_w[ly] / (m + 1) as f64
    };
    let mut group_lane: BTreeMap<(usize, usize), f64> = BTreeMap::new(); // (gap, group) -> x
    let mut junctions: Vec<Junction> = Vec::new();
    for (ly, ord) in lanes_of.iter().enumerate() {
        for (i, &gi) in ord.iter().enumerate() {
            let lx = lane_x(ly, flats_of[ly].len() + i);
            group_lane.insert((ly, gi), lx);
            // where the flow splits on its lane: three or more ways meeting
            let gr = &gaps[ly][gi];
            let (lo, hi) = gr.span();
            let mut ys: Vec<f64> = gr.to.iter().map(|t| t.1).collect();
            ys.push(gr.y);
            ys.sort_by(f64::total_cmp);
            ys.dedup_by(|a, b| (*a - *b).abs() < 0.5);
            for y in ys {
                let level = usize::from((gr.y - y).abs() < 0.5) + gr.to.iter().filter(|t| (t.1 - y).abs() < 0.5).count();
                let up_down = usize::from(y > lo + 0.5) + usize::from(y < hi - 0.5);
                if level + up_down >= 3 {
                    junctions.push(Junction { at: Point::new(lx, y), flow: gr.flow });
                }
            }
        }
    }
    // where lines of one flow from several sources join: the line from furthest left runs into the port they share,
    // each other lane meets it there
    for (ly, groups) in gaps.iter().enumerate() {
        let mut ins: BTreeMap<(u32, usize), Vec<f64>> = BTreeMap::new();
        for (gi, gr) in groups.iter().enumerate() {
            for t in &gr.to {
                let x = if (t.1 - gr.y).abs() > 0.5 { group_lane.get(&(ly, gi)).copied().unwrap_or(f64::MIN) } else { f64::MIN };
                ins.entry((gr.flow, t.0)).or_default().push(x);
            }
        }
        for ((flow, b), mut xs) in ins {
            if xs.len() < 2 {
                continue;
            }
            xs.sort_by(f64::total_cmp);
            let y = groups.iter().find_map(|gr| gr.to.iter().find(|t| gr.flow == flow && t.0 == b)).map_or(0.0, |t| t.1);
            for &x in &xs[1..] {
                if x > f64::MIN && !junctions.iter().any(|j| j.flow == flow && (j.at.x - x).abs() < 0.5 && (j.at.y - y).abs() < 0.5) {
                    junctions.push(Junction { at: Point::new(x, y), flow });
                }
            }
        }
    }
    // the polylines: each step of a chain out of its vertex, by its group's lane, into the next
    let mut edges: Vec<Vec<Point>> = vec![Vec::new(); g.edges.len()];
    for (k, chain) in l.chains.iter().enumerate() {
        if chain.is_empty() {
            continue;
        }
        let f = g.edges[k].flow;
        let mut pts: Vec<Point> = Vec::new();
        for w in chain.windows(2) {
            let (a, b) = (w[0], w[1]);
            let ly = l.vertices[a].layer as usize;
            let (ya, yb) = (cy[a] + pt.out[&(a, b, f)], cy[b] + pt.into[&(a, b, f)]);
            push(&mut pts, Point::new(rects[a].right(), ya));
            if (ya - yb).abs() > 0.5 {
                let gi = gaps[ly].iter().position(|gr| gr.from == a && gr.flow == f).unwrap_or(0);
                let lx = group_lane.get(&(ly, gi)).copied().unwrap_or(rects[a].right() + gap_w[ly] / 2.0);
                push(&mut pts, Point::new(lx, ya));
                push(&mut pts, Point::new(lx, yb));
            }
            push(&mut pts, Point::new(rects[b].x, yb));
            if l.vertices[b].node.is_none() {
                // through a dummy
                push(&mut pts, Point::new(rects[b].right(), yb));
            }
        }
        if l.reversed[k] {
            pts.reverse();
        }
        edges[k] = pts;
    }
    for (ly, flats) in flats_of.iter().enumerate() {
        for (i, &k) in flats.iter().enumerate() {
            let e = &g.edges[k];
            let (oa, ob) = pt.flat.get(&k).copied().unwrap_or((0.0, 0.0));
            let (ya, yb) = (cy[e.from] + oa, cy[e.to] + ob);
            let lx = lane_x(ly, i);
            let mut pts = Vec::new();
            for p in [Point::new(rects[e.from].right(), ya), Point::new(lx, ya), Point::new(lx, yb), Point::new(rects[e.to].right(), yb)] {
                push(&mut pts, p);
            }
            edges[k] = pts;
        }
    }
    Routed { rects, edges, junctions }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A group of its own flow (`flow`), leaving at `y` for the heights `to`.
    fn group(flow: u32, y: f64, to: &[f64]) -> Group {
        Group { flow, from: flow as usize, y, to: to.iter().map(|t| (0, *t)).collect() }
    }

    #[test]
    fn orders_lanes_to_cross_the_fewest() {
        // a goes down 0 -> 100, b down 50 -> 150: with a left of b, b's line in crosses a's upright stretch and a's
        // line out crosses b's; with b left of a nothing crosses
        let a = group(0, 0.0, &[100.0]);
        let b = group(1, 50.0, &[150.0]);
        let refs = vec![&a, &b];
        assert_eq!(cost(&refs, &[0, 1]), 2);
        assert_eq!(lane_order(&refs), vec![1, 0]);
        assert_eq!(cost(&refs, &[1, 0]), 0);
    }

    #[test]
    fn never_lets_two_flows_run_along_each_other() {
        // b leaves at the height a arrives at: b must turn left of a (else b's line in runs along a's line out)
        let a = group(0, 0.0, &[50.0]);
        let b = group(1, 50.0, &[100.0]);
        let refs = vec![&a, &b];
        assert_eq!(lane_order(&refs), vec![1, 0]);
        assert!(cost(&refs, &[0, 1]) >= 1000);
    }

    #[test]
    fn marks_every_join_with_a_dot() {
        // one flow from three sources into one target: A (top) and B (middle) turn down in lanes, C (bottom) comes in
        // level; where each lane meets the line already there, a dot
        let mut g = Graph::default();
        let a = g.node("A", 20.0, 20.0, Some(0));
        let b = g.node("B", 20.0, 20.0, Some(0));
        let c = g.node("C", 20.0, 20.0, Some(0));
        let t = g.node("T", 20.0, 20.0, Some(1));
        for s in [a, b, c] {
            g.edge(s, t, crate::Kind::Solid, 0);
        }
        let l = crate::layout(&g, &Default::default());
        assert!(crate::rules::check(&g, &l).ok());
        let lanes = l.edges.iter().filter(|e| e.len() > 2).count();
        assert_eq!(l.junctions.len(), lanes.min(2), "{:?}", l.junctions);
    }

    #[test]
    fn never_lets_one_flow_cross_itself() {
        // one flow from two sources into one port at 100: a from 0, c from 50. With a left of c, a's upright stretch
        // would cross c's line in; with c left of a they only join
        let a = group(0, 0.0, &[100.0]);
        let mut c = group(0, 50.0, &[100.0]);
        c.from = 1;
        let refs = vec![&a, &c];
        assert!(cost(&refs, &[0, 1]) >= 1000);
        assert_eq!(lane_order(&refs), vec![1, 0]);
    }
}
