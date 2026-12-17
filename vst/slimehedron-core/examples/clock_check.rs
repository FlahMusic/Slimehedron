//! Is it the music or the machine? The same first 20 s of the engine (an empty, cheap tank) rendered by a fresh
//! engine again and again: if the later runs are slower, the computer slowed down (heat, power), not the code.
use slimehedron_core::studio::{Studio, Transport};
use std::time::Instant;
fn main() {
    let sr = 48000.0;
    for run in 0..8 {
        let mut st = Studio::new(sr, 1);
        let (mut l, mut r) = (vec![0f32; 128], vec![0f32; 128]);
        let mut out = Vec::with_capacity(512);
        let mut beat = 0.0;
        let t = Instant::now();
        for _ in 0..(20.0 * sr / 128.0) as usize {
            out.clear();
            st.process(&Transport { playing: true, bpm: 120.0, beat, tsig_num: 4, tsig_den: 4, bar_beat: f64::NAN, bar_no: 0 }, &[], &mut l, &mut r, &mut out);
            beat += 128.0 / sr * 120.0 / 60.0;
        }
        println!("run {}: 20 s of music in {:.2} s", run, t.elapsed().as_secs_f64());
    }
}
