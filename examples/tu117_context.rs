use nvidia_userspace_re::cuda_context::ContextDevice;
use std::time::{Duration, Instant};

fn stats(label: &str, elapsed: &[Duration]) {
    let mut warm = elapsed[1..].to_vec();
    warm.sort_unstable();
    let ms = |duration: Duration| duration.as_secs_f64() * 1000.0;
    println!(
        "{label} first={:.6} p50={:.6} min={:.6} max={:.6} ms",
        ms(elapsed[0]),
        (ms(warm[19]) + ms(warm[20])) / 2.0,
        ms(warm[0]),
        ms(warm[39])
    );
}

fn main() {
    let mut create = Vec::new();
    let mut destroy = Vec::new();
    let mut cycle = Vec::new();
    let t = Instant::now();
    let device = ContextDevice::open(0).expect("open TU117");
    println!("open: {:.6} ms", t.elapsed().as_secs_f64() * 1e3);
    for _ in 0..41 {
        let start = Instant::now();
        let ctx = device.create_context().unwrap_or_else(|e| {
            eprintln!("{e:?}");
            std::process::exit(1)
        });
        let middle = Instant::now();
        drop(ctx);
        let end = Instant::now();
        create.push(middle - start);
        destroy.push(end - middle);
        cycle.push(end - start);
    }
    stats("create", &create);
    stats("destroy", &destroy);
    stats("cycle", &cycle);
}
