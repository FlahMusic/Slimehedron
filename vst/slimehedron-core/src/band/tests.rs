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

fn bars_of(b: &mut Band, n: usize) -> Vec<DHit> {
    let major = by_id("major").unwrap();
    let mut o = BandBar::default();
    let mut v = vec![];
    for _ in 0..n {
        b.next_bar(major, &mut o);
        v.extend_from_slice(o.drums());
    }
    v
}

#[test]
fn the_feels_move_the_offbeats_and_the_accents() {
    let mean_off = |g: u8| {
        let mut b = Band::new(0, 9);
        b.groove = g;
        let d = bars_of(&mut b, 16);
        let odd: Vec<f64> = d.iter().filter(|h| h.step % 2 == 1 && h.kind == 0).map(|h| h.nudge).collect();
        odd.iter().sum::<f64>() / odd.len().max(1) as f64
    };
    let (human, straight, swing, shuffle, late, early) = (mean_off(0), mean_off(1), mean_off(2), mean_off(3), mean_off(5), mean_off(6));
    assert!(swing > human + 5.0 && shuffle > swing + 5.0, "human {} swing {} shuffle {}", human, swing, shuffle);
    assert!(straight < human, "straight {} human {}", straight, human);
    assert!(late > 3.0 && early < -3.0, "late {} early {}", late, early);
    // backbeat: the snare on 2 and 4 much louder than on the human feel
    let snare = |g: u8| {
        let mut b = Band::new(0, 9);
        b.groove = g;
        let d = bars_of(&mut b, 16);
        let v: Vec<f64> = d.iter().filter(|h| h.note == 38 && (h.step == 4 || h.step == 12) && h.kind == 0).map(|h| h.amp).collect();
        v.iter().sum::<f64>() / v.len().max(1) as f64
    };
    assert!(snare(4) > snare(0) * 1.3, "backbeat {} human {}", snare(4), snare(0));
}

#[test]
fn the_pad_thins_fills_and_turns_up() {
    let count = |x: f64, y: f64| {
        let mut b = Band::new(1, 5);
        b.pad_x = x;
        b.pad_y = y;
        let d = bars_of(&mut b, 16);
        (d.len(), d.iter().map(|h| h.amp).sum::<f64>() / d.len().max(1) as f64)
    };
    let (mid, vmid) = count(0.5, 0.5);
    let (simple, _) = count(0.0, 0.5);
    let (busy, _) = count(1.0, 0.5);
    let (_, loud) = count(0.5, 1.0);
    let (_, soft) = count(0.5, 0.0);
    assert!(simple < mid * 3 / 4 && busy > mid, "simple {} mid {} busy {}", simple, mid, busy);
    assert!(loud > vmid * 1.2 && soft < vmid * 0.8, "soft {} mid {} loud {}", soft, vmid, loud);
}

#[test]
fn the_step_grid_plays_what_was_entered_with_the_drummers_feel() {
    let major = by_id("major").unwrap();
    // from the rhythm: the same drums as the rhythm itself (fills and ghosts aside, which both have)
    let g = Grid::from_kit(0);
    assert_eq!(g.bars, 4, "pop's pattern differs across its 4 bars");
    assert_eq!(Grid::from_kit(2).bars, 1, "disco repeats every bar");
    let mut a = Band::new(0, 3);
    let mut b = Band::new(0, 3);
    b.grid = g;
    b.grid.on = true;
    let (mut oa, mut ob) = (BandBar::default(), BandBar::default());
    for _ in 0..3 {
        a.next_bar(major, &mut oa);
        b.next_bar(major, &mut ob);
        let keys = |o: &BandBar| { let mut v: Vec<(u8, u8)> = o.drums().iter().filter(|d| d.kind == 0).map(|d| (d.step, d.note)).collect(); v.sort(); v };
        assert_eq!(keys(&oa), keys(&ob), "the grid from the rhythm plays the rhythm");
    }
    // a crash on the 1, a low tom on the & of 4, at half loudness; a kick that plays one time in four
    let mut b = Band::new(0, 9);
    b.grid.on = true;
    b.grid.bars = 1;
    for bar in 0..4 { b.grid.steps[6] |= 1 << (16 * bar); b.grid.steps[8] |= 1 << (16 * bar + 14); b.grid.steps[0] |= 1 << (16 * bar + 4); }
    for i in 0..64 { b.grid.vel[8][i] = 50; b.grid.prob[0][i] = 25; }
    let (mut crash, mut tom, mut kick, mut tom_amp) = (0, 0, 0, 0.0);
    for _ in 0..40 {
        b.next_bar(major, &mut ob);
        for d in ob.drums() {
            if d.note == 49 && d.step == 0 { crash += 1; }
            if d.note == 45 && d.step == 14 && d.kind == 0 { tom += 1; tom_amp += d.amp; }
            if d.note == 36 && d.step == 4 { kick += 1; }
        }
    }
    assert_eq!(crash, 40);
    assert!(tom >= 34, "{} toms (some bars end in a fill)", tom);
    assert!(tom_amp / (tom as f64) < 0.75, "the tom's half loudness: {}", tom_amp / tom as f64);
    assert!((4..=18).contains(&kick), "a kick at 25 % chance played {} times in 40", kick);
}
