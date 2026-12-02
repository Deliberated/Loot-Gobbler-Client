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

pub mod fixtures;
pub mod metrics;
pub mod rules;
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

    /// Adds an edge; its flow is that of the edges with the same source, kind and tag (a new one if none).
    pub fn edge(&mut self, from: usize, to: usize, kind: Kind, tag: u32) {
        let flow = self
            .edges
            .iter()
            .find(|e| e.from == from && e.kind == kind && e.tag == tag)
            .map(|e| e.flow)
            .unwrap_or_else(|| self.edges.iter().map(|e| e.flow + 1).max().unwrap_or(0));
        self.edges.push(Edge { from, to, kind, flow, tag });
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

/// Lays the graph out.
///
/// For now the baseline the stages improve on: layers as pinned (else by longest path), boxes in their input
/// order, each edge out of its source's right side, turning once in the gap after it and running level into its
/// target's left side.
pub fn layout(g: &Graph, o: &Options) -> Layout {
    let n = g.nodes.len();
    // layers: pinned, else one after the furthest box before it (edges backwards ignored)
    let mut layer: Vec<u32> = g.nodes.iter().map(|nd| nd.layer.unwrap_or(0)).collect();
    for _ in 0..n {
        let mut changed = false;
        for e in &g.edges {
            if g.nodes[e.to].layer.is_none() && layer[e.to] <= layer[e.from] && e.from != e.to {
                let want = layer[e.from] + 1;
                if want as usize <= n {
                    layer[e.to] = want;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let layers = layer.iter().copied().max().map_or(0, |m| m + 1) as usize;
    let mut width = vec![0.0f64; layers];
    for (i, nd) in g.nodes.iter().enumerate() {
        width[layer[i] as usize] = width[layer[i] as usize].max(nd.w);
    }
    let mut x = vec![0.0f64; layers];
    for l in 1..layers {
        x[l] = x[l - 1] + width[l - 1] + o.layer_gap;
    }
    let mut y = vec![0.0f64; layers];
    let mut nodes = vec![Rect::default(); n];
    for (i, nd) in g.nodes.iter().enumerate() {
        let l = layer[i] as usize;
        nodes[i] = Rect { x: x[l], y: y[l], w: nd.w, h: nd.h };
        y[l] += nd.h + o.node_gap;
    }
    let edges = g
        .edges
        .iter()
        .map(|e| {
            let (a, b) = (nodes[e.from], nodes[e.to]);
            let (s, t) = (Point::new(a.right(), a.center().y), Point::new(b.x, b.center().y));
            let turn = a.right() + o.layer_gap / 2.0;
            if (s.y - t.y).abs() < 1e-9 { vec![s, t] } else { vec![s, Point::new(turn, s.y), Point::new(turn, t.y), t] }
        })
        .collect();
    Layout { nodes, edges, junctions: Vec::new(), hops: Vec::new() }
}
