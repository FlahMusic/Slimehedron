//! Same 5 s rendered 4 times by fresh engines: if the slow blocks follow wall time it is the machine, not the music.
use slimehedron_core::studio::{Studio, Transport};
use std::time::Instant;
fn main() {
    let sr = 48000.0;
    for run in 0..4 {
        let mut st = Studio::new(sr, 1);
        let (mut l, mut r) = (vec![0f32; 512], vec![0f32; 512]);
        let mut out = Vec::with_capacity(512);
        let mut beat = 0.0;
        let mut slow = 0;
        let mut worst = 0f64;
        let t = Instant::now();
        for _ in 0..(5.0 * sr / 512.0) as usize {
            let b = Instant::now();
            out.clear();
            st.process(&Transport { playing: true, bpm: 100.0, beat, tsig_num: 4, tsig_den: 4, bar_beat: f64::NAN, bar_no: 0 }, &[], &mut l, &mut r, &mut out);
            let e = b.elapsed().as_secs_f64() * 1000.0;
            if e > 5.0 { slow += 1; }
            worst = worst.max(e);
            beat += 512.0 / sr * 100.0 / 60.0;
        }
        println!("run {} (wall {:.1} s): {} slow blocks, worst {:.1} ms", run, t.elapsed().as_secs_f64(), slow, worst);
    }
}
