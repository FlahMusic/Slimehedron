//! What each bus node costs: 10 s of stereo at 48 kHz through each one, as a percent of real time.
//! cargo run --release -p slimehedron-core --example fx_bench
use slimehedron_core::web::fx::{Compressor, Convolver, Shaper};
use slimehedron_core::web::{BqType, Biq};
use std::time::Instant;
fn main() {
    let sr = 48000.0;
    let n = (10.0 * sr) as usize;
    let x: Vec<f32> = (0..n).map(|i| 0.3 * ((i as f32) * 0.031).sin()).collect();
    let pct = |t: Instant| t.elapsed().as_secs_f64() / 10.0 * 100.0;
    let mut c = Compressor::new(sr, -16.0, 8.0, 3.2, 0.004, 0.12);
    let t = Instant::now();
    let mut acc = 0.0f32;
    for &v in &x {
        acc += c.tick(v, v).0;
    }
    println!("compressor (stereo): {:.2} %", pct(t));
    let mut s = Shaper::new(Shaper::clamp_curve(0.891));
    let t = Instant::now();
    for &v in &x {
        acc += s.tick(v);
    }
    println!("shaper (one side):   {:.2} %", pct(t));
    let len = (1.4 * sr) as usize;
    let ir: Vec<f32> = (0..len).map(|i| if i < 800 { 0.0 } else { ((i * 7919 % 101) as f32 / 101.0 - 0.5) * (-(i as f32) / 12000.0).exp() }).collect();
    let mut cv = Convolver::new([&ir, &ir], sr);
    let t = Instant::now();
    for &v in &x {
        acc += cv.tick(v as f64, v as f64).0 as f32;
    }
    println!("convolver (stereo):  {:.2} %", pct(t));
    let mut b = Biq::new(sr, BqType::Peaking, 1000.0, 1.0).with_gain(3.0);
    let t = Instant::now();
    for (i, &v) in x.iter().enumerate() {
        acc += b.tick(v as f64, i as f64 / sr) as f32;
    }
    println!("biquad (one side):   {:.2} %", pct(t));
    println!("({})", acc);
}
