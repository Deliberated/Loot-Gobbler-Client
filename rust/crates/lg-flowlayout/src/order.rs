//! Crossing minimisation: the order of the vertices in each layer. Sweeps forth and back sort each layer by the
//! barycentre of its neighbours in the layer before (after); then neighbouring vertices are swapped where that crosses
//! fewer lines (transposes). The order crossing the fewest is kept, then each vertex is moved to the place in its layer
//! crossing the fewest (sifting: it may jump past several others, which no single swap would pay for). Ties go by index, so the result depends only on
//! the input.

use crate::Graph;
use crate::layered::Layered;

/// The steps between each layer and the next: (upper vertex, lower vertex) pairs, each once (a trunk's shared steps
/// are one), with the flow they carry.
fn steps(g: &Graph, l: &Layered) -> Vec<Vec<(usize, usize, u32)>> {
    let mut out: Vec<Vec<(usize, usize, u32)>> = vec![Vec::new(); l.layers.len()];
    for (k, chain) in l.chains.iter().enumerate() {
        for w in chain.windows(2) {
            let ly = l.vertices[w[0]].layer as usize;
            let step = (w[0], w[1], g.edges[k].flow);
            if !out[ly].contains(&step) {
                out[ly].push(step);
            }
        }
    }
    out
}

/// How often the steps between two layers cross, given each vertex's position.
fn crossings(steps: &[(usize, usize, u32)], pos: &[usize]) -> usize {
    let mut k = 0;
    for (i, a) in steps.iter().enumerate() {
        for b in &steps[i + 1..] {
            if a.0 == b.0 || a.1 == b.1 {
                continue; // from or to one vertex: they meet there, they do not cross
            }
            let (u, v) = (pos[a.0] as i64 - pos[b.0] as i64, pos[a.1] as i64 - pos[b.1] as i64);
            if u * v < 0 {
                k += 1;
            }
        }
    }
    k
}

/// The positions of the vertices in an order.
fn positions(order: &[Vec<usize>], n: usize) -> Vec<usize> {
    let mut pos = vec![0; n];
    for layer in order {
        for (i, &v) in layer.iter().enumerate() {
            pos[v] = i;
        }
    }
    pos
}

/// Every crossing of an order.
#[cfg(test)]
pub(crate) fn total(g: &Graph, l: &Layered, order: &[Vec<usize>]) -> usize {
    let st = steps(g, l);
    let pos = positions(order, l.vertices.len());
    st.iter().map(|s| crossings(s, &pos)).sum()
}

/// The order of each layer crossing the fewest lines found.
pub(crate) fn minimise(g: &Graph, l: &Layered) -> Vec<Vec<usize>> {
    minimise_from(g, l, 0)
}

/// The same from a starting order: the input order (`seed` 0), else the input order shuffled by a fixed sequence
/// (the same seed, the same order).
pub(crate) fn minimise_from(g: &Graph, l: &Layered, seed: u64) -> Vec<Vec<usize>> {
    let n = l.vertices.len();
    let st = steps(g, l);
    let count = |order: &[Vec<usize>]| {
        let pos = positions(order, n);
        st.iter().map(|s| crossings(s, &pos)).sum::<usize>()
    };
    let mut order: Vec<Vec<usize>> = l.layers.clone();
    let mut state = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    for layer in order.iter_mut() {
        layer.sort_unstable();
        if seed > 0 {
            // Fisher-Yates with a small fixed generator
            for i in (1..layer.len()).rev() {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                let j = ((state >> 33) as usize) % (i + 1);
                layer.swap(i, j);
            }
        }
    }
    let mut best = order.clone();
    let mut best_count = count(&best);
    for round in 0..12 {
        let down = round % 2 == 0;
        let layers: Vec<usize> = if down { (1..order.len()).collect() } else { (0..order.len().saturating_sub(1)).rev().collect() };
        for ly in layers {
            let pos = positions(&order, n);
            // each vertex's neighbours in the fixed layer
            let fixed = if down { ly - 1 } else { ly + 1 };
            let bary = |v: usize| -> Option<f64> {
                let near: Vec<usize> = if down {
                    st[fixed].iter().filter(|s| s.1 == v).map(|s| pos[s.0]).collect()
                } else {
                    st[ly].iter().filter(|s| s.0 == v).map(|s| pos[s.1]).collect()
                };
                (!near.is_empty()).then(|| near.iter().sum::<usize>() as f64 / near.len() as f64)
            };
            // vertices without neighbours there keep their place; the rest are sorted into the other places
            let current = order[ly].clone();
            let mut movable: Vec<(f64, usize, usize)> =
                current.iter().enumerate().filter_map(|(i, &v)| bary(v).map(|b| (b, i, v))).collect();
            movable.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let mut it = movable.into_iter();
            order[ly] = current.iter().map(|&v| if bary(v).is_some() { it.next().map_or(v, |m| m.2) } else { v }).collect();
        }
        transpose(&mut order, &st, n);
        let c = count(&order);
        if c < best_count {
            best_count = c;
            best = order.clone();
        }
    }
    sift(&mut best, &st, n);
    best
}

/// Moves each vertex to the place in its layer where the lines to the layers around cross the fewest (the first such
/// place; where none is better it stays), until no move helps.
fn sift(order: &mut [Vec<usize>], st: &[Vec<(usize, usize, u32)>], n: usize) {
    let mut pos = positions(order, n);
    let local = |pos: &[usize], ly: usize| {
        let before = if ly > 0 { crossings(&st[ly - 1], pos) } else { 0 };
        before + crossings(&st[ly], pos)
    };
    for _ in 0..4 {
        let mut better = false;
        for (ly, row) in order.iter_mut().enumerate() {
            let len = row.len();
            for v in row.clone() {
                let was = local(&pos, ly);
                let from = pos[v];
                let mut layer = row.clone();
                layer.remove(from);
                let (mut best_at, mut best_c) = (from, was);
                for at in 0..len {
                    if at == from {
                        continue;
                    }
                    let mut trial = layer.clone();
                    trial.insert(at, v);
                    for (i, &u) in trial.iter().enumerate() {
                        pos[u] = i;
                    }
                    let c = local(&pos, ly);
                    if c < best_c {
                        (best_at, best_c) = (at, c);
                    }
                }
                layer.insert(best_at, v);
                for (i, &u) in layer.iter().enumerate() {
                    pos[u] = i;
                }
                if best_at != from {
                    better = true;
                }
                *row = layer;
            }
        }
        if !better {
            break;
        }
    }
}

/// Swaps neighbouring vertices of a layer wherever that crosses fewer lines with the layers around, until none does.
fn transpose(order: &mut [Vec<usize>], st: &[Vec<(usize, usize, u32)>], n: usize) {
    let local = |order: &[Vec<usize>], ly: usize| {
        let pos = positions(order, n);
        let before = if ly > 0 { crossings(&st[ly - 1], &pos) } else { 0 };
        before + crossings(&st[ly], &pos)
    };
    for _ in 0..8 {
        let mut better = false;
        for ly in 0..order.len() {
            for i in 0..order[ly].len().saturating_sub(1) {
                let was = local(order, ly);
                order[ly].swap(i, i + 1);
                if local(order, ly) < was {
                    better = true;
                } else {
                    order[ly].swap(i, i + 1);
                }
            }
        }
        if !better {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fixtures, layered};

    #[test]
    fn each_layer_keeps_its_vertices() {
        for (name, g) in fixtures::all() {
            let l = layered::build(&g);
            let order = minimise(&g, &l);
            for (ly, layer) in order.iter().enumerate() {
                let (mut a, mut b) = (layer.clone(), l.layers[ly].clone());
                a.sort_unstable();
                b.sort_unstable();
                assert_eq!(a, b, "{name}: layer {ly}");
            }
        }
    }

    #[test]
    fn never_crosses_more_than_the_input_order() {
        for (name, g) in fixtures::all() {
            let l = layered::build(&g);
            let mut input = l.layers.clone();
            for layer in input.iter_mut() {
                layer.sort_unstable();
            }
            assert!(total(&g, &l, &minimise(&g, &l)) <= total(&g, &l, &input), "{name}");
        }
    }

    #[test]
    fn the_simple_cases_cross_nothing() {
        for g in [fixtures::fan_out(), fixtures::fan_in(), fixtures::long_edge(), fixtures::cycle(), fixtures::dotted()] {
            let l = layered::build(&g);
            assert_eq!(total(&g, &l, &minimise(&g, &l)), 0);
        }
    }

    #[test]
    fn the_screenshot_crosses_less() {
        let g = fixtures::screenshot();
        let l = layered::build(&g);
        let mut input = l.layers.clone();
        for layer in input.iter_mut() {
            layer.sort_unstable();
        }
        let (before, after) = (total(&g, &l, &input), total(&g, &l, &minimise(&g, &l)));
        println!("screenshot: layer crossings {before} -> {after}");
        assert!(after < before, "{before} -> {after}");
    }
}
