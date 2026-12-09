use super::*;
use crate::music::scales::by_id;
use std::fmt::Write;

fn dump(b: &mut Band, sc: &Scale, bars: usize, tag: &str, out: &mut String) {
    let mut o = BandBar::default();
    for i in 0..bars {
        b.next_bar(sc, &mut o);
        writeln!(out, "{} bar {} chord {} next {} fill {} key {}", tag, i, o.chord, o.next, o.fill as i32, o.key_moved as i32).unwrap();
        for d in o.drums() {
            writeln!(out, " D {} {} {} {} {:.6}", d.step, d.note, d.vel, d.kind, d.nudge).unwrap();
        }
        for n in o.bass() {
            writeln!(out, " B {} {} {} {:.4} {:.6} {:.6}", n.step, n.len, n.vel, n.cents, n.nudge, n.gate).unwrap();
        }
        for n in o.comp() {
            writeln!(out, " C {} {} {} {:.4} {:.6}", n.step, n.len, n.vel, n.cents, n.nudge).unwrap();
        }
    }
}

/// The same scenarios as vst/tools/band-ref.c, which prints the FM-1's C band (itself the site's, note for note:
/// check-band.js) into band_golden.txt. Every drum hit, bass note and chord note, every nudge, must match.
#[test]
fn band_matches_the_c() {
    let mut out = String::new();
    let scales = ["major", "minor", "dorian", "pentaMaj", "edo19all", "maqamRast"];
    for k in 0..NKITS {
        for (s, id) in scales.iter().enumerate() {
            let mut b = Band::new(k, 12345u32.wrapping_add(977 * k as u32).wrapping_add(31 * s as u32));
            b.journey = 24;
            b.step_ms = 150.0;
            b.bpm = 100.0;
            b.swmod = 0.6;
            let tag = format!("{}/{}", KIT_NAME[k], id);
            dump(&mut b, by_id(id).unwrap(), 20, &tag, &mut out);
        }
        let major = by_id("major").unwrap();
        let minor = by_id("minor").unwrap();
        let dorian = by_id("dorian").unwrap();
        {
            let mut b = Band::new(k, 777 + k as u32);
            b.human = false;
            dump(&mut b, major, 12, "robot", &mut out);
        }
        {
            let mut b = Band::new(k, 99 + k as u32);
            b.cm_chart(chart_for(minor, k as i32), minor, 1);
            dump(&mut b, minor, 16, "chart", &mut out);
        }
        {
            let mut b = Band::new(k, 5 + k as u32);
            b.cm_famous(k * 3, k & 1 == 1, 2);
            dump(&mut b, major, 16, "famous", &mut out);
        }
        {
            let mut b = Band::new(k, 55 + k as u32);
            b.cm_grow(5, dorian);
            dump(&mut b, dorian, 12, "grow", &mut out);
        }
        {
            let mut b = Band::new(k, 3 + k as u32);
            b.pat_from_kit();
            b.pat_on = true;
            b.pat[1] |= 0x0808;
            dump(&mut b, major, 8, "pattern", &mut out);
        }
        {
            let mut b = Band::new(k, 11 + k as u32);
            b.hand_deg = hand_root(major, &[9, 0, 4]);
            dump(&mut b, major, 6, "hand", &mut out);
        }
    }
    let golden = include_str!("band_golden.txt");
    let (mut gl, mut ol) = (golden.lines(), out.lines());
    let mut n = 0;
    loop {
        match (gl.next(), ol.next()) {
            (None, None) => break,
            (g, o) => {
                n += 1;
                assert_eq!(o, g, "line {} differs from the C band", n);
            }
        }
    }
    assert!(n > 10000, "only {} lines compared", n);
}

#[test]
fn every_kit_plays_drums_bass_and_chords() {
    let major = by_id("major").unwrap();
    for k in 0..NKITS {
        let mut b = Band::new(k, 42);
        let mut o = BandBar::default();
        let (mut d, mut bs, mut c) = (0, 0, 0);
        for _ in 0..8 {
            b.next_bar(major, &mut o);
            d += o.nd;
            bs += o.nb;
            c += o.nc;
        }
        assert!(d > 16 && bs >= 8 && c >= 8, "{}: drums {} bass {} chords {}", KIT_NAME[k], d, bs, c);
    }
}
