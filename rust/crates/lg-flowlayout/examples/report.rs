//! Lays out every fixture, prints its metrics and how often each rule is broken, and writes an SVG of it (and the
//! same as JSON, for other tools) into the folder given:
//!
//!   cargo run -p lg-flowlayout --example report -- <out dir>

use lg_flowlayout::{Kind, fixtures, layout, metrics, rules, svg};
use std::fmt::Write as _;

fn main() {
    let out = std::env::args().nth(1).map(std::path::PathBuf::from);
    if let Some(dir) = &out {
        std::fs::create_dir_all(dir).expect("out dir");
    }
    println!("{:<11} {:<44} rules broken (1 2 3 4 5 6)", "fixture", "metrics");
    for (name, g) in fixtures::all() {
        let l = layout(&g, &Default::default());
        let m = metrics::measure(&g, &l);
        let r = rules::check(&g, &l);
        println!("{name:<11} {m:<44} {:?}", r.counts());
        if let Some(dir) = &out {
            std::fs::write(dir.join(format!("{name}.svg")), svg::to_svg(&g, &l, name)).expect("svg");
            let mut j = String::new();
            let _ = write!(j, r#"{{"title":"{name}","rects":["#);
            for (i, r) in l.nodes.iter().enumerate() {
                let _ = write!(j, r#"{}[{},{},{},{},"{}"]"#, if i > 0 { "," } else { "" }, r.x, r.y, r.w, r.h, g.nodes[i].name);
            }
            j.push_str(r#"],"lines":["#);
            for (k, line) in l.edges.iter().enumerate() {
                let kind = match g.edges[k].kind {
                    Kind::Solid => 0,
                    Kind::Dashed => 1,
                    Kind::Dotted => 2,
                };
                let pts: Vec<String> = line.iter().map(|p| format!("[{},{}]", p.x, p.y)).collect();
                let _ =
                    write!(j, r#"{}{{"pts":[{}],"kind":{kind},"goal":{}}}"#, if k > 0 { "," } else { "" }, pts.join(","), g.edges[k].tag);
            }
            j.push_str(r#"],"junctions":["#);
            let js: Vec<String> = l.junctions.iter().map(|x| format!("[{},{}]", x.at.x, x.at.y)).collect();
            j.push_str(&js.join(","));
            j.push_str(r#"],"hops":["#);
            let hs: Vec<String> = l.hops.iter().map(|h| format!("[{},{}]", h.at.x, h.at.y)).collect();
            j.push_str(&hs.join(","));
            j.push_str("]}");
            std::fs::write(dir.join(format!("{name}.json")), j).expect("json");
        }
    }
}
