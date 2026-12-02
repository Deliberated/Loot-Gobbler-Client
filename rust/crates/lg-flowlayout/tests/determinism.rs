//! Rule 7: the same input gives the same output.

use lg_flowlayout::{fixtures, layout};

#[test]
fn the_same_input_gives_the_same_layout() {
    for (name, g) in fixtures::all() {
        let a = layout(&g, &Default::default());
        let b = layout(&g.clone(), &Default::default());
        assert_eq!(a, b, "{name}");
    }
}
