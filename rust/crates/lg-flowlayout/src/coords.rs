//! Coordinate assignment: where each vertex stands in its layer (its centre's height). Lines attach at ports: on a
//! vertex's right side one per flow leaving it (a trunk), on its left side one per step arriving, each side's ports
//! spread over its height in the order of the vertices at their other ends. Each vertex wants its ports level with
//! the ports they connect to in the layers before and after: the weighted median of those (one line exactly straight).
//! A layer is placed by priority (the steps of long edges most of all, so they run straight): the most important
//! vertices where they wish, the others giving way, the order and the gaps kept. Sweeps down and up repeat it.

use crate::Graph;
use crate::layered::Layered;
use std::collections::HashMap;

/// How strongly a step pulls its two ends level: between two dummies (a long edge) most, a dummy and a box less, two
/// boxes least.
fn pull(l: &Layered, a: usize, b: usize) -> f64 {
    match (l.vertices[a].node.is_none(), l.vertices[b].node.is_none()) {
        (true, true) => 8.0,
        (true, false) | (false, true) => 2.0,
        _ => 1.0,
    }
}

/// The steps between layers, each once, as (upper, lower vertex, flow).
pub(crate) fn steps(g: &Graph, l: &Layered) -> Vec<(usize, usize, u32)> {
    let mut out: Vec<(usize, usize, u32)> = Vec::new();
    for (k, chain) in l.chains.iter().enumerate() {
        for w in chain.windows(2) {
            let s = (w[0], w[1], g.edges[k].flow);
            if !out.contains(&s) {
                out.push(s);
            }
        }
    }
    out
}

/// Where each step leaves its upper vertex and reaches its lower one, as offsets from their centres.
#[derive(Debug, Clone, Default)]
pub(crate) struct Ports {
    pub out: std::collections::HashMap<(usize, usize, u32), f64>,
    pub into: std::collections::HashMap<(usize, usize, u32), f64>,
    /// An edge inside a layer: where it leaves its source and reaches its target, both on their right sides.
    pub flat: std::collections::HashMap<usize, (f64, f64)>,
}

/// The ports: on a vertex's right side one per flow leaving (in the order of the highest vertex it goes to), on its
/// left side one per step arriving (in the order of the vertex it comes from); spread evenly over the vertex's height
/// (a dummy has one, its centre).
pub(crate) fn ports(g: &Graph, l: &Layered, order: &[Vec<usize>]) -> Ports {
    let mut pos = vec![0usize; l.vertices.len()];
    for layer in order {
        for (i, &v) in layer.iter().enumerate() {
            pos[v] = i;
        }
    }
    let st = steps(g, l);
    let spread = |v: usize, k: usize, i: usize| {
        if l.vertices[v].node.is_none() || k <= 1 {
            0.0
        } else {
            let h = l.vertices[v].h;
            (i + 1) as f64 * h / (k + 1) as f64 - h / 2.0
        }
    };
    let mut p = Ports::default();
    for v in 0..l.vertices.len() {
        // the right side: one port per flow leaving, one per edge inside the layer (those to a box above at the
        // top, those to one below at the bottom, the flows between)
        let mut flows: Vec<(usize, u32)> = Vec::new();
        for &(a, b, f) in &st {
            if a == v {
                match flows.iter_mut().find(|x| x.1 == f) {
                    Some(x) => x.0 = x.0.min(pos[b]),
                    None => flows.push((pos[b], f)),
                }
            }
        }
        flows.sort_unstable();
        let flats: Vec<(usize, bool)> = l
            .flat
            .iter()
            .filter_map(|&k| {
                let e = &g.edges[k];
                if e.from == v {
                    Some((k, true))
                } else if e.to == v {
                    Some((k, false))
                } else {
                    None
                }
            })
            .collect();
        let other = |k: usize, from: bool| if from { g.edges[k].to } else { g.edges[k].from };
        let mut above: Vec<(usize, usize, bool)> =
            flats.iter().filter(|(k, f)| pos[other(*k, *f)] < pos[v]).map(|(k, f)| (pos[other(*k, *f)], *k, *f)).collect();
        let mut below: Vec<(usize, usize, bool)> =
            flats.iter().filter(|(k, f)| pos[other(*k, *f)] > pos[v]).map(|(k, f)| (pos[other(*k, *f)], *k, *f)).collect();
        above.sort_unstable();
        below.sort_unstable();
        let total = above.len() + flows.len() + below.len();
        for (i, &(_, k, from)) in above.iter().enumerate() {
            let e = p.flat.entry(k).or_insert((0.0, 0.0));
            if from { e.0 = spread(v, total, i) } else { e.1 = spread(v, total, i) }
        }
        for &(a, b, f) in &st {
            if a == v {
                let i = flows.iter().position(|x| x.1 == f).unwrap_or(0);
                p.out.insert((a, b, f), spread(v, total, above.len() + i));
            }
        }
        for (i, &(_, k, from)) in below.iter().enumerate() {
            let e = p.flat.entry(k).or_insert((0.0, 0.0));
            let at = spread(v, total, above.len() + flows.len() + i);
            if from { e.0 = at } else { e.1 = at }
        }
        // arriving: one port per flow (the lines of a flow from several sources join into it), in the order of the
        // highest vertex each comes from
        let mut ins: Vec<(usize, u32)> = Vec::new();
        for s in st.iter().filter(|s| s.1 == v) {
            match ins.iter_mut().find(|x| x.1 == s.2) {
                Some(x) => x.0 = x.0.min(pos[s.0]),
                None => ins.push((pos[s.0], s.2)),
            }
        }
        ins.sort_unstable();
        // a line going back to an earlier layer leaves this box on its left side: never at a height a line leaves its
        // right side at (the two would read as one line running through the box), the ports spread over more room
        // where they would
        let starts_here = |from: usize, f: u32| {
            l.chains
                .iter()
                .enumerate()
                .any(|(k, c)| l.reversed[k] && g.edges[k].flow == f && c.len() >= 2 && c[c.len() - 1] == v && c[c.len() - 2] == from)
        };
        let right: Vec<f64> = (0..total).map(|i| spread(v, total, i)).collect();
        let is_back = |i: usize| st.iter().any(|s| s.1 == v && s.2 == ins[i].1 && starts_here(s.0, s.2));
        // the slots: the lines arriving from the top in their order, the back lines below them (moved further down
        // while one would leave at a right side port's height; below rather than above: fewer crossings on the routes
        // kept as fixtures)
        let normal: Vec<usize> = (0..ins.len()).filter(|&i| !is_back(i)).collect();
        let back: Vec<usize> = (0..ins.len()).filter(|&i| is_back(i)).collect();
        let place = |extra: usize| -> Vec<usize> {
            let mut slot_of = vec![0usize; ins.len()];
            for (k, &i) in normal.iter().enumerate() {
                slot_of[i] = k;
            }
            for (j, &i) in back.iter().enumerate() {
                slot_of[i] = normal.len() + extra + j;
            }
            slot_of
        };
        let mut extra = 0;
        if !back.is_empty() && total > 0 {
            while extra < 3 {
                let k = ins.len() + extra;
                let slots = place(extra);
                if back.iter().all(|&i| right.iter().all(|r| (spread(v, k, slots[i]) - r).abs() >= 4.0)) {
                    break;
                }
                extra += 1;
            }
        }
        let room = ins.len() + extra;
        let slot_of = place(extra);
        for s in st.iter().filter(|s| s.1 == v) {
            let i = ins.iter().position(|x| x.1 == s.2).unwrap_or(0);
            p.into.insert((s.0, v, s.2), spread(v, room, slot_of[i]));
        }
    }
    p
}

/// Places a layer: each vertex as near its wish as it can be (by its weight), the order and the gaps kept. The least
/// weighted distance from the wishes (pool adjacent violators: vertices too close merge into a block standing at its
/// weighted median), so no direction is preferred and repeated sweeps never drift. A vertex without wishes stays put,
/// giving way to all.
fn by_priority(cur: &[f64], want: &[f64], prio: &[f64], gap: &[f64]) -> Vec<f64> {
    let n = want.len();
    let mut c = vec![0.0; n];
    for i in 1..n {
        c[i] = c[i - 1] + gap[i - 1];
    }
    // with the gaps taken out the heights only need to rise: z = y - c
    struct Block {
        members: Vec<(f64, f64)>,
        z: f64,
        len: usize,
    }
    let mut blocks: Vec<Block> = Vec::new();
    for i in 0..n {
        let w = if prio[i] > 0.0 { prio[i] } else { 1e-3 };
        let t = if prio[i] > 0.0 { want[i] } else { cur[i] } - c[i];
        blocks.push(Block { members: vec![(t, w)], z: t, len: 1 });
        while blocks.len() >= 2 && blocks[blocks.len() - 2].z > blocks[blocks.len() - 1].z - 1e-9 {
            let top = blocks.pop().unwrap();
            let last = blocks.last_mut().unwrap();
            last.members.extend(top.members);
            last.len += top.len;
            last.z = balanced_median(&last.members);
        }
    }
    let mut y = Vec::with_capacity(n);
    for bl in &blocks {
        for _ in 0..bl.len {
            y.push(bl.z + c[y.len()]);
        }
    }
    y
}

/// The weighted median, the middle of the two when the weight splits exactly in half (no side preferred).
fn balanced_median(w: &[(f64, f64)]) -> f64 {
    let mut w = w.to_vec();
    w.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half = w.iter().map(|x| x.1).sum::<f64>() / 2.0;
    let mut acc = 0.0;
    for (k, (v, wt)) in w.iter().enumerate() {
        acc += wt;
        if (acc - half).abs() < 1e-9 && k + 1 < w.len() {
            return (v + w[k + 1].0) / 2.0;
        }
        if acc > half {
            return *v;
        }
    }
    w.last().map_or(0.0, |x| x.0)
}

/// The weighted median of wishes (value, weight): a height one of them gets exactly.
fn median(mut w: Vec<(f64, f64)>) -> f64 {
    w.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half = w.iter().map(|x| x.1).sum::<f64>() / 2.0;
    let mut acc = 0.0;
    for (v, wt) in &w {
        acc += wt;
        if acc >= half - 1e-9 {
            return *v;
        }
    }
    w.last().map_or(0.0, |x| x.0)
}

/// Each vertex's centre height. `gap` is the least room between two vertices of a layer.
/// `partial` (by edge, may be empty): such an edge whose end cannot come level with its start still runs level as far
/// as it can, the rest level with its end (else it is left as placed).
pub(crate) fn assign(g: &Graph, l: &Layered, order: &[Vec<usize>], gap: f64, partial: &[bool]) -> Vec<f64> {
    let n = l.vertices.len();
    let st = steps(g, l);
    let pt = ports(g, l, order);
    let room = |a: usize, b: usize| (l.vertices[a].h + l.vertices[b].h) / 2.0 + gap;
    // each vertex's steps (indices into `st`): arriving at it, leaving it
    let mut arriving: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut leaving: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (k, &(a, b, _)) in st.iter().enumerate() {
        arriving[b].push(k);
        leaving[a].push(k);
    }
    // to start: stacked
    let mut y = vec![0.0f64; n];
    for layer in order {
        let mut at = 0.0;
        for (i, &v) in layer.iter().enumerate() {
            if i > 0 {
                at += room(layer[i - 1], v);
            }
            y[v] = at;
        }
    }
    let place = |y: &mut Vec<f64>, ly: usize, up: bool, down: bool| {
        let layer = &order[ly];
        let mut want = Vec::with_capacity(layer.len());
        let mut weight = Vec::with_capacity(layer.len());
        for &v in layer {
            let mut wishes: Vec<(f64, f64)> = Vec::new();
            let mut w = 0.0;
            let ups = if up { arriving[v].as_slice() } else { &[] };
            let downs = if down { leaving[v].as_slice() } else { &[] };
            for &k in ups.iter().chain(downs) {
                let (a, b, f) = st[k];
                // where this vertex's centre must be for the step's two ports to be level
                let (o_out, o_in) = (pt.out[&(a, b, f)], pt.into[&(a, b, f)]);
                let t = if b == v { y[a] + o_out - o_in } else { y[b] + o_in - o_out };
                let p = pull(l, a, b);
                wishes.push((t, p));
                w += p;
            }
            if w > 0.0 {
                want.push(median(wishes));
                weight.push(w);
            } else {
                // nothing to follow: stay, given way to by all
                want.push(y[v]);
                weight.push(0.0);
            }
        }
        let gaps: Vec<f64> = layer.windows(2).map(|p| room(p[0], p[1])).collect();
        let cur: Vec<f64> = layer.iter().map(|&v| y[v]).collect();
        let placed = by_priority(&cur, &want, &weight, &gaps);
        for (i, &v) in layer.iter().enumerate() {
            y[v] = placed[i];
        }
    };
    for _ in 0..12 {
        for ly in 1..order.len() {
            place(&mut y, ly, true, false);
        }
        for ly in (0..order.len().saturating_sub(1)).rev() {
            place(&mut y, ly, false, true);
        }
    }
    for ly in 0..order.len() {
        place(&mut y, ly, true, true);
    }
    // straight where nothing holds a line: its dummies and its end, when they carry only it (a box at the end with no
    // other line in or out), level with where it leaves, wherever their neighbours leave the room. Where the end cannot
    // come level, the dummies that can follow the start, and the rest the end: one jog at most
    let at: HashMap<(usize, usize, u32), usize> = st.iter().enumerate().map(|(k, s)| (*s, k)).collect();
    let mut slot = vec![(0usize, 0usize); n];
    for (ly, layer) in order.iter().enumerate() {
        for (i, &v) in layer.iter().enumerate() {
            slot[v] = (ly, i);
        }
    }
    for (k, chain) in l.chains.iter().enumerate() {
        if chain.len() < 2 {
            continue;
        }
        let f = g.edges[k].flow;
        let own: Vec<usize> = chain.windows(2).map(|w| at[&(w[0], w[1], f)]).collect();
        // the chain's vertex j (j >= 1) carries only this line
        let alone = |j: usize| {
            let v = chain[j];
            arriving[v] == [own[j - 1]] && (leaving[v].is_empty() || own.get(j).is_some_and(|s| leaving[v] == [*s]))
        };
        let fits = |y: &[f64], v: usize, t: f64| {
            let (ly, i) = slot[v];
            let layer = &order[ly];
            let above = i.checked_sub(1).map(|j| layer[j]);
            let below = layer.get(i + 1).copied();
            !(above.is_some_and(|u| t - y[u] < room(u, v) - 1e-9) || below.is_some_and(|u| y[u] - t < room(v, u) - 1e-9))
        };
        let port = |a: usize, b: usize| pt.out[&(a, b, f)] - pt.into[&(a, b, f)];
        // from the start: as far as the line can run level
        let mut moved = 0; // chain[1..=moved] placed
        let mut was: Vec<(usize, f64)> = Vec::new();
        for j in 1..chain.len() {
            let t = y[chain[j - 1]] + port(chain[j - 1], chain[j]);
            if !alone(j) || !fits(&y, chain[j], t) {
                break;
            }
            was.push((chain[j], y[chain[j]]));
            y[chain[j]] = t;
            moved = j;
        }
        if !partial.get(k).copied().unwrap_or(false) {
            if moved + 1 < chain.len() {
                for (v, t) in was {
                    y[v] = t;
                }
            }
            continue;
        }
        // from the end back: the dummies left level with it
        for j in (moved + 1..chain.len() - 1).rev() {
            let t = y[chain[j + 1]] - port(chain[j], chain[j + 1]);
            if !alone(j) || !fits(&y, chain[j], t) {
                break;
            }
            y[chain[j]] = t;
        }
    }
    // no empty bands: where no vertex of any layer stands for more than two gaps, everything below moves up (lines
    // only run straight across such a band, so they just get shorter)
    let mut spans: Vec<(f64, f64)> = (0..n).map(|v| (y[v] - l.vertices[v].h / 2.0, y[v] + l.vertices[v].h / 2.0)).collect();
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut cuts: Vec<(f64, f64)> = Vec::new(); // (from height, by how much)
    let mut reach = f64::MIN;
    for (lo, hi) in spans {
        if reach > f64::MIN && lo - reach > 2.0 * gap {
            cuts.push((lo, lo - reach - 2.0 * gap));
        }
        reach = reach.max(hi);
    }
    for v in 0..n {
        let top_v = y[v] - l.vertices[v].h / 2.0;
        y[v] -= cuts.iter().filter(|c| top_v >= c.0 - 1e-9).map(|c| c.1).sum::<f64>();
    }
    // from the top
    let top = (0..n).map(|v| y[v] - l.vertices[v].h / 2.0).fold(f64::MAX, f64::min);
    if top.is_finite() {
        for v in y.iter_mut() {
            *v -= top;
        }
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fixtures, layered, order};

    fn placed(g: &Graph) -> (Layered, Vec<Vec<usize>>, Vec<f64>) {
        let l = layered::build(g);
        let ord = order::minimise(g, &l);
        let y = assign(g, &l, &ord, 20.0, &[]);
        (l, ord, y)
    }

    #[test]
    fn keeps_the_order_and_the_gaps() {
        for (name, g) in fixtures::all() {
            let (l, ord, y) = placed(&g);
            for layer in &ord {
                for p in layer.windows(2) {
                    let need = (l.vertices[p[0]].h + l.vertices[p[1]].h) / 2.0 + 20.0;
                    assert!(y[p[1]] - y[p[0]] >= need - 1e-6, "{name}");
                }
            }
        }
    }

    #[test]
    fn a_long_edge_runs_straight() {
        let g = fixtures::long_edge();
        let (l, _, y) = placed(&g);
        let c = &l.chains[3];
        assert!((y[c[1]] - y[c[2]]).abs() < 1e-6, "its dummies level");
    }

    #[test]
    fn a_fan_centres_on_its_branches() {
        let g = fixtures::fan_out();
        let (_, _, y) = placed(&g);
        let mid = (y[1] + y[2] + y[3]) / 3.0;
        assert!((y[0] - mid).abs() < 1.0, "{} vs {mid}", y[0]);
    }

    #[test]
    fn a_line_to_a_lone_box_runs_straight() {
        // A sits low in a packed column (B, C above it); its only line goes far to T, which nothing else reaches:
        // T and the dummies on the way come level with A, not A's line bending to meet them
        let mut g = Graph::default();
        let b = g.node("B", 20.0, 40.0, Some(0));
        let c = g.node("C", 20.0, 40.0, Some(0));
        let a = g.node("A", 20.0, 40.0, Some(0));
        let u = g.node("U", 20.0, 40.0, Some(1));
        let t = g.node("T", 20.0, 40.0, Some(3));
        g.edge(b, u, crate::Kind::Solid, 0);
        g.edge(c, u, crate::Kind::Solid, 1);
        g.edge(a, t, crate::Kind::Solid, 2);
        let l = crate::layout(&g, &Default::default());
        let line = &l.edges[2];
        assert_eq!(line.len(), 2, "one straight stretch: {line:?}");
    }

    #[test]
    fn the_more_important_keeps_its_wish() {
        // two wishing the same height, 30 apart at least: the second (more important) stays, the first gives way
        assert_eq!(by_priority(&[0.0, 30.0], &[10.0, 10.0], &[1.0, 5.0], &[30.0]), vec![-20.0, 10.0]);
        // no conflict: each where it wishes
        assert_eq!(by_priority(&[0.0, 30.0], &[0.0, 100.0], &[1.0, 1.0], &[30.0]), vec![0.0, 100.0]);
        assert_eq!(median(vec![(0.0, 1.0), (10.0, 3.0)]), 10.0);
    }
}
