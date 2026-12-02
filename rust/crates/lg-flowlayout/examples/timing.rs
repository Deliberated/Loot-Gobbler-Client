//! How long a layout of the screenshot's route takes.
fn main() {
    let g = lg_flowlayout::fixtures::screenshot();
    let t = std::time::Instant::now();
    for _ in 0..20 {
        std::hint::black_box(lg_flowlayout::layout(&g, &Default::default()));
    }
    println!("{:.2} ms per layout", t.elapsed().as_secs_f64() * 1000.0 / 20.0);
}
