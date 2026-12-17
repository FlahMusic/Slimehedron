//! The tank alone: ms a tick over 30 s (60 ticks a second), to see what grows. cargo run --release --example tank_bench
use slimehedron_core::tank::{Clock, Tank, TankSettings};
use std::time::Instant;
fn main() {
    let mut t = Tank::new(TankSettings::default(), 1);
    t.start(0.0);
    let secs: usize = std::env::var("SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
    for s in 0..secs {
        let mut worst = 0f64;
        let mut sum = 0.0;
        for k in 0..60 {
            let now = (s * 60 + k) as f64 * 1000.0 / 60.0;
            let b = Instant::now();
            t.tick(&Clock { now_ms: now, bpm: 100.0, playing: true });
            let e = b.elapsed().as_secs_f64() * 1000.0;
            worst = worst.max(e);
            sum += e;
        }
        println!("{:2}s balls {:2} drops {:4} fill {:.2}  mean {:.3} ms worst {:.3} ms", s, t.balls().len(), t.goo().drops().len(), t.goo().fill(), sum / 60.0, worst);
    }
}
