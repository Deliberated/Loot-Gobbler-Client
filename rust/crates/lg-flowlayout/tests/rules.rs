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
