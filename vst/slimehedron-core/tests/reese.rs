//! The reese (spec 2026-12-30, idea 3): it beats at the speed it says, on every note, and every note opens the same way.
use slimehedron_core::studio::voices::Bass;
use std::f64::consts::TAU;
const SR: f64 = 48000.0;
fn note(hz: f64, beat: Option<f64>, secs: f64, at: f64) -> Vec<f64> {
    let mut b = Bass::idle(SR);
    b.start(SR, hz, 0.1, at, secs, None);
    if let Some(x) = beat { b.reese(SR, x); }
    let from = (at * SR).ceil() as usize;
    (0..(secs * SR) as usize).map(|i| b.tick((from + i) as f64 / SR)).collect()
}
/// the loudness of one partial over time, 100 times a second
fn partial(x: &[f64], hz: f64, win: usize) -> Vec<f64> {
    (0..(x.len() - win) / 480).map(|k| {
        let (mut a, mut b) = (0.0, 0.0);
        for i in 0..win { let j = k * 480 + i; let w = 0.5 - 0.5 * (TAU * i as f64 / win as f64).cos(); a += x[j] * w * (TAU * hz * j as f64 / SR).cos(); b += x[j] * w * (TAU * hz * j as f64 / SR).sin(); }
        a.hypot(b)
    }).collect()
}
/// how fast a line goes up and down: the best fitting wave between 0.2 and 12 Hz
fn speed(v: &[f64]) -> f64 {
    let m = v.iter().sum::<f64>() / v.len() as f64;
    let n = v.len() as f64;
    (40..2400).map(|i| i as f64 * 0.005).map(|f| {
        let (mut a, mut b) = (0.0, 0.0);
        for (k, x) in v.iter().enumerate() { let t = k as f64 / 100.0; let w = 0.5 - 0.5 * (TAU * k as f64 / n).cos(); a += (x - m) * w * (TAU * f * t).cos(); b += (x - m) * w * (TAU * f * t).sin(); }
        (a.hypot(b), f)
    }).fold((0.0, 0.0), |q, r| if r.0 > q.0 { r } else { q }).1
}
fn rms(x: &[f64]) -> f64 { (x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64).sqrt() }

#[test]
fn it_beats_at_the_speed_it_says_on_every_note() {
    for beat in [0.5, 2.0, 5.0] {
        for hz in [49.0, 65.4, 98.0, 146.8] {
            let x = note(hz, Some(beat), 10.0, 0.0);
            let got = speed(&partial(&x[4800..x.len() - 24000], hz, 4800));
            println!("{hz} Hz at {beat}: beats at {got:.3}");
            assert!((got - beat).abs() <= 0.05, "{hz} Hz: {got} for {beat}");
        }
    }
}
#[test]
fn every_note_opens_the_same_way() {
    let a = note(65.4, Some(3.0), 1.0, 0.0);
    // started later, at a moment that is no whole number of anything
    let b = note(65.4, Some(3.0), 1.0, 48000.0 * 7.0 / SR);
    let far = a[..2400].iter().zip(&b).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max);
    assert!(far < 1e-6 * rms(&a) + 1e-9, "{far}");
    // and in step: a note opens at the top of a slow beat, not somewhere in the middle of one
    let a = note(65.4, Some(1.0), 2.0, 0.0);
    let env = |x: &[f64]| x.chunks_exact(1468).map(rms).collect::<Vec<_>>();
    let e = env(&a);
    assert!(e[1] > 0.93 * e.iter().cloned().fold(0.0, f64::max), "{e:?}");
}
#[test]
fn it_is_as_loud_as_the_round_bass() {
    for hz in [49.0, 65.4, 98.0, 146.8] {
        let d = 20.0 * (rms(&note(hz, Some(1.0), 4.0, 0.0)) / rms(&note(hz, None, 4.0, 0.0))).log10();
        println!("{hz} Hz: {d:+.1} dB");
        assert!(d.abs() < 2.0, "{hz} Hz: {d:+.1} dB");
    }
}
#[test]
fn the_beat_can_move_while_it_rings_without_a_click() {
    let mut b = Bass::idle(SR);
    b.start(SR, 65.4, 0.1, 0.0, 4.0, None);
    b.reese(SR, 0.5);
    let (mut last, mut step) = (0.0, vec![0f64; 2]);
    for i in 0..96000 {
        if i % 4800 == 0 && i > 0 { b.beat(if (i / 4800) % 2 == 0 { 0.5 } else { 8.0 }); }
        let v = b.tick(i as f64 / SR);
        let k = (i % 4800 < 8 && i > 0) as usize;
        if i > 2400 { step[k] = step[k].max((v - last).abs()); }
        last = v;
    }
    assert!(step[1] <= step[0], "a jump of {} where a wave's own steepest is {}", step[1], step[0]);
}
