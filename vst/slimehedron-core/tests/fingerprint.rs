//! THE SOUND FINGERPRINT: a list of fixed patches, each rendered from a fresh engine and hashed bit by bit (every sample of the
//! mix and of the four separate outputs, and every MIDI note out). The numbers are in fingerprints.txt; a sound that moves by one bit turns its line red.
//!   cargo test --test fingerprint                 the check
//!   BLESS=1 cargo test --test fingerprint         writes the new numbers, after a change that was MEANT to change the sound
//! A red line is not a bug by itself: it says WHICH patches a change reached. A change meant for one effect that moves "melody saw"
//! is the bug. New features go in switched off: they must leave every old line alone and add a line of their own.
//! Same machine and toolchain only: sin and exp come from the platform's maths library.
use slimehedron_core::studio::{InEv, OutEv, Settings, Studio, Transport};

const SR: f64 = 48000.0;
const BLOCK: usize = 256;

struct Print { hash: u64, db: f64 }

fn mix(h: &mut u64, v: u32) { *h ^= v as u64; *h = h.wrapping_mul(0x100000001b3); }

/// `secs` of a patch: the DAW playing (or not), and keys as (second, key, velocity or 0 for up)
fn print_of(set: &dyn Fn(&mut Settings), secs: f64, playing: bool, keys: &[(f64, u8, f32)], block: usize) -> Print {
    let mut st = Studio::new(SR, 7);
    set(&mut st.s);
    st.dirty = true;
    let (mut l, mut r) = (vec![0f32; block], vec![0f32; block]);
    let mut out: Vec<OutEv> = Vec::with_capacity(256);
    let (mut h, mut sum, mut n) = (0xcbf29ce484222325u64, 0f64, 0usize);
    for b in 0..(secs * SR) as usize / block {
        let t = (b * block) as f64 / SR;
        let end = ((b + 1) * block) as f64 / SR;
        let ev: Vec<InEv> = keys.iter().filter(|k| k.0 >= t && k.0 < end).map(|&(at, key, vel)| {
            let at = ((at - t) * SR) as usize;
            if vel > 0.0 { InEv::NoteOn { at, key, vel } } else { InEv::NoteOff { at, key } }
        }).collect();
        out.clear();
        st.process(&Transport { playing, bpm: 100.0, beat: t * 100.0 / 60.0, tsig_num: 4, tsig_den: 4, bar_beat: f64::NAN, bar_no: 0 }, &ev, &mut l, &mut r, &mut out);
        for v in l.iter().chain(&r) { mix(&mut h, v.to_bits()); sum += (*v as f64).powi(2); }
        for s in st.stems.iter().flatten() { for v in &s[..block] { mix(&mut h, v.to_bits()); } }
        for e in &out { mix(&mut h, (b * block + e.at) as u32); mix(&mut h, u32::from_le_bytes([e.on as u8, e.ch as u8, e.key as u8, 0])); }
        n += block * 2;
    }
    Print { hash: h, db: 10.0 * (sum / n as f64 + 1e-20).log10() }
}

/// Two notes held one after the other and a chord: every voice's start, middle and end
const KEYS: &[(f64, u8, f32)] = &[(0.1, 48, 0.8), (0.7, 48, 0.0), (0.8, 72, 0.5), (1.3, 72, 0.0), (1.4, 60, 0.9), (1.4, 64, 0.9), (1.4, 67, 0.9), (2.2, 60, 0.0), (2.2, 64, 0.0), (2.2, 67, 0.0)];

type Set = Box<dyn Fn(&mut Settings) + Send + Sync>;
fn patches() -> Vec<(String, Set, f64, bool, &'static [(f64, u8, f32)])> {
    let mut v: Vec<(String, Set, f64, bool, &'static [(f64, u8, f32)])> = vec![];
    let mut hand = |n: &str, f: fn(&mut Settings)| v.push((n.into(), Box::new(move |s: &mut Settings| { s.slime = false; s.auto_notes = false; s.lead.sus = 0.5; f(s) }), 3.5, false, KEYS));
    hand("melody sine", |s| s.lead.wave = 0);
    hand("melody triangle", |s| s.lead.wave = 1);
    hand("melody saw", |s| s.lead.wave = 2);
    hand("melody square", |s| s.lead.wave = 3);
    hand("melody low note under", |s| s.lead.sub = 0.6);
    hand("melody filter", |s| { s.lead.wave = 2; s.lead.cut = 0.4; s.lead.res = 0.7; s.lead.fenv = 0.5 });
    hand("echo", |s| { s.dly = 0.4; s.dly_fb = 0.5 });
    hand("no warmth", |s| s.warm = 0.0);
    hand("full warmth", |s| s.warm = 1.0);
    for k in 0..11 { v.push((format!("song, kit {k}"), Box::new(move |s| s.kit = k), 6.0, true, &[])); }
    v.push(("song, separate outputs".into(), Box::new(|s| s.split = true), 6.0, true, &[]));
    v.push(("reese bass".into(), Box::new(|s| s.reese = true), 6.0, true, &[]));
    v.push(("effect ranges".into(), Box::new(|s| { s.dly = 0.3; s.warm = 0.7; s.fx_lo = [0.4, 0.5, 0.3]; s.fx_hi = [0.8, 0.9, 0.6] }), 6.0, true, &[]));
    v.push(("eight tones".into(), Box::new(|s| s.lead.tones = true), 6.0, true, &[]));
    v.push(("rings on the sound".into(), Box::new(|s| { s.lead.wave = 2; s.lead.cut = 0.4; s.wobble = 4; s.rings.set(5, 0, 0.4); s.rings.set(0, 2, 0.6); s.rings.set(9, 3, 0.8); s.rings.set(8, 0, -0.3) }), 6.0, true, &[]));
    v.push(("song, 20 s".into(), Box::new(|_| {}), 20.0, true, &[]));
    v
}

#[test]
fn every_patch_sounds_as_it_did() {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fingerprints.txt");
    let list = patches();
    // side by side, and each twice: a patch that is not the same twice running can't be pinned (something random got in)
    let got: Vec<(Print, Print)> = std::thread::scope(|sc| {
        let hs: Vec<_> = list.iter().map(|(_, f, secs, play, keys)| {
            sc.spawn(move || (print_of(f, *secs, *play, keys, BLOCK), print_of(f, *secs, *play, keys, BLOCK)))
        }).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut text = String::new();
    let mut bad = vec![];
    let old = std::fs::read_to_string(file).unwrap_or_default().replace('\r', "");
    for ((name, ..), (a, b)) in list.iter().zip(&got) {
        if a.hash != b.hash { bad.push(format!("{name}: two renders in a row differ")); }
        assert!(a.db > -60.0 && a.db < -3.0, "{name}: {:.1} dB is not a sound", a.db);
        let line = format!("{:016x} {:7.2} dB  {name}", a.hash, a.db);
        match old.lines().find(|l| l.ends_with(&format!("dB  {name}"))) {
            Some(l) if l == line => {}
            Some(l) => bad.push(format!("{name}: was {}, is {}", &l[..27], &line[..27])),
            None => bad.push(format!("{name}: not in the list yet")),
        }
        text += &(line + "\n");
    }
    if old.lines().count() > list.len() { bad.push("the list has lines no patch makes".into()); }
    if std::env::var("BLESS").is_ok() {
        std::fs::write(file, text).unwrap();
        println!("wrote {} fingerprints; changed: {bad:#?}", list.len());
        return;
    }
    assert!(bad.is_empty(), "the sound changed ({} of {}):\n  {}\nMeant it? BLESS=1 cargo test --test fingerprint", bad.len(), list.len(), bad.join("\n  "));
}
