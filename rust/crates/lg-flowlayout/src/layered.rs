//! The first stages: cycle breaking, layering and dummy nodes. The result is a proper layered graph: every edge
//! steps exactly one layer forward through a chain of vertices (its source, a dummy in each layer it skips, its
//! target). Edges inside one layer (both ends pinned to it) are kept apart as flat edges for the routing.

use crate::Graph;
use std::collections::BTreeMap;

/// A vertex of the layered graph: a box, or a dummy a long edge passes a layer through.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Vertex {
    /// The box, for a real vertex.
    pub node: Option<usize>,
    pub layer: u32,
    /// Its size along the layer (a dummy is a line: no width, a little height).
    pub w: f64,
    pub h: f64,
}

/// The layered graph.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Layered {
    pub vertices: Vec<Vertex>,
    /// The vertices of each layer (in no particular order yet).
    pub layers: Vec<Vec<usize>>,
    /// Each edge's chain of vertices, in layer order (for a reversed edge from its target to its source); empty for
    /// a flat edge.
    pub chains: Vec<Vec<usize>>,
    /// Whether an edge was turned round to break a cycle (it is drawn from its source all the same).
    pub reversed: Vec<bool>,
    /// The edges inside one layer.
    pub flat: Vec<usize>,
}

/// A dummy's height: room for the line passing through.
pub(crate) const DUMMY_H: f64 = 12.0;

/// Breaks the cycles: which edges to turn round. An edge against the pinned layers is turned; among the rest a
/// depth-first search (from the boxes in index order) turns the edges closing a cycle.
pub(crate) fn break_cycles(g: &Graph) -> Vec<bool> {
    let n = g.nodes.len();
    let mut rev = vec![false; g.edges.len()];
    let mut free_edges: Vec<usize> = Vec::new();
    for (k, e) in g.edges.iter().enumerate() {
        match (g.nodes[e.from].layer, g.nodes[e.to].layer) {
            (Some(a), Some(b)) => rev[k] = b < a,
            _ => free_edges.push(k),
        }
    }
    // depth-first over the edges with a free end; an edge to a box still on the stack closes a cycle
    let mut state = vec![0u8; n]; // 0 new, 1 on the stack, 2 done
    let out: Vec<Vec<usize>> = (0..n).map(|v| free_edges.iter().copied().filter(|&k| g.edges[k].from == v).collect()).collect();
    for start in 0..n {
        if state[start] != 0 {
            continue;
        }
        let mut stack: Vec<(usize, usize)> = vec![(start, 0)];
        state[start] = 1;
        while let Some(&mut (v, ref mut i)) = stack.last_mut() {
            if let Some(&k) = out[v].get(*i) {
                *i += 1;
                let w = g.edges[k].to;
                match state[w] {
                    0 => {
                        state[w] = 1;
                        stack.push((w, 0));
                    }
                    1 => rev[k] = true,
                    _ => {}
                }
            } else {
                state[v] = 2;
                stack.pop();
            }
        }
    }
    rev
}

/// The layer of each box: pinned ones keep theirs; a free one comes after every box before it (the longest path),
/// then moves on as far as the boxes after it allow (shorter edges).
pub(crate) fn assign_layers(g: &Graph, rev: &[bool]) -> Vec<u32> {
    let n = g.nodes.len();
    let dir = |k: usize| {
        let e = &g.edges[k];
        if rev[k] { (e.to, e.from) } else { (e.from, e.to) }
    };
    let mut layer: Vec<u32> = g.nodes.iter().map(|nd| nd.layer.unwrap_or(0)).collect();
    for _ in 0..=n {
        let mut changed = false;
        for k in 0..g.edges.len() {
            let (a, b) = dir(k);
            if a != b && g.nodes[b].layer.is_none() && layer[b] < layer[a] + 1 {
                layer[b] = layer[a] + 1;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // free boxes with boxes after them: as late as those allow
    for _ in 0..=n {
        let mut changed = false;
        for v in 0..n {
            if g.nodes[v].layer.is_some() {
                continue;
            }
            let next = (0..g.edges.len()).filter(|&k| dir(k).0 == v && dir(k).1 != v).map(|k| layer[dir(k).1]).min();
            if let Some(m) = next
                && m >= 1
                && m - 1 > layer[v]
            {
                layer[v] = m - 1;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    layer
}

/// The proper layered graph: boxes in their layers, and a dummy in each layer a long edge skips. Edges of one flow
/// (going the same way) share their dummies, so they run on one trunk until one of them ends.
#[cfg(test)]
pub(crate) fn build(g: &Graph) -> Layered {
    build_with(g, false)
}

/// As [`build`]; `late`: the lines of one flow from several sources keep their own dummies all the way and only meet
/// at their target's port (else they share them from the first layer they both pass, joining early).
pub(crate) fn build_with(g: &Graph, late: bool) -> Layered {
    let rev = break_cycles(g);
    let layer = assign_layers(g, &rev);
    let mut l = Layered { reversed: rev.clone(), ..Default::default() };
    for (i, nd) in g.nodes.iter().enumerate() {
        l.vertices.push(Vertex { node: Some(i), layer: layer[i], w: nd.w, h: nd.h });
    }
    let mut dummies: BTreeMap<(u32, bool, u32, usize), usize> = BTreeMap::new();
    for (k, e) in g.edges.iter().enumerate() {
        let (a, b) = if rev[k] { (e.to, e.from) } else { (e.from, e.to) };
        if layer[a] == layer[b] {
            l.flat.push(k);
            l.chains.push(Vec::new());
            continue;
        }
        let mut chain = vec![a];
        for ly in layer[a] + 1..layer[b] {
            let own = if late { a } else { usize::MAX };
            let d = *dummies.entry((e.flow, rev[k], ly, own)).or_insert_with(|| {
                l.vertices.push(Vertex { node: None, layer: ly, w: 0.0, h: DUMMY_H });
                l.vertices.len() - 1
            });
            chain.push(d);
        }
        chain.push(b);
        l.chains.push(chain);
    }
    let layers = l.vertices.iter().map(|v| v.layer).max().map_or(0, |m| m as usize + 1);
    l.layers = vec![Vec::new(); layers];
    for (i, v) in l.vertices.iter().enumerate() {
        l.layers[v.layer as usize].push(i);
    }
    l
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures;

    /// Every step of every chain goes one layer forward.
    fn proper(l: &Layered) -> bool {
        l.chains.iter().all(|c| c.windows(2).all(|w| l.vertices[w[1]].layer == l.vertices[w[0]].layer + 1))
    }

    #[test]
    fn breaks_a_cycle_by_turning_one_edge() {
        let g = fixtures::cycle();
        let rev = break_cycles(&g);
        assert_eq!(rev.iter().filter(|r| **r).count(), 1);
        // C -> A closes it
        assert!(rev[2]);
        let l = build(&g);
        assert!(proper(&l));
        assert!(l.flat.is_empty());
    }

    #[test]
    fn keeps_pinned_layers_and_steps_forward() {
        for (name, g) in fixtures::all() {
            let l = build(&g);
            for (i, nd) in g.nodes.iter().enumerate() {
                if let Some(p) = nd.layer {
                    assert_eq!(l.vertices[i].layer, p, "{name}: box {i}");
                }
            }
            assert!(proper(&l), "{name}");
            // a chain runs from the edge's source to its target (the other way round when turned)
            for (k, e) in g.edges.iter().enumerate() {
                let c = &l.chains[k];
                if c.is_empty() {
                    assert!(l.flat.contains(&k), "{name}: edge {k}");
                    continue;
                }
                let (a, b) = if l.reversed[k] { (e.to, e.from) } else { (e.from, e.to) };
                assert_eq!((c[0], c[c.len() - 1]), (a, b), "{name}: edge {k}");
            }
        }
    }

    #[test]
    fn a_long_edge_gets_a_dummy_in_each_layer_it_skips() {
        let g = fixtures::long_edge();
        let l = build(&g);
        // A -> D skips B's and C's layers
        assert_eq!(l.chains[3].len(), 4);
        assert!(l.chains[3][1..3].iter().all(|&d| l.vertices[d].node.is_none()));
    }

    #[test]
    fn edges_of_one_flow_share_their_dummies() {
        // the screenshot: the one-of-several (2) to Travel of the Decade (11) and Spectral (6) to it are two
        // flows; Abyss (0) to Tunnel Rat's goal (10) skips three layers alone
        let g = fixtures::screenshot();
        let l = build(&g);
        let abyss_tunnel = g.edges.iter().position(|e| e.from == 0 && e.to == 10).unwrap();
        assert_eq!(l.chains[abyss_tunnel].len(), 5);
        // a flow with two edges through the same layer: one dummy for both
        let mut g = fixtures::long_edge();
        g.edges[3].flow = 9;
        let extra = g.node("E", 80.0, 40.0, Some(3));
        g.edges.push(crate::Edge { from: 0, to: extra, kind: crate::Kind::Solid, flow: 9, tag: 1 });
        let l = build(&g);
        assert_eq!(l.chains[3][1..3], l.chains[4][1..3]);
    }

    #[test]
    fn edges_inside_a_layer_are_flat() {
        let g = fixtures::dotted();
        let l = build(&g);
        let inside = g.edges.iter().position(|e| g.nodes[e.from].name == "E").unwrap();
        assert_eq!(l.flat, vec![inside]);
    }
}
