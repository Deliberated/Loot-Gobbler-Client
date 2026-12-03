//! The hard rules on every fixture, added as the stages come to keep them (none is ever loosened to pass).

use lg_flowlayout::{fixtures, layout, rules};

fn each(check: impl Fn(&rules::Report) -> &Vec<String>) {
    for (name, g) in fixtures::all() {
        let r = rules::check(&g, &layout(&g, &Default::default()));
        assert!(check(&r).is_empty(), "{name}: {:#?}", check(&r));
    }
}

#[test]
fn rule_1_only_level_and_upright_segments() {
    each(|r| &r.orthogonal);
}

#[test]
fn rule_2_no_segment_through_a_box() {
    each(|r| &r.through_box);
}

#[test]
fn rule_3_different_flows_never_share_a_stretch() {
    each(|r| &r.flows_apart);
}

#[test]
fn rule_4_a_flow_shares_one_trunk() {
    each(|r| &r.trunks);
}

#[test]
fn rule_5_no_hops_within_a_flow() {
    each(|r| &r.no_hops_within_flow);
}

#[test]
fn rule_6_hops_only_where_flows_cross_level_and_clear_of_corners() {
    each(|r| &r.hops);
}

/// Not one of the seven: a line leaving a box's left side (back to an earlier layer) and one leaving or reaching its
/// right side never at the same height (the two would read as one line running through the box).
#[test]
fn no_line_seems_to_run_through_a_box() {
    for (name, g) in fixtures::all() {
        let l = layout(&g, &Default::default());
        for (v, r) in l.nodes.iter().enumerate() {
            let at_side = |x: f64| -> Vec<f64> {
                l.edges
                    .iter()
                    .enumerate()
                    .flat_map(|(k, pts)| {
                        let e = &g.edges[k];
                        let mut out = Vec::new();
                        if let (Some(a), true) = (pts.first(), e.from == v)
                            && (a.x - x).abs() < 1.0
                        {
                            out.push(a.y);
                        }
                        if let (Some(b), true) = (pts.last(), e.to == v)
                            && (b.x - x).abs() < 1.0
                        {
                            out.push(b.y);
                        }
                        out
                    })
                    .collect()
            };
            // the back lines leaving the left side
            let back_left: Vec<f64> = l
                .edges
                .iter()
                .enumerate()
                .filter(|(k, pts)| g.edges[*k].from == v && pts.first().is_some_and(|a| (a.x - r.x).abs() < 1.0))
                .map(|(_, pts)| pts[0].y)
                .collect();
            let right = at_side(r.right());
            for y in &back_left {
                assert!(right.iter().all(|ry| (ry - y).abs() >= 1.0), "{name}: box {v} has a line out of both sides at {y}");
            }
        }
    }
}
