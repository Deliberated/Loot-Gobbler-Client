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

/// The test app's route after "Mark current" (eight tracked missions, two bonuses): many sources in the first layer,
/// lines of one colour from far apart.
pub fn marked() -> Graph {
    let mut g = Graph::default();
    g.node("Tales of the Frostbound", 174.0, 90.0, Some(0));
    g.node("Oryxmas Eve", 62.0, 74.0, Some(0));
    g.node("At the Heart of Winter", 62.0, 74.0, Some(0));
    g.node("At the Heart of Winter", 62.0, 74.0, Some(0));
    g.node("At the Heart of Winter", 62.0, 74.0, Some(0));
    g.node("The First Descent into Frost", 62.0, 74.0, Some(0));
    g.node("The First Descent into Frost", 62.0, 74.0, Some(0));
    g.node("Nightmares in the Snow", 62.0, 74.0, Some(0));
    g.node("Nightmares in the Snow", 62.0, 74.0, Some(0));
    g.node("Echoes of Winter", 174.0, 90.0, Some(1));
    g.node("The Blizzard Grows", 214.0, 74.0, Some(2));
    g.node("The Frostbound Depths", 214.0, 74.0, Some(3));
    g.node("Tunnel Rat", 200.0, 74.0, Some(0));
    g.node("The Blizzard Grows", 62.0, 74.0, Some(1));
    g.node("Travel of the Decade", 384.0, 132.0, Some(0));
    g.node("59:104", 230.0, 68.0, Some(4));
    g.node("59:105", 230.0, 68.0, Some(4));
    g.node("59:107", 230.0, 58.0, Some(4));
    g.node("59:109", 230.0, 68.0, Some(4));
    g.node("59:201", 230.0, 68.0, Some(4));
    g.node("59:5", 230.0, 68.0, Some(4));
    g.node("59:6", 230.0, 68.0, Some(4));
    g.node("59:9", 230.0, 68.0, Some(4));
    g.node("bonus:Tunnel Rat", 230.0, 58.0, Some(4));
    g.node("bonus:Travel of the Decade", 230.0, 58.0, Some(4));
    g.edge(7, 9, Kind::Solid, 6);
    g.edge(8, 9, Kind::Solid, 6);
    g.edge(7, 13, Kind::Solid, 7);
    g.edge(8, 13, Kind::Solid, 7);
    g.edge(10, 11, Kind::Solid, 7);
    g.edge(13, 10, Kind::Solid, 7);
    g.edge(0, 15, Kind::Solid, 0);
    g.edge(1, 16, Kind::Solid, 1);
    g.edge(2, 18, Kind::Solid, 3);
    g.edge(3, 18, Kind::Solid, 3);
    g.edge(4, 18, Kind::Solid, 3);
    g.edge(5, 19, Kind::Solid, 4);
    g.edge(6, 19, Kind::Solid, 4);
    g.edge(7, 20, Kind::Solid, 5);
    g.edge(8, 20, Kind::Solid, 5);
    g.edge(9, 21, Kind::Solid, 6);
    g.edge(11, 22, Kind::Solid, 7);
    g.edge(12, 23, Kind::Solid, 8);
    g.edge(14, 24, Kind::Solid, 9);
    g.edge(6, 23, Kind::Solid, 8);
    g.edge(7, 23, Kind::Solid, 8);
    g.edge(9, 24, Kind::Solid, 9);
    g.edge(13, 24, Kind::Solid, 9);
    g.edge(2, 24, Kind::Solid, 9);
    g.edge(9, 10, Kind::Dotted, 7);
    g.edge(14, 10, Kind::Dotted, 7);
    g.edge(14, 11, Kind::Dotted, 7);
    g
}

/// The same route a little later (more dungeons done): edges inside a layer into the 5.5-10 box from far apart.
pub fn marked_later() -> Graph {
    let mut g = Graph::default();
    g.node("Tales of the Frostbound", 174.0, 90.0, Some(0));
    g.node("Oryxmas Eve", 62.0, 74.0, Some(0));
    g.node("The King's Winter Feast", 62.0, 74.0, Some(0));
    g.node("The First Descent into Frost", 62.0, 74.0, Some(0));
    g.node("The First Descent into Frost", 62.0, 74.0, Some(0));
    g.node("Nightmares in the Snow", 62.0, 74.0, Some(0));
    g.node("Nightmares in the Snow", 62.0, 74.0, Some(0));
    g.node("At the Heart of Winter", 62.0, 74.0, Some(1));
    g.node("At the Heart of Winter", 62.0, 74.0, Some(1));
    g.node("At the Heart of Winter", 62.0, 74.0, Some(1));
    g.node("Echoes of Winter", 174.0, 90.0, Some(1));
    g.node("The Blizzard Grows", 214.0, 74.0, Some(1));
    g.node("The Frostbound Depths", 214.0, 74.0, Some(3));
    g.node("Tunnel Rat", 200.0, 74.0, Some(0));
    g.node("The Frostbound Depths", 62.0, 74.0, Some(2));
    g.node("Travel of the Decade", 384.0, 132.0, Some(0));
    g.node("59:104", 230.0, 68.0, Some(4));
    g.node("59:105", 230.0, 68.0, Some(4));
    g.node("59:107", 230.0, 68.0, Some(4));
    g.node("59:201", 230.0, 68.0, Some(4));
    g.node("59:5", 230.0, 68.0, Some(4));
    g.node("59:109", 230.0, 68.0, Some(4));
    g.node("59:6", 230.0, 68.0, Some(4));
    g.node("59:9", 230.0, 68.0, Some(4));
    g.node("bonus:Tunnel Rat", 230.0, 58.0, Some(4));
    g.node("bonus:Travel of the Decade", 230.0, 58.0, Some(4));
    g.edge(2, 7, Kind::Solid, 5);
    g.edge(2, 8, Kind::Solid, 5);
    g.edge(2, 9, Kind::Solid, 5);
    g.edge(5, 10, Kind::Solid, 6);
    g.edge(6, 10, Kind::Solid, 6);
    g.edge(5, 11, Kind::Solid, 7);
    g.edge(6, 11, Kind::Solid, 7);
    g.edge(11, 14, Kind::Solid, 7);
    g.edge(14, 12, Kind::Solid, 7);
    g.edge(0, 16, Kind::Solid, 0);
    g.edge(1, 17, Kind::Solid, 1);
    g.edge(2, 18, Kind::Solid, 2);
    g.edge(3, 19, Kind::Solid, 3);
    g.edge(4, 19, Kind::Solid, 3);
    g.edge(5, 20, Kind::Solid, 4);
    g.edge(6, 20, Kind::Solid, 4);
    g.edge(7, 21, Kind::Solid, 5);
    g.edge(8, 21, Kind::Solid, 5);
    g.edge(9, 21, Kind::Solid, 5);
    g.edge(10, 22, Kind::Solid, 6);
    g.edge(12, 23, Kind::Solid, 7);
    g.edge(13, 24, Kind::Solid, 8);
    g.edge(15, 25, Kind::Solid, 9);
    g.edge(4, 24, Kind::Solid, 8);
    g.edge(5, 24, Kind::Solid, 8);
    g.edge(10, 25, Kind::Solid, 9);
    g.edge(14, 25, Kind::Solid, 9);
    g.edge(7, 25, Kind::Solid, 9);
    g.edge(7, 11, Kind::Dashed, 7);
    g.edge(8, 11, Kind::Dashed, 7);
    g.edge(9, 11, Kind::Dashed, 7);
    g.edge(10, 11, Kind::Dotted, 7);
    g.edge(14, 11, Kind::Dotted, 7);
    g.edge(15, 11, Kind::Dotted, 7);
    g.edge(15, 12, Kind::Dotted, 7);
    g
}

/// The same route after two more Tunnel Rat dungeons: a line to a reward that cannot come level with it.
pub fn marked_latest() -> Graph {
    let mut g = Graph::default();
    g.node("Tales of the Frostbound", 174.0, 90.0, Some(0));
    g.node("Oryxmas Eve", 62.0, 74.0, Some(0));
    g.node("At the Heart of Winter", 62.0, 74.0, Some(0));
    g.node("At the Heart of Winter", 62.0, 74.0, Some(0));
    g.node("At the Heart of Winter", 62.0, 74.0, Some(0));
    g.node("The First Descent into Frost", 62.0, 74.0, Some(0));
    g.node("The First Descent into Frost", 62.0, 74.0, Some(0));
    g.node("Nightmares in the Snow", 62.0, 74.0, Some(0));
    g.node("Nightmares in the Snow", 62.0, 74.0, Some(0));
    g.node("Echoes of Winter", 174.0, 90.0, Some(1));
    g.node("The Blizzard Grows", 214.0, 74.0, Some(2));
    g.node("The Frostbound Depths", 214.0, 74.0, Some(3));
    g.node("The Blizzard Grows", 62.0, 74.0, Some(1));
    g.node("Travel of the Decade", 384.0, 132.0, Some(0));
    g.node("59:104", 230.0, 68.0, Some(4));
    g.node("59:105", 230.0, 68.0, Some(4));
    g.node("59:109", 230.0, 68.0, Some(4));
    g.node("59:201", 230.0, 68.0, Some(4));
    g.node("59:5", 230.0, 68.0, Some(4));
    g.node("59:6", 230.0, 68.0, Some(4));
    g.node("59:9", 230.0, 68.0, Some(4));
    g.node("bonus:Tunnel Rat", 230.0, 58.0, Some(4));
    g.node("bonus:Travel of the Decade", 230.0, 58.0, Some(4));
    g.edge(7, 9, Kind::Solid, 5);
    g.edge(8, 9, Kind::Solid, 5);
    g.edge(7, 12, Kind::Solid, 6);
    g.edge(8, 12, Kind::Solid, 6);
    g.edge(10, 11, Kind::Solid, 6);
    g.edge(12, 10, Kind::Solid, 6);
    g.edge(0, 14, Kind::Solid, 0);
    g.edge(1, 15, Kind::Solid, 1);
    g.edge(2, 16, Kind::Solid, 2);
    g.edge(3, 16, Kind::Solid, 2);
    g.edge(4, 16, Kind::Solid, 2);
    g.edge(5, 17, Kind::Solid, 3);
    g.edge(6, 17, Kind::Solid, 3);
    g.edge(7, 18, Kind::Solid, 4);
    g.edge(8, 18, Kind::Solid, 4);
    g.edge(9, 19, Kind::Solid, 5);
    g.edge(11, 20, Kind::Solid, 6);
    g.edge(13, 22, Kind::Solid, 8);
    g.edge(6, 21, Kind::Solid, 7);
    g.edge(7, 21, Kind::Solid, 7);
    g.edge(9, 22, Kind::Solid, 8);
    g.edge(12, 22, Kind::Solid, 8);
    g.edge(2, 22, Kind::Solid, 8);
    g.edge(9, 10, Kind::Dotted, 6);
    g.edge(13, 10, Kind::Dotted, 6);
    g.edge(13, 11, Kind::Dotted, 6);
    g
}

/// The route of 2026-12-03 with a one-of-three box whose dotted line goes back left while its dashed one leaves to
/// the right: they must not leave at one height (read as one line through the box).
pub fn back_and_on() -> Graph {
    let mut g = Graph::default();
    g.node("At the Heart of Winter", 62.0, 74.0, Some(0));
    g.node("At the Heart of Winter", 62.0, 74.0, Some(0));
    g.node("At the Heart of Winter", 62.0, 74.0, Some(0));
    g.node("Echoes of Winter", 174.0, 90.0, Some(0));
    g.node("The Frostbound Depths", 214.0, 74.0, Some(0));
    g.node("The Coldest End", 174.0, 90.0, Some(1));
    g.node("Tunnel Rat", 338.0, 74.0, Some(0));
    g.node("Travel of the Decade", 384.0, 132.0, Some(0));
    g.node("59:109", 230.0, 68.0, Some(2));
    g.node("59:6", 230.0, 68.0, Some(2));
    g.node("59:9", 230.0, 68.0, Some(2));
    g.node("59:10", 230.0, 68.0, Some(2));
    g.node("bonus:Tunnel Rat", 230.0, 58.0, Some(2));
    g.node("bonus:Travel of the Decade", 230.0, 58.0, Some(2));
    g.edge(4, 5, Kind::Solid, 3);
    g.edge(0, 8, Kind::Solid, 0);
    g.edge(1, 8, Kind::Solid, 0);
    g.edge(2, 8, Kind::Solid, 0);
    g.edge(3, 9, Kind::Solid, 1);
    g.edge(4, 10, Kind::Solid, 2);
    g.edge(5, 11, Kind::Solid, 3);
    g.edge(6, 12, Kind::Solid, 4);
    g.edge(7, 13, Kind::Solid, 5);
    g.edge(3, 13, Kind::Solid, 5);
    g.edge(0, 13, Kind::Solid, 5);
    g.edge(5, 13, Kind::Dashed, 5);
    g.edge(0, 4, Kind::Dashed, 2);
    g.edge(1, 4, Kind::Dashed, 2);
    g.edge(2, 4, Kind::Dashed, 2);
    g.edge(5, 4, Kind::Dotted, 2);
    g.edge(7, 4, Kind::Dotted, 2);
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
        ("marked", marked()),
        ("marked_later", marked_later()),
        ("marked_latest", marked_latest()),
        ("back_and_on", back_and_on()),
    ]
}
