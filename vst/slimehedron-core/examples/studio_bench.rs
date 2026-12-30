//! How fast the studio engine runs: renders 20 s at 48 kHz in 512-sample blocks and prints the real-time factor.
//! cargo run --release --example studio_bench
use slimehedron_core::studio::{Studio, Transport};
use std::time::Instant;
fn main() {
    if std::env::var("FTZ").is_ok() {
        #[allow(deprecated)]
        unsafe { use std::arch::x86_64::*; _mm_setcsr(_mm_getcsr() | 0x8040); }
    }
    let sr = 48000.0;
    let mut st = Studio::new(sr, 1);
    let off = std::env::var("OFF").unwrap_or_default();
    if off.contains("drums") { st.s.drums_on = false; }
    if off.contains("band") { st.s.band_on = false; }
    if off.contains("tank") { st.s.auto_notes = false; }
    if std::env::var("TONES").is_ok() { st.s.lead.tones = true; }
    if std::env::var("RANGES").is_ok() { st.s.fx_lo = [0.3; 3]; st.s.fx_hi = [0.7; 3]; }
    st.changed();
    let (mut l, mut r) = (vec![0f32; 512], vec![0f32; 512]);
    let mut out = Vec::with_capacity(512);
    let mut beat = 0.0;
    let blocks = (20.0 * sr / 512.0) as usize;
    let t = Instant::now();
    let mut times = vec![];
    for _ in 0..blocks {
        let b = Instant::now();
        out.clear();
        st.process(&Transport { playing: true, bpm: 100.0, beat, tsig_num: 4, tsig_den: 4, bar_beat: f64::NAN, bar_no: 0 }, &[], &mut l, &mut r, &mut out);
        times.push(b.elapsed().as_secs_f64() * 1000.0);
        beat += 512.0 / sr * 100.0 / 60.0;
    }
    let el = t.elapsed().as_secs_f64();
    let first = times[0];
    let mut t2 = times[1..].to_vec();
    t2.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p = |q: f64| t2[((t2.len() - 1) as f64 * q) as usize];
    let slow: Vec<usize> = times.iter().enumerate().filter(|(_, &x)| x > 5.0).map(|(i, _)| i).collect();
    let slow: Vec<usize> = slow.iter().copied().step_by((slow.len() / 12).max(1)).collect();
    println!("20 s in {:.2} s: {:.1}% of real time; block {:.2} ms: first {:.2}, median {:.2}, 99% {:.2}, worst {:.2}; slow blocks {:?}",
        el, el / 20.0 * 100.0, 512.0 / sr * 1000.0, first, p(0.5), p(0.99), p(1.0), slow);
    println!("schedule {:.2} s, voices {:.2} s, buses+fx {:.2} s", st.prof[0], st.prof[1], st.prof[2]);
}
