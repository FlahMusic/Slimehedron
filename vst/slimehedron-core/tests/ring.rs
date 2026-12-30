//! The rings, by ear: what a ring draws round a knob is what the sound does (spec 2026-12-30, idea 2).
use slimehedron_core::studio::{ring::Knob, InEv, OutEv, Settings, Studio, Transport};
use std::f64::consts::TAU;
const SR: f64 = 48000.0;
const B: usize = 64;

/// a held note (or a playing song) for `secs`: left, and the MIDI out
fn go(set: &dyn Fn(&mut Settings), secs: f64, playing: bool, key: Option<u8>) -> (Vec<f32>, Vec<OutEv>) {
    let mut st = Studio::new(SR, 7);
    st.s.slime = false;
    st.s.auto_notes = false;
    st.s.warm = 0.0;
    st.s.lead.sus = 1.0;
    st.s.lead.atk = 0.0;
    st.s.lead.fenv = 0.0;
    set(&mut st.s);
    st.dirty = true;
    let (mut l, mut r, mut all, mut m) = (vec![0f32; B], vec![0f32; B], vec![], vec![]);
    // (stopped: let the knobs settle first, as they glide)
    for b in 0..((secs + 1.0) * SR) as usize / B {
        let t = (b * B) as f64 / SR;
        let ev: Vec<InEv> = if b == SR as usize / B { key.map(|key| InEv::NoteOn { at: 0, key, vel: 0.8 }).into_iter().collect() } else { vec![] };
        let mut out = vec![];
        st.process(&Transport { playing, bpm: 120.0, beat: t * 2.0, ..Default::default() }, &ev, &mut l, &mut r, &mut out);
        if t >= 1.0 { all.extend_from_slice(&l); }
        m.extend(out);
    }
    (all, m)
}
fn rms(x: &[f32]) -> f64 { (x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt() }
/// how loud one frequency is
fn tone(x: &[f32], hz: f64) -> f64 {
    let n = x.len() as f64;
    let (mut a, mut b) = (0.0, 0.0);
    for (i, v) in x.iter().enumerate() {
        let w = 0.5 - 0.5 * (TAU * i as f64 / n).cos();
        a += *v as f64 * w * (TAU * hz * i as f64 / SR).cos();
        b += *v as f64 * w * (TAU * hz * i as f64 / SR).sin();
    }
    4.0 * a.hypot(b) / n
}
fn db(a: f64, b: f64) -> f64 { 20.0 * (a / b).log10() }
/// the 12th partial of a held C3 saw over its first: how open the filter is, 85 ms at a time
fn open(x: &[f32]) -> Vec<f64> { let f = 440.0 * 2f64.powf(-21.0 / 12.0); x.chunks_exact(4096).skip(2).map(|c| db(tone(c, f * 12.0), tone(c, f))).collect() }
fn span(v: &[f64]) -> (f64, f64) { (v.iter().cloned().fold(f64::MAX, f64::min), v.iter().cloned().fold(f64::MIN, f64::max)) }

#[test]
fn a_ring_on_the_cutoff_reaches_exactly_its_ends_while_the_note_rings() {
    let still = |c: f64| { let v = open(&go(&move |s| { s.lead.wave = 2; s.lead.cut = c }, 2.0, false, Some(48)).0); v[v.len() / 2] };
    let (lo, hi) = (still(0.35), still(0.75));
    let moving = open(&go(&|s| { s.lead.wave = 2; s.lead.cut = 0.35; s.rings.set(Knob::Cutoff as usize, 0, 0.4) }, 5.0, false, Some(48)).0);
    let (a, b) = span(&moving);
    println!("still {lo:.1} and {hi:.1} dB, moving {a:.1} .. {b:.1}");
    assert!(hi - lo > 10.0 && (a - lo).abs() < 1.5 && (b - hi).abs() < 1.5);
    // the other way: a ring that goes down from the knob
    let down = span(&open(&go(&|s| { s.lead.wave = 2; s.lead.cut = 0.75; s.rings.set(Knob::Cutoff as usize, 0, -0.4) }, 5.0, false, Some(48)).0));
    assert!((down.0 - lo).abs() < 1.5 && (down.1 - hi).abs() < 1.5, "{down:?}");
}

#[test]
fn a_ring_on_the_volume_reaches_its_ends_at_every_wobble_and_does_not_buzz() {
    let still = |v: f64| rms(&go(&move |s| { s.lead.wave = 0; s.vol = v * 0.85 }, 2.0, false, Some(69)).0[24000..72000]);
    let (lo, hi) = (still(0.1), still(0.4));
    for (wob, name) in [(2u8, "1 bar"), (4, "1/4"), (5, "1/8")] {
        let x = go(&move |s| { s.lead.wave = 0; s.vol = 0.085; s.wobble = wob; s.rings.set(Knob::Volume as usize, 0, 0.3) }, 5.0, false, Some(69)).0;
        let (a, b) = span(&x[24000..].chunks_exact(480).map(rms).collect::<Vec<_>>());
        println!("{name}: {:.2} dB from the low end, {:.2} from the high", db(a, lo), db(b, hi));
        assert!(db(a, lo).abs() < 1.5 && db(b, hi).abs() < 1.0, "{name}");
        // steps would buzz at the block rate either side of the note: 750 Hz away
        let c = &x[24000..24000 + 96000];
        let buzz = [440.0 + 750.0, 750.0 - 440.0].iter().map(|f| db(tone(c, *f), tone(c, 440.0))).fold(f64::MIN, f64::max);
        println!("{name}: the steps are {buzz:.0} dB under the note");
        assert!(buzz < -70.0, "{name}: {buzz}");
    }
}

#[test]
fn hits_jump_and_fall_and_dice_moves_on_the_beat() {
    let mut s = slimehedron_core::studio::ring::Sources::new(1);
    s.hit(127.0);
    let mut seen = vec![];
    for i in 0..3000 { s.step(i as f64 * 0.001 * 2.0, 0.001, 2, 0.4); seen.push(s.now); }
    let top = seen[..40].iter().map(|n| n[2]).fold(0.0, f64::max);
    assert!(top > 0.85 && seen[600][2] < 0.12, "{top} {}", seen[600][2]);
    let moves = (1..3000).filter(|&i| (seen[i][3] - seen[i - 1][3]).abs() > 0.004).map(|i| (i / 500) as i32).collect::<std::collections::BTreeSet<_>>();
    assert!(moves.len() >= 4, "the dice moved in {moves:?} of 6 beats");
    assert!(seen.iter().flatten().all(|v| (0.0..=1.0).contains(v)) && (seen[0][1] - 0.4).abs() < 1e-9);
}

#[test]
fn rings_never_change_the_notes() {
    let notes = |f: fn(&mut Settings)| go(&move |s| { s.slime = true; s.auto_notes = true; f(s) }, 12.0, true, None).1.iter().map(|e| (e.on, e.ch, e.key as u8, e.at)).collect::<Vec<_>>();
    let a = notes(|_| {});
    let b = notes(|s| for k in 0..slimehedron_core::studio::ring::NKNOB { for q in 0..4 { s.rings.set(k, q, 0.5) } });
    assert!(a.len() > 200 && a == b, "{} against {}", a.len(), b.len());
}

#[test]
fn every_ring_at_its_worst_stays_a_sound() {
    for sign in [1.0f32, -1.0] {
        let x = go(&move |s| { s.slime = true; s.auto_notes = true; s.wobble = 6; for k in 0..slimehedron_core::studio::ring::NKNOB { for q in 0..4 { s.rings.set(k, q, sign) } } }, 15.0, true, Some(60)).0;
        assert!(x.iter().all(|v| v.is_finite() && v.abs() <= 0.892), "{sign}: {}", x.iter().fold(0f32, |m, v| m.max(v.abs())));
    }
}
