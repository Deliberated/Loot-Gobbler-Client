//! What the layout has reached on the screenshot's route, kept from getting worse (lower it as it improves).

use lg_flowlayout::{fixtures, layout, metrics};

#[test]
fn the_screenshot_crosses_no_more_than_it_did() {
    let g = fixtures::screenshot();
    let m = metrics::measure(&g, &layout(&g, &Default::default()));
    println!("screenshot: {m}");
    assert!(m.crossings <= 6, "{m}");
}

#[test]
fn the_simple_cases_cross_nothing() {
    for (name, g) in fixtures::all() {
        if matches!(name, "screenshot" | "tracked" | "marked" | "marked_later" | "marked_latest" | "back_and_on") {
            continue;
        }
        assert_eq!(metrics::measure(&g, &layout(&g, &Default::default())).crossings, 0, "{name}");
    }
}

#[test]
fn no_line_runs_far_off() {
    // once a crowded layer pushed one cluster ever further down each sweep: the drawing ~5 times its stacked height
    for (name, g) in fixtures::all() {
        let l = layout(&g, &Default::default());
        let mut stacked = std::collections::BTreeMap::new();
        for n in &g.nodes {
            *stacked.entry(n.layer).or_insert(0.0) += n.h + 20.0;
        }
        let tallest = stacked.values().copied().fold(0.0f64, f64::max);
        let bottom = l.edges.iter().flatten().map(|p| p.y).chain(l.nodes.iter().map(|r| r.bottom())).fold(0.0f64, f64::max);
        assert!(bottom <= 2.0 * tallest, "{name}: {bottom} vs {tallest}");
    }
}

#[test]
fn the_marked_routes_cross_no_more_than_they_did() {
    // after "Mark current": lines of one colour from far apart join only at their target where that crosses less
    for (name, most) in [("marked", 20), ("marked_later", 32), ("marked_latest", 13)] {
        let g = fixtures::all().into_iter().find(|f| f.0 == name).unwrap().1;
        let m = metrics::measure(&g, &layout(&g, &Default::default()));
        assert!(m.crossings <= most, "{name}: {m}");
    }
}

#[test]
fn the_back_and_on_route_crosses_no_more_than_it_did() {
    let g = fixtures::back_and_on();
    let m = metrics::measure(&g, &layout(&g, &Default::default()));
    println!("back_and_on: {m}");
    assert!(m.crossings <= 12, "{m}");
}
