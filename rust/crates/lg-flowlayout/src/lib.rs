//! A layered, orthogonal layout of flows between boxes (the quest route), as a pure function: a [`Graph`] (boxes
//! with their sizes, edges with their kind and flow) in, a [`Layout`] (box rectangles, edge polylines, junctions and
//! line hops) out. Nothing here knows how it is drawn.
//!
//! A *flow* is every edge carrying the same thing out of the same box: one source, one kind of line, one goal. The
//! caller numbers the flows ([`Edge::flow`]); edges of one flow share a trunk and branch at junctions, edges of
//! different flows never share a stretch and hop over each other where they cross.
//!
//! The pipeline follows layered (Sugiyama) layout: cycle breaking, layering, dummy nodes for long edges, crossing
//! minimisation, coordinate assignment, orthogonal routing, line hops. [`rules`] checks the hard rules a layout must
//! keep, [`metrics`] measures what it optimises (crossings, then bends, then length), [`svg`] draws it for
//! inspection, [`fixtures`] holds the graphs it is tested on.

mod coords;
pub mod fixtures;
mod layered;
pub mod metrics;
mod order;
mod route;
pub mod rules;
pub mod shared;
pub mod svg;

/// A point in layout coordinates (x to the right, y down).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }
}

/// A box in layout coordinates: its top left corner and size.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
    pub fn center(&self) -> Point {
        Point::new(self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

/// How an edge is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    /// Opens or brings: the main lines.
    Solid,
    /// Runs flowing in.
    Dashed,
    /// Runs that could be taken.
    Dotted,
}

/// A box: its size (known before layout: icons and text measured), and the layer it must stand in, if pinned.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub w: f64,
    pub h: f64,
    pub layer: Option<u32>,
    /// A name for debugging pictures.
    pub name: String,
}

/// An edge from one box to another: its kind, its flow (see the crate's description), and a tag the caller uses
/// for drawing (e.g. the goal's colour); the layout ignores the tag.
#[derive(Debug, Clone, PartialEq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub kind: Kind,
    pub flow: u32,
    pub tag: u32,
}

/// The graph to lay out.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

impl Graph {
    /// Adds a box; gives its index.
    pub fn node(&mut self, name: &str, w: f64, h: f64, layer: Option<u32>) -> usize {
        self.nodes.push(Node { w, h, layer, name: name.to_string() });
        self.nodes.len() - 1
    }

    /// Adds an edge. Its flow: the edges with the same source, kind and tag; and where all of those go to one target,
    /// also those from other sources likewise going only there with the same kind and tag (their lines join on the
    /// way in). Flows are numbered in the order of their first edge.
    pub fn edge(&mut self, from: usize, to: usize, kind: Kind, tag: u32) {
        self.edges.push(Edge { from, to, kind, flow: 0, tag });
        // by source, kind and tag
        let mut class: Vec<(usize, Kind, u32)> = Vec::new();
        let of: Vec<usize> = self
            .edges
            .iter()
            .map(|e| {
                let k = (e.from, e.kind, e.tag);
                class.iter().position(|c| *c == k).unwrap_or_else(|| {
                    class.push(k);
                    class.len() - 1
                })
            })
            .collect();
        // a class going to one target only joins the others doing the same (same target, kind and tag); not one
        // with an edge inside a layer (it enters its target from the other side)
        let nodes = &self.nodes;
        let inside = |e: &Edge| nodes[e.from].layer.is_some() && nodes[e.from].layer == nodes[e.to].layer;
        let only_to = |c: usize| {
            let mine: Vec<&Edge> = self.edges.iter().zip(&of).filter(|(_, o)| **o == c).map(|(e, _)| e).collect();
            let first = mine.first().map(|e| e.to);
            if mine.iter().all(|e| Some(e.to) == first && !inside(e)) { first } else { None }
        };
        let target: Vec<Option<usize>> = (0..class.len()).map(only_to).collect();
        // a flow: joined by (target, kind, tag), else its class
        type FlowId = (Option<(usize, Kind, u32)>, usize);
        let mut flows: Vec<FlowId> = Vec::new();
        for (k, e) in self.edges.iter_mut().enumerate() {
            let c = of[k];
            let id = match target[c] {
                Some(t) => (Some((t, e.kind, e.tag)), usize::MAX),
                None => (None, c),
            };
            e.flow = flows.iter().position(|f| *f == id).unwrap_or_else(|| {
                flows.push(id);
                flows.len() - 1
            }) as u32;
        }
    }
}

/// Where edges of one flow branch off their shared trunk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Junction {
    pub at: Point,
    pub flow: u32,
}

/// A line hop: the edge `edge` arches over another flow's line at `at` (on one of its level stretches).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hop {
    pub edge: usize,
    pub at: Point,
}

/// The layout: each box's rectangle and each edge's polyline (from the source's border to the target's), the
/// junctions and the hops.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layout {
    pub nodes: Vec<Rect>,
    pub edges: Vec<Vec<Point>>,
    pub junctions: Vec<Junction>,
    pub hops: Vec<Hop>,
}

/// Spacing of a layout.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    /// Between two layers (room for the lines turning there).
    pub layer_gap: f64,
    /// Between two boxes of a layer.
    pub node_gap: f64,
}

impl Default for Options {
    fn default() -> Self {
        Options { layer_gap: 110.0, node_gap: 20.0 }
    }
}

/// Lays the graph out: cycles broken, layers assigned, long edges through dummies ([`layered`]); the vertices of
/// each layer in the order crossing the fewest ([`order`]), each level with its neighbours as far as the gaps allow
/// ([`coords`]); the lines routed through the gaps, a lane per flow ([`route`]); hops where flows cross.
///
/// The order is chosen on the finished drawing: the crossing minimisation runs from several starting orders and the
/// best drawing (fewer crossings, then fewer bends, then shorter lines, every rule kept) goes on; then neighbouring
/// vertices swap, and a long line's dummies step past their neighbours all at once, wherever the drawing gets better
/// still.
pub fn layout(g: &Graph, o: &Options) -> Layout {
    // lines of one flow from several sources join early (sharing their way from where they first can) or only at their
    // target: whichever draws better (joining early can force lines from far apart across everything between them)
    let early = layered::build_with(g, false);
    let late = layered::build_with(g, true);
    let (a, sa) = arrange(g, &early, o);
    if late.vertices.len() == early.vertices.len() {
        return a;
    }
    let (b, sb) = arrange(g, &late, o);
    if sb < sa { b } else { a }
}

/// A first drawing in a few milliseconds (one ordering, no search): to show while [`layout`] works on the best.
pub fn layout_quick(g: &Graph, o: &Options) -> Layout {
    let lg = layered::build_with(g, true);
    let ord = order::minimise(g, &lg);
    finish(g, &lg, &ord, o)
}

/// The best drawing found for one layering, and its score.
fn arrange(g: &Graph, lg: &layered::Layered, o: &Options) -> (Layout, Score) {
    // the crossing minimisation from several starting orders (the input's and fixed shuffles of it): the one whose
    // drawing is best goes on
    let mut starts: Vec<(Vec<Vec<usize>>, Layout, Score)> = Vec::new();
    for seed in 0..12u64 {
        let ord = order::minimise_from(g, lg, seed);
        if starts.iter().any(|s| s.0 == ord) {
            continue;
        }
        let l = finish(g, lg, &ord, o);
        let sc = score(g, &l);
        starts.push((ord, l, sc));
    }
    starts.sort_by_key(|s| s.2);
    let (mut order, mut best, mut best_score) = match starts.into_iter().next() {
        Some(s) => s,
        None => {
            let ord = order::minimise(g, lg);
            let l = finish(g, lg, &ord, o);
            let sc = score(g, &l);
            (ord, l, sc)
        }
    };
    // then neighbours swapped wherever the drawing gets better
    for _ in 0..4 {
        let mut better = false;
        for ly in 0..order.len() {
            for i in 0..order[ly].len().saturating_sub(1) {
                order[ly].swap(i, i + 1);
                let l = finish(g, lg, &order, o);
                if let Some(s) = beats(g, &l, &best_score) {
                    best = l;
                    best_score = s;
                    better = true;
                } else {
                    order[ly].swap(i, i + 1);
                }
            }
        }
        // a long line's dummies all stepping past their neighbour above (below) at once
        let mut dummies: Vec<Vec<usize>> = Vec::new();
        for chain in &lg.chains {
            let ds: Vec<usize> = chain.iter().copied().filter(|&v| lg.vertices[v].node.is_none()).collect();
            if !ds.is_empty() && !dummies.contains(&ds) {
                dummies.push(ds);
            }
        }
        for ds in &dummies {
            for up in [true, false] {
                let mut trial = order.clone();
                let mut moved = false;
                for &d in ds {
                    let ly = lg.vertices[d].layer as usize;
                    let Some(i) = trial[ly].iter().position(|&v| v == d) else { continue };
                    if up && i > 0 {
                        trial[ly].swap(i, i - 1);
                        moved = true;
                    } else if !up && i + 1 < trial[ly].len() {
                        trial[ly].swap(i, i + 1);
                        moved = true;
                    }
                }
                if !moved {
                    continue;
                }
                let l = finish(g, lg, &trial, o);
                if let Some(s) = beats(g, &l, &best_score) {
                    best = l;
                    best_score = s;
                    order = trial;
                    better = true;
                }
            }
        }
        if !better {
            break;
        }
    }
    // last: a line whose end cannot come level runs level as far as it can (one jog at most), each where that draws
    // better
    let mut partial = vec![false; g.edges.len()];
    for k in 0..g.edges.len() {
        if lg.chains[k].len() < 3 {
            continue;
        }
        partial[k] = true;
        let l = finish_with(g, lg, &order, o, &partial);
        match beats(g, &l, &best_score) {
            Some(s) => {
                best = l;
                best_score = s;
            }
            None => partial[k] = false,
        }
    }
    (best, best_score)
}

/// What a layout is judged by, best first: the hard rules it breaks (none, where it can), crossings, then bends, then
/// length (in tenths).
type Score = (usize, usize, usize, i64);

fn score(g: &Graph, l: &Layout) -> Score {
    let m = metrics::measure(g, l);
    (rules::check(g, l).count(), m.weighted, m.bends, (m.length * 10.0).round() as i64)
}

/// The layout's score where it beats `best`. The rules (the slow part) are only checked where the rest would win
/// or the best breaks some itself.
fn beats(g: &Graph, l: &Layout, best: &Score) -> Option<Score> {
    let m = metrics::measure(g, l);
    let rest = (m.weighted, m.bends, (m.length * 10.0).round() as i64);
    if best.0 == 0 && rest >= (best.1, best.2, best.3) {
        return None;
    }
    let s = (rules::check(g, l).count(), rest.0, rest.1, rest.2);
    (s < *best).then_some(s)
}

/// The drawing for an order: coordinates, routes, hops.
fn finish(g: &Graph, lg: &layered::Layered, order: &[Vec<usize>], o: &Options) -> Layout {
    finish_with(g, lg, order, o, &[])
}

/// The same, `partial` as in [`coords::assign`].
fn finish_with(g: &Graph, lg: &layered::Layered, order: &[Vec<usize>], o: &Options, partial: &[bool]) -> Layout {
    let cy = coords::assign(g, lg, order, o.node_gap, partial);
    let pt = coords::ports(g, lg, order);
    let mut r = route::route(g, lg, order, &cy, &pt, o);
    straighten(g, &r.rects, &mut r.edges);
    let hops = hops(g, &r.edges);
    Layout { nodes: (0..g.nodes.len()).map(|i| r.rects[i]).collect(), edges: r.edges, junctions: r.junctions, hops }
}

/// The most a line may step up or down on its way for [`straighten`] to make it one level line.
const JOG: f64 = 12.0;
/// How far from a box's top and bottom a straightened line may come in (clear of its rounded corners).
const JOG_MARGIN: f64 = 8.0;

/// A line with only little steps on its way (a few px up or down) made one level line at the height it leaves its
/// source, coming into its target off the middle: where that is on the target, through no box, along no other line,
/// it is its flow's only line, and it crosses no more lines than before.
fn straighten(g: &Graph, rects: &[Rect], edges: &mut [Vec<Point>]) {
    use rules::{crossing, level, overlap, segs, through};
    for k in 0..edges.len() {
        let pts = &edges[k];
        let e = &g.edges[k];
        if pts.len() < 3 || g.edges.iter().filter(|x| x.flow == e.flow).count() != 1 {
            continue;
        }
        let (a, b) = (pts[0], pts[pts.len() - 1]);
        let to = rects[e.to];
        if a.x >= b.x || (b.x - to.x).abs() > 0.5 || pts.iter().any(|q| (q.y - a.y).abs() > JOG) {
            continue;
        }
        if a.y < to.y + JOG_MARGIN || a.y > to.bottom() - JOG_MARGIN {
            continue;
        }
        let line = vec![a, Point::new(b.x, a.y)];
        let seg = (line[0], line[1]);
        // the boxes (not the points long lines pass the layers at)
        let boxed = rects.iter().take(g.nodes.len()).enumerate().any(|(i, r)| i != e.from && i != e.to && through(seg, *r));
        let others = |l: &[Point]| -> usize {
            (0..edges.len())
                .filter(|&j| j != k && g.edges[j].flow != e.flow)
                .map(|j| segs(&edges[j]).map(|t| segs(l).filter(|s| crossing(*s, t).is_some()).count()).sum::<usize>())
                .sum()
        };
        let along = (0..edges.len()).any(|j| j != k && segs(&edges[j]).any(|t| level(t) && overlap(seg, t) > 0.0));
        if boxed || along || others(&line) > others(&edges[k]) {
            continue;
        }
        edges[k] = line;
    }
}

/// The line hops: where lines of two different flows cross, the one running level there arches over the other (each
/// edge on that level stretch, as a trunk's edges are drawn on top of each other).
fn hops(g: &Graph, edges: &[Vec<Point>]) -> Vec<Hop> {
    use rules::{crossing, hopper, level, segs};
    let mut out: Vec<Hop> = Vec::new();
    for i in 0..edges.len() {
        for j in 0..edges.len() {
            if i == j || g.edges[i].flow == g.edges[j].flow {
                continue;
            }
            for s in segs(&edges[i]) {
                for t in segs(&edges[j]) {
                    if let Some(at) = crossing(s, t)
                        && hopper(g, i, j, level(s)) == i
                        && !out.iter().any(|h| h.edge == i && (h.at.x - at.x).abs() < 0.5 && (h.at.y - at.y).abs() < 0.5)
                    {
                        out.push(Hop { edge: i, at });
                    }
                }
            }
        }
    }
    out
}
