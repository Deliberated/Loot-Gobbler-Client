//! What the layout has reached on the screenshot's route, kept from getting worse (lower it as it improves).

use lg_flowlayout::{fixtures, layout, metrics};

#[test]
fn the_screenshot_crosses_no_more_than_it_did() {
    let g = fixtures::screenshot();
    let m = metrics::measure(&g, &layout(&g, &Default::default()));
    println!("screenshot: {m}");
    assert!(m.crossings <= 7, "{m}");
}

#[test]
fn the_simple_cases_cross_nothing() {
    for (name, g) in fixtures::all() {
        if name == "screenshot" {
            continue;
        }
        assert_eq!(metrics::measure(&g, &layout(&g, &Default::default())).crossings, 0, "{name}");
    }
}
