//! How long a layout of each real route takes.
fn main() {
    for (name, g) in
        lg_flowlayout::fixtures::all().into_iter().filter(|f| matches!(f.0, "screenshot" | "tracked" | "marked" | "marked_later"))
    {
        let t = std::time::Instant::now();
        let n = 3;
        for _ in 0..n {
            std::hint::black_box(lg_flowlayout::layout(&g, &Default::default()));
        }
        println!("{name}: {:.0} ms per layout", t.elapsed().as_secs_f64() * 1000.0 / n as f64);
    }
}
