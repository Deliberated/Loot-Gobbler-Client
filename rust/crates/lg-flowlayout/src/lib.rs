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
/// So far: cycles broken, layers assigned, long edges through dummies ([`layered`]); the boxes of each layer in the
/// order crossing the fewest ([`order`]), each level with its neighbours as far as the gaps allow ([`coords`]); each edge stepping from vertex to vertex of its chain, turning in the middle of
/// each gap; an edge inside a layer out to the layer's right side and back in.
pub fn layout(g: &Graph, o: &Options) -> Layout {
    let lg = layered::build(g);
    let order = order::minimise(g, &lg);
    let nl = lg.layers.len();
    let mut width = vec![0.0f64; nl];
    for v in &lg.vertices {
        width[v.layer as usize] = width[v.layer as usize].max(v.w);
    }
    let mut x = vec![0.0f64; nl];
    for l in 1..nl {
        x[l] = x[l - 1] + width[l - 1] + o.layer_gap;
    }
    // each vertex's box: at the height coordinate assignment gives it (a dummy spans its layer's width)
    let cy = coords::assign(g, &lg, &order, o.node_gap);
    let mut rects = vec![Rect::default(); lg.vertices.len()];
    for (l, vs) in order.iter().enumerate() {
        for &v in vs {
            let vx = &lg.vertices[v];
            let w = if vx.node.is_some() { vx.w } else { width[l] };
            rects[v] = Rect { x: x[l], y: cy[v] - vx.h / 2.0, w, h: vx.h };
        }
    }
    let nodes: Vec<Rect> = (0..g.nodes.len()).map(|i| rects[i]).collect();
    let pt = coords::ports(g, &lg, &order);
    let mut edges: Vec<Vec<Point>> = vec![Vec::new(); g.edges.len()];
    for (k, chain) in lg.chains.iter().enumerate() {
        if chain.is_empty() {
            continue;
        }
        // along the chain: out of each vertex's right side, a turn in the gap, into the next one's left side
        let mut pts: Vec<Point> = Vec::new();
        for w in chain.windows(2) {
            let (a, b) = (rects[w[0]], rects[w[1]]);
            let key = (w[0], w[1], g.edges[k].flow);
            let (s, t) = (Point::new(a.right(), a.center().y + pt.out[&key]), Point::new(b.x, b.center().y + pt.into[&key]));
            let turn = x[lg.vertices[w[0]].layer as usize] + width[lg.vertices[w[0]].layer as usize] + o.layer_gap / 2.0;
            for p in [s, Point::new(turn, s.y), Point::new(turn, t.y), t] {
                push(&mut pts, p);
            }
        }
        // a turned edge is drawn from its own source
        if lg.reversed[k] {
            pts.reverse();
        }
        edges[k] = pts;
    }
    for &k in &lg.flat {
        let e = &g.edges[k];
        let (a, b) = (nodes[e.from], nodes[e.to]);
        let l = lg.vertices[e.from].layer as usize;
        let side = x[l] + width[l] + 16.0;
        let mut pts = Vec::new();
        for p in [
            Point::new(a.right(), a.center().y),
            Point::new(side, a.center().y),
            Point::new(side, b.center().y),
            Point::new(b.right(), b.center().y),
        ] {
            push(&mut pts, p);
        }
        edges[k] = pts;
    }
    Layout { nodes, edges, junctions: Vec::new(), hops: Vec::new() }
}

/// Adds a point to a polyline, leaving out repeats and points in the middle of a straight stretch.
fn push(pts: &mut Vec<Point>, p: Point) {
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
