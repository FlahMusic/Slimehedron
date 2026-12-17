//! The worst case for a small audio buffer: the engine at 128 samples (2.7 ms at 48 kHz) with the slime filling the
//! tank to the brim, the goo's work spread over the blocks (as the plugin) against done on the tick (as before).
//! The two engines take turns block by block, so a computer that slows down when hot slows both the same.
//! cargo run --release --example full_bench [-- <block> <seconds>]
use slimehedron_core::studio::{Studio, Transport};
use std::time::Instant;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let blk: usize = a.get(1).and_then(|v| v.parse().ok()).unwrap_or(128);
    let secs: f64 = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(150.0);
    let sr = 48000.0;
    let mut eng = [Studio::new(sr, 1), Studio::new(sr, 1)];
    let (mut l, mut r) = (vec![0f32; blk], vec![0f32; blk]);
    let mut out = Vec::with_capacity(512);
    let mut beat = 0.0;
    let per = (10.0 * sr / blk as f64) as usize;
    let mut times: [Vec<f64>; 2] = [vec![], vec![]];
    let mut parts: Vec<(f64, [f64; 3], usize)> = vec![]; // engine 0's blocks: time, its three sections, which block
    for w in 0..(secs / 10.0) as usize {
        let mut win: [Vec<f64>; 2] = [vec![], vec![]];
        for _ in 0..per {
            let tr = Transport { playing: true, bpm: 120.0, beat, tsig_num: 4, tsig_den: 4, bar_beat: f64::NAN, bar_no: 0 };
            for k in 0..2 {
                eng[1].tank.set_goo_deferred(false); // engine 1: the goo all on the tick, as before
                out.clear();
                let p0 = eng[k].prof;
                let b = Instant::now();
                eng[k].process(&tr, &[], &mut l, &mut r, &mut out);
                let e = b.elapsed().as_secs_f64() * 1000.0;
                win[k].push(e);
                if k == 0 { let p1 = eng[0].prof; parts.push((e, [(p1[0] - p0[0]) * 1e3, (p1[1] - p0[1]) * 1e3, (p1[2] - p0[2]) * 1e3], parts.len())); }
            }
            beat += blk as f64 / sr * 120.0 / 60.0;
        }
        let st = |v: &Vec<f64>| { let mut s = v.clone(); s.sort_by(|a, b| a.partial_cmp(b).unwrap()); (s[s.len() / 2], s[s.len() * 999 / 1000], s[s.len() - 1]) };
        let (a0, b0) = (st(&win[0]), st(&win[1]));
        println!("{:3}-{:3} s fill {:.2}  spread: median {:.3} 99.9% {:.2} worst {:.2} ms | on the tick: median {:.3} 99.9% {:.2} worst {:.2} ms",
            w * 10, w * 10 + 10, eng[0].tank.goo().fill(), a0.0, a0.1, a0.2, b0.0, b0.1, b0.2);
        for k in 0..2 { times[k].extend(win[k].drain(..)); }
    }
    // the block's worst against its own median: the spikes a small buffer has to swallow
    for (k, name) in ["spread", "on the tick"].iter().enumerate() {
        let mut s = times[k].clone(); s.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = s[s.len() / 2];
        let spikes = times[k].iter().filter(|&&t| t > med * 6.0).count();
        println!("{}: median {:.3} ms, blocks over 6x the median: {}, worst {:.2} ms", name, med, spikes, s[s.len() - 1]);
    }
    // the effects' time by the block's place in the reverb's 512 samples (4 blocks of 128)
    let mut m4 = [0.0f64; 4];
    for p in &parts { m4[p.2 % (512 / blk).max(1)] += p.1[2]; }
    println!("fx ms by block place in the reverb's 512: {:?}", m4.iter().map(|v| (v / parts.len() as f64 * 4.0 * 1000.0).round() / 1000.0).collect::<Vec<_>>());
    parts.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let mut sum = [0.0; 3];
    for p in parts.iter().take(200) { for i in 0..3 { sum[i] += p.1[i]; } }
    println!("the 200 slowest spread blocks: tank+plan {:.2} ms, voices {:.2} ms, fx {:.2} ms on average", sum[0] / 200.0, sum[1] / 200.0, sum[2] / 200.0);
    for p in parts.iter().take(8) { println!("  block {:6} ({:.1} s): {:.2} ms = tank+plan {:.2} voices {:.2} fx {:.2}", p.2, p.2 as f64 * blk as f64 / sr, p.0, p.1[0], p.1[1], p.1[2]); }
}
