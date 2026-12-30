//! Where an effect works (spec 2026-12-30, idea 5): nothing an octave and a half outside its bracket, all of it inside, no click between.
use slimehedron_core::studio::{range, InEv, Settings, Studio, Transport};
use std::f64::consts::TAU;
const SR: f64 = 48000.0;
const B: usize = 64;
fn go(secs: f64, key: u8, set: &dyn Fn(&mut Settings), mv: &dyn Fn(f64, &mut Settings)) -> (Vec<f32>, Vec<f32>) {
    let mut st = Studio::new(SR, 7);
    st.s.slime = false; st.s.auto_notes = false; st.s.warm = 0.0; st.s.dly = 0.0;
    st.s.lead.wave = 0; st.s.lead.sus = 1.0; st.s.lead.atk = 0.3; st.s.lead.fenv = 0.0; st.s.lead.cut = 1.0;
    set(&mut st.s);
    st.dirty = true;
    let (mut l, mut r, mut all, mut stem) = (vec![0f32; B], vec![0f32; B], vec![], vec![]);
    for b in 0..((secs + 0.5) * SR) as usize / B {
        let t = (b * B) as f64 / SR - 0.5;
        let ev: Vec<InEv> = if b == SR as usize / 2 / B { vec![InEv::NoteOn { at: 0, key, vel: 0.8 }] } else { vec![] };
        mv(t, &mut st.s);
        st.process(&Transport { playing: false, bpm: 120.0, beat: 0.0, ..Default::default() }, &ev, &mut l, &mut r, &mut vec![]);
        if t >= 0.0 { all.extend_from_slice(&l); stem.extend_from_slice(&st.stems[0][0][..B]); }
    }
    (all, stem)
}
/// one frequency of a stretch: how loud and where in its turn
fn tone(x: &[f32], hz: f64) -> (f64, f64) {
    let n = x.len() as f64;
    x.iter().enumerate().fold((0.0, 0.0), |(a, b), (i, v)| {
        let w = (2.0 - 2.0 * (TAU * i as f64 / n).cos()) * *v as f64 / n;
        (a + w * (TAU * hz * i as f64 / SR).cos(), b + w * (TAU * hz * i as f64 / SR).sin())
    })
}
fn off(a: (f64, f64), b: (f64, f64)) -> f64 { (a.0 - b.0).hypot(a.1 - b.1) }
fn db(x: f64) -> f64 { 20.0 * x.max(1e-12).log10() }
const STILL: &dyn Fn(f64, &mut Settings) = &|_, _| {};

#[test]
fn an_effect_works_inside_its_bracket_and_nowhere_else() {
    let key = 81; // 880 Hz
    let f = 440.0 * 2f64.powf((key as f64 - 69.0) / 12.0);
    let at = |oct: f64| range::place(f * 2f64.powf(oct));
    for fx in 0..range::NFX {
        let set = move |lo: f64, hi: f64, on: bool| move |s: &mut Settings| {
            s.dly = if on && fx == 0 { 0.4 } else { 0.0 };
            s.warm = if on && fx == 2 { 0.8 } else { 0.0 };
            s.fx_lo[fx] = lo;
            s.fx_hi[fx] = hi;
        };
        let hear = |lo: f64, hi: f64, on: bool| { let x = go(3.0, key, &set(lo, hi, on), STILL).0; tone(&x[(SR * 2.0) as usize..], f) };
        // none of it: the knob at nothing (the room has no knob: its bracket five octaves up)
        let none = if fx == 1 { hear(at(4.4), 1.0, true) } else { hear(0.0, 1.0, false) };
        let whole = off(hear(0.0, 1.0, true), none);
        let inside = off(hear(at(-2.0), at(2.0), true), none);
        let above = off(hear(at(1.5), 1.0, true), none);
        let below = off(hear(0.0, at(-1.5), true), none);
        let crossed = off(hear(at(2.0), at(-2.0), true), none);
        println!("{}: inside {:+.1} dB, bracket above it {:.0} dB, below it {:.0} dB", range::NAMES[fx], db(inside / whole), db(above / whole), db(below / whole));
        assert!(db(above / whole) < -40.0 && db(below / whole) < -40.0, "{} leaks", range::NAMES[fx]);
        assert!(db(inside / whole).abs() < 3.0 && crossed == inside);
    }
}
#[test]
fn the_parts_on_their_own_outputs_follow_the_warmths_bracket() {
    let f = 440.0 * 2f64.powf((105.0 - 69.0) / 12.0); // 3520 Hz: where the warmth closes the top
    let part = |w: f64, hi: f64| { let x = go(2.0, 105, &|s| { s.split = true; s.warm = w; s.fx_hi[2] = hi; }, STILL).1; tone(&x[SR as usize..], f) };
    let (none, whole, out) = (part(0.0, 1.0), part(1.0, 1.0), part(1.0, range::place(f / 2f64.powf(1.5))));
    println!("part: {:.0} dB", db(off(out, none) / off(whole, none)));
    assert!(db(off(out, none) / off(whole, none)) < -40.0);
}
#[test]
fn a_bracket_moves_and_closes_without_a_click() {
    let on = |s: &mut Settings| { s.dly = 0.4; s.warm = 0.8; };
    let top = |x: &[f32]| { let d: Vec<f32> = x.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).collect(); d[(SR * 0.6) as usize..].iter().cloned().fold(0.0, f32::max) as f64 };
    let still = top(&go(3.0, 69, &on, STILL).0);
    for (name, a, b) in [("a handle dragged across", [0.0, 0.9], [0.55, 0.9]), ("opened and closed", [0.0, 1.0], [0.3, 0.6]), ("a jump past the note", [0.1, 0.35], [0.6, 0.9])] {
        for fx in 0..range::NFX {
            let jump = top(&go(3.0, 69, &on, &|t, s| {
                // (the first moves in 0.2 s like a hand, the others jump at once, four times a second)
                let p = (t * 4.0).rem_euclid(2.0);
                let k = if name.contains("dragged") { (1.0 - (p - 1.0).abs()).clamp(0.0, 1.0) } else { (p >= 1.0) as u8 as f64 };
                s.fx_lo[fx] = a[0] + (b[0] - a[0]) * k;
                s.fx_hi[fx] = a[1] + (b[1] - a[1]) * k;
            }).0);
            println!("{name}, {}: sharpest corner {:+.1} dB against a still one", range::NAMES[fx], db(jump / still));
            assert!(db(jump / still) < 6.0);
        }
    }
}
#[test]
fn wide_open_is_the_old_sound_bit_for_bit_also_after_a_trip() {
    let on = |s: &mut Settings| { s.dly = 0.4; s.warm = 0.8; };
    let a = go(1.0, 69, &on, STILL).0;
    let b = go(1.0, 69, &on, &|_, s| { s.fx_lo = [0.0; 3]; s.fx_hi = [1.0; 3]; }).0;
    assert_eq!(a, b);
    // closed for a while before the note, then open: only the filters' last crumbs may differ
    let c = go(1.0, 69, &on, &|t, s| s.fx_lo = if t < -0.3 { [0.5; 3] } else { [0.0; 3] }).0;
    assert_eq!(a, c);
}
