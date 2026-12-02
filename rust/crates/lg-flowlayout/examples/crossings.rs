//! Which lines of a fixture cross (a debugging aid): `crossings [fixture]`, the screenshot by default.
fn main() {
    let which = std::env::args().nth(1).unwrap_or("screenshot".into());
    let g = lg_flowlayout::fixtures::all().into_iter().find(|f| f.0 == which).expect("fixture").1;
    let l = lg_flowlayout::layout(&g, &Default::default());
    let name = |k: usize| {
        format!("{}->{} ({:?}, goal {})", g.nodes[g.edges[k].from].name, g.nodes[g.edges[k].to].name, g.edges[k].kind, g.edges[k].tag)
    };
    for h in &l.hops {
        // the line crossed
        let other = (0..g.edges.len()).find(|&j| {
            j != h.edge
                && g.edges[j].flow != g.edges[h.edge].flow
                && l.edges[j].windows(2).any(|w| {
                    (w[0].x - w[1].x).abs() < 1e-6
                        && (w[0].x - h.at.x).abs() < 0.5
                        && h.at.y > w[0].y.min(w[1].y)
                        && h.at.y < w[0].y.max(w[1].y)
                })
        });
        println!("({:>6.0},{:>6.0})  {}  over  {}", h.at.x, h.at.y, name(h.edge), other.map_or("?".into(), name));
    }
}
