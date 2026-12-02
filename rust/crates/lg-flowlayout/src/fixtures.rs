//! The graphs the layout is tested on: small cases for each thing it must handle, and the quest route of the
//! screenshot (the Frostbound Trials goals with two fame bonuses, as the app built it).

use crate::{Graph, Kind};

/// One box opening three (one flow, branching).
pub fn fan_out() -> Graph {
    let mut g = Graph::default();
    let a = g.node("A", 80.0, 40.0, Some(0));
    for name in ["B", "C", "D"] {
        let b = g.node(name, 80.0, 40.0, Some(1));
        g.edge(a, b, Kind::Solid, 0);
    }
    g
}

/// Three boxes into one (three flows meeting).
pub fn fan_in() -> Graph {
    let mut g = Graph::default();
    let d = g.node("D", 80.0, 40.0, Some(1));
    for (i, name) in ["A", "B", "C"].iter().enumerate() {
        let a = g.node(name, 80.0, 40.0, Some(0));
        g.edge(a, d, Kind::Solid, i as u32);
    }
    g
}

/// A chain of four and an edge from the first to the last, skipping two layers.
pub fn long_edge() -> Graph {
    let mut g = Graph::default();
    let a = g.node("A", 80.0, 40.0, Some(0));
    let b = g.node("B", 80.0, 40.0, Some(1));
    let c = g.node("C", 80.0, 40.0, Some(2));
    let d = g.node("D", 80.0, 40.0, Some(3));
    g.edge(a, b, Kind::Solid, 0);
    g.edge(b, c, Kind::Solid, 0);
    g.edge(c, d, Kind::Solid, 0);
    g.edge(a, d, Kind::Solid, 1);
    g
}

/// A cycle: A to B to C, and C back to A (layers left free).
pub fn cycle() -> Graph {
    let mut g = Graph::default();
    let a = g.node("A", 80.0, 40.0, None);
    let b = g.node("B", 80.0, 40.0, None);
    let c = g.node("C", 80.0, 40.0, None);
    g.edge(a, b, Kind::Solid, 0);
    g.edge(b, c, Kind::Solid, 0);
    g.edge(c, a, Kind::Dotted, 0);
    g
}

/// Dashed and dotted edges beside solid ones, one of them inside a layer.
pub fn dotted() -> Graph {
    let mut g = Graph::default();
    let a = g.node("A", 80.0, 40.0, Some(0));
    let c = g.node("C", 80.0, 40.0, Some(0));
    let b = g.node("B (range)", 120.0, 60.0, Some(1));
    let e = g.node("E", 80.0, 40.0, Some(1));
    let d = g.node("D", 80.0, 40.0, Some(2));
    g.edge(a, b, Kind::Solid, 0);
    g.edge(c, b, Kind::Dotted, 0);
    g.edge(a, d, Kind::Dashed, 1);
    g.edge(b, d, Kind::Solid, 0);
    // within the layer: E's runs could count for the range
    g.edge(e, b, Kind::Dotted, 0);
    g
}

/// The quest route of the screenshot: Echoes of Winter and The Frostbound Depths tracked, with the fame bonuses
/// Tunnel Rat and Travel of the Decade. Tags are the goals: 0 Echoes, 1 Frostbound, 2 Tunnel Rat, 3 Travel.
pub fn screenshot() -> Graph {
    let mut g = Graph::default();
    g.node("Abyss", 62.0, 74.0, Some(0));
    g.node("Puppet", 62.0, 74.0, Some(0));
    g.node("one of", 174.0, 90.0, Some(1));
    g.node("any 5.5-10", 214.0, 74.0, Some(2));
    g.node("any 7-10", 214.0, 74.0, Some(3));
    g.node("bonus Tunnel Rat", 338.0, 74.0, Some(0));
    g.node("Spectral", 62.0, 74.0, Some(1));
    g.node("bonus Travel of the Decade", 384.0, 132.0, Some(0));
    g.node("goal Echoes of Winter", 230.0, 58.0, Some(4));
    g.node("goal The Frostbound Depths", 230.0, 58.0, Some(4));
    g.node("goal Tunnel Rat", 230.0, 58.0, Some(4));
    g.node("goal Travel of the Decade", 230.0, 58.0, Some(4));
    let (s, d) = (Kind::Solid, Kind::Dotted);
    g.edge(0, 2, s, 0);
    g.edge(1, 2, s, 0);
    g.edge(0, 6, s, 1);
    g.edge(1, 6, s, 1);
    g.edge(3, 4, s, 1);
    g.edge(6, 3, s, 1);
    g.edge(2, 8, s, 0);
    g.edge(4, 9, s, 1);
    g.edge(5, 10, s, 2);
    g.edge(7, 11, s, 3);
    g.edge(0, 10, s, 2);
    g.edge(2, 11, s, 3);
    g.edge(6, 11, s, 3);
    g.edge(2, 3, d, 1);
    g.edge(5, 3, d, 1);
    g.edge(7, 3, d, 1);
    g.edge(7, 4, d, 1);
    g
}

/// Every fixture, by name.
/// The route of the test app (three tracked missions, two tracked bonuses), where lines once ran far off the drawing.
pub fn tracked() -> Graph {
    let mut g = Graph::default();
    g.node("The King's Winter Feast", 62.0, 74.0, Some(0));
    g.node("Nightmares in the Snow", 62.0, 74.0, Some(0));
    g.node("Nightmares in the Snow", 62.0, 74.0, Some(0));
    g.node("Echoes of Winter", 174.0, 90.0, Some(1));
    g.node("The Blizzard Grows", 214.0, 74.0, Some(2));
    g.node("The Frostbound Depths", 214.0, 74.0, Some(3));
    g.node("Tunnel Rat", 338.0, 74.0, Some(0));
    g.node("The Blizzard Grows", 62.0, 74.0, Some(1));
    g.node("Travel of the Decade", 384.0, 132.0, Some(0));
    g.node("59:107", 230.0, 68.0, Some(4));
    g.node("59:6", 230.0, 68.0, Some(4));
    g.node("59:9", 230.0, 68.0, Some(4));
    g.node("bonus:Tunnel Rat", 230.0, 58.0, Some(4));
    g.node("bonus:Travel of the Decade", 230.0, 58.0, Some(4));
    g.edge(1, 3, Kind::Solid, 1);
    g.edge(2, 3, Kind::Solid, 1);
    g.edge(1, 7, Kind::Solid, 2);
    g.edge(2, 7, Kind::Solid, 2);
    g.edge(4, 5, Kind::Solid, 2);
    g.edge(7, 4, Kind::Solid, 2);
    g.edge(0, 9, Kind::Solid, 0);
    g.edge(3, 10, Kind::Solid, 1);
    g.edge(5, 11, Kind::Solid, 2);
    g.edge(6, 12, Kind::Solid, 3);
    g.edge(8, 13, Kind::Solid, 4);
    g.edge(1, 12, Kind::Solid, 3);
    g.edge(3, 13, Kind::Solid, 4);
    g.edge(7, 13, Kind::Solid, 4);
    g.edge(3, 4, Kind::Dotted, 2);
    g.edge(6, 4, Kind::Dotted, 2);
    g.edge(8, 4, Kind::Dotted, 2);
    g.edge(8, 5, Kind::Dotted, 2);
    g
}

pub fn all() -> Vec<(&'static str, Graph)> {
    vec![
        ("fan_out", fan_out()),
        ("fan_in", fan_in()),
        ("long_edge", long_edge()),
        ("cycle", cycle()),
        ("dotted", dotted()),
        ("screenshot", screenshot()),
        ("tracked", tracked()),
    ]
}
