//! The melody as eight tones (spec 2026-12-30, idea 6): odd left, even right, each with a wobble of its own speed, as loud as the wave.
use slimehedron_core::studio::{tones::{Tones, N, SPEED}, InEv, Settings, Studio, Transport};
use std::f64::consts::TAU;
const SR: f64 = 48000.0;
/// a held C4 through the whole plugin
fn held(secs: f64, key: u8, set: &dyn Fn(&mut Settings)) -> [Vec<f32>; 2] {
    let mut st = Studio::new(SR, 7);
    st.s.slime = false; st.s.auto_notes = false; st.s.warm = 0.0; st.s.dly = 0.0; st.s.fx_lo[1] = 1.0;
    st.s.lead.sus = 1.0; st.s.lead.fenv = 0.0; st.s.lead.cut = 1.0; st.s.lead.tones = true; st.s.lead.shine = 1.0; st.s.lead.shimmer = 0.0;
    set(&mut st.s);
    st.changed();
    let (mut l, mut r, mut o) = (vec![0f32; 64], vec![0f32; 64], [vec![], vec![]]);
    for b in 0..((secs + 0.5) * SR / 64.0) as usize {
        let ev: Vec<InEv> = if b == 375 { vec![InEv::NoteOn { at: 0, key, vel: 0.8 }] } else { vec![] };
        st.process(&Transport { playing: false, bpm: 120.0, ..Default::default() }, &ev, &mut l, &mut r, &mut vec![]);
        if b >= 375 { o[0].extend_from_slice(&l); o[1].extend_from_slice(&r); }
    }
    o
}
fn tone(x: &[f32], hz: f64) -> f64 {
    let n = x.len() as f64;
    let (a, b) = x.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, v)| { let w = (2.0 - 2.0 * (TAU * i as f64 / n).cos()) * *v as f64 / n; let p = TAU * hz * i as f64 / SR; (a + w * p.cos(), b + w * p.sin()) });
    a.hypot(b)
}
/// the note's own pitch as played (each note is a few cents off on purpose)
fn pitch(x: &[f32], hz: f64) -> f64 { (-60..=60).map(|c| hz * 2f64.powf(c as f64 / 6000.0 * 5.0)).map(|f| (tone(x, f), f)).fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a }).1 }
fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
fn rms(x: &[f32]) -> f64 { (x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt() }

#[test]
fn odd_tones_are_on_the_left_and_even_ones_on_the_right() {
    let [l, r] = held(2.0, 60, &|_| {});
    let (l, r) = (&l[24000..72000], &r[24000..72000]);
    let f = pitch(l, 261.63);
    for k in 1..=N {
        let d = db(tone(l, f * k as f64) / tone(r, f * k as f64));
        println!("tone {k}: left over right {d:+.0} dB, {:.0} dB under the note", db(tone(l, f).max(1e-9) / tone(if k % 2 == 1 { l } else { r }, f * k as f64)));
        assert!(if k == 1 { d.abs() < 0.5 } else if k % 2 == 1 { d > 20.0 } else { d < -20.0 }, "tone {k}: {d}");
    }
    assert!(db(rms(l) / rms(r)).abs() < 2.0, "it leans over");
}
#[test]
fn each_tone_wobbles_at_its_own_speed() {
    // straight from the oscillator, 20 s: how loud each tone is, 25 times a second
    let mut t = Tones::default();
    t.start(1.0, 1.0);
    let f = 200.0;
    let x: Vec<(f64, f64)> = (0..(20.0 * SR) as usize).map(|i| t.tick(f / SR, i as f64 / SR, SR)).collect();
    for k in 0..N {
        let line: Vec<f64> = (0..500).map(|j| { let (mut a, mut b) = (0.0, 0.0); for i in j * 1920..(j + 1) * 1920 { let v = if k % 2 == 0 { x[i].0 } else { x[i].1 }; let p = TAU * f * (k + 1) as f64 * i as f64 / SR; a += v * p.cos(); b += v * p.sin(); } a.hypot(b) }).collect();
        let m = line.iter().sum::<f64>() / 500.0;
        let got = (40..700).map(|i| i as f64 * 0.005).map(|h| { let (a, b) = line.iter().enumerate().fold((0.0, 0.0), |(a, b), (j, v)| { let p = TAU * h * j as f64 / 25.0; (a + (v - m) * p.cos(), b + (v - m) * p.sin()) }); (a.hypot(b), h) }).fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a }).1;
        println!("tone {}: wobbles at {got:.2} Hz, meant {:.2}", k + 1, SPEED[k]);
        assert!((got - SPEED[k]).abs() < 0.04);
    }
}
#[test]
fn it_is_as_loud_as_the_wave_it_stands_in_for_and_never_clips() {
    // straight from the oscillator (the melody's eq after it treats a bright sound and a round one differently, as it should)
    for hz in [130.8, 261.6, 523.3] {
        for shine in [0.0, 0.5, 1.0] {
            let mut t = Tones::default();
            t.start(shine, 0.0);
            let p = (0..96000).map(|i| { let (l, r) = t.tick(hz / SR, i as f64 / SR, SR); (l * l + r * r) / 2.0 }).sum::<f64>() / 96000.0;
            // the triangle's: a third
            assert!((10.0 * (p * 3.0).log10()).abs() < 0.2, "{hz} Hz, {shine}: {:+.2} dB", 10.0 * (p * 3.0).log10());
        }
    }
    let mut t = Tones::default();
    t.start(1.0, 0.0);
    let top = (0..96000).map(|i| { let (l, r) = t.tick(220.3 / SR, i as f64 / SR, SR); l.abs().max(r.abs()) }).fold(0.0, f64::max);
    println!("its highest sample {top:.2} (the triangle's: 1)");
    assert!(top < 2.0);
}
#[test]
fn nothing_folds_back_from_above() {
    let mut t = Tones::default();
    t.start(1.0, 0.0);
    // a note at 5 kHz: only its first four tones fit
    let x: Vec<f32> = (0..48000).map(|i| { let (l, r) = t.tick(5000.0 / SR, i as f64 / SR, SR); (l + r) as f32 }).collect();
    let note = tone(&x[..], 5000.0);
    for alias in [23000.0, 18000.0, 13000.0, 8000.0, 3000.0, 2000.0, 12000.0, 7000.0] { assert!(db(tone(&x, alias) / note) < -80.0, "{alias} Hz: {:.0} dB", db(tone(&x, alias) / note)); }
}
