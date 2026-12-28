//! THE TANK SINGS (ADR 0022): the ear that turns bounces into a line. The web app's `SING`, `singCost`, `singOct`.
//! Every wall keeps its own note. A bounce may lean a few degrees toward whichever wall in reach sings best next, it
//! rings that wall's note in the octave nearest the line, and a note that fits the line is louder than one that does not.

use crate::music::chord::home_chord;
use crate::music::scales::Scale;

/// The most a bounce ever turns off its mirror angle (radians, 12 degrees), and the angles tried, as shares of it.
pub const LEAN: f64 = 0.21;
pub const ANGLES: [f64; 7] = [0.0, -0.33, 0.33, -0.66, 0.66, -1.0, 1.0];
const MEM: usize = 40;

#[derive(Debug, Clone, Copy)]
pub struct Note { pub t: f64, pub c: f64, pub run: u32 }

#[derive(Debug, Clone)]
pub struct Sing {
    /// Off = plain mirror bounces and luck's loudness (tests compare the two).
    pub on: bool,
    /// The last note of any level, and the last one that sang out: the ear follows that one.
    pub last: Option<Note>,
    pub loud: Option<Note>,
    /// The chord sounding now and the one after the bar line.
    now: Chord,
    next: Chord,
    /// A bar line still ahead (the conductor plans before the tank gets there): when, its beats, its chords.
    pend: Option<(f64, f64, Chord, Chord)>,
    /// A scale whose narrow steps are its colour: they rub half as much.
    drone: bool,
    /// What sang out lately: (beat, cents), a ring. A hook pulls a little two bars later.
    mem: [(f64, f64); MEM],
    mem_n: usize,
    /// This bar: how many came before it, the beats before it, its own beats (quarters), and when it began.
    bars: f64,
    beats0: f64,
    beats: f64,
    bar_t: f64,
    /// For tests: how many bounces leaned, and the widest.
    pub leans: u64,
    pub widest: f64,
}

/// A chord as pitch classes in cents. `deg` = the scale step it stands on (a new scale works it out again); a chart's
/// chord has none, its tones are what they are.
#[derive(Debug, Clone, Copy)]
pub struct Chord { c: [f64; 5], n: usize, deg: Option<i32> }
impl Chord {
    pub fn of(sc: &Scale, deg: i32) -> Self { let mut c = [0.0; 5]; let n = tones(sc, deg, &mut c); Chord { c, n, deg: Some(deg) } }
    pub fn exact(c: [f64; 5], n: usize) -> Self { Chord { c, n, deg: None } }
    fn has(&self, c: f64) -> bool { self.n == 0 || self.c[..self.n].iter().any(|&x| fold(x - c) < 25.0) }
}

/// The scales whose narrow steps are the colour, not a clash (the web's `harm: 'drone'`), and the whole tunings.
fn narrow(sc: &Scale) -> bool {
    sc.cents.len() > 12 || ["hirajoshi", "inSen", "iwato", "bhairav", "maqamBayati", "maqamSaba", "slendro", "pelog", "overtone"].contains(&sc.id)
}

/// The chord over scale step `root`, as pitch classes: what the band voices (stacked thirds; a whole tuning keeps its
/// home chord, and elsewhere the root and its fifth).
pub fn tones(sc: &Scale, root: i32, out: &mut [f64; 5]) -> usize {
    let n = sc.cents.len() as i32;
    let at = |d: i32| sc.cents[d.rem_euclid(n) as usize] as f64;
    if n > 12 {
        if root.rem_euclid(n) == 0 {
            let mut h = [0usize; 3];
            let k = home_chord(sc.cents, &mut h);
            for i in 0..k { out[i] = at(h[i] as i32); }
            return k;
        }
        out[0] = at(root);
        out[1] = at(root + fifth(sc));
        return 2;
    }
    for (i, d) in [0, 2, 4].iter().enumerate() { out[i] = at(root + d); }
    3
}

fn fifth(sc: &Scale) -> i32 {
    let (mut b, mut bd) = (0, 1e9);
    for (i, &c) in sc.cents.iter().enumerate() { let d = (c as f64 - 700.0).abs(); if d < bd { bd = d; b = i as i32; } }
    b
}

/// The scale steps that make a chord over any note of the scale (the web's `melThirds`).
pub fn thirds(sc: &Scale) -> (i32, i32) {
    if sc.cents.len() <= 12 { return (2, 4); }
    let f = fifth(sc);
    let mut h = [0usize; 3];
    let k = home_chord(sc.cents, &mut h);
    let t = h[..k].iter().map(|&x| x as i32).find(|&x| x != 0 && x != f).unwrap_or(f);
    (t, f)
}

/// The move that is left once the octave is free, 0..600 cents.
fn fold(d: f64) -> f64 { let d = d.rem_euclid(1200.0); d.min(1200.0 - d) }

/// How far apart two notes in a row feel: a step is free, a repeat is dull, a jump costs more the wider it is.
fn mv(d: f64) -> f64 { let d = fold(d); if d < 20.0 { 1.3 } else if d <= 250.0 { 0.0 } else if d <= 450.0 { 0.2 } else { 0.55 } }

/// Two notes together a semitone or a tritone apart.
fn rub(d: f64, drone: bool) -> f64 {
    let d = fold(d);
    if (d > 40.0 && d <= 130.0) || d >= 560.0 { if drone { 0.75 } else { 1.5 } } else { 0.0 }
}

impl Default for Sing { fn default() -> Self { Sing::new() } }

impl Sing {
    pub fn new() -> Self {
        Sing { on: true, last: None, loud: None, now: Chord::exact([0.0; 5], 0), next: Chord::exact([0.0; 5], 0), pend: None, drone: false, mem: [(-1e9, 0.0); MEM], mem_n: 0, bars: 0.0, beats0: 0.0, beats: 4.0, bar_t: 0.0, leans: 0, widest: 0.0 }
    }
    pub fn set_chord(&mut self, sc: &Scale, now: i32, next: i32) {
        self.now = Chord::of(sc, now);
        self.next = Chord::of(sc, next);
        self.drone = narrow(sc);
    }
    /// Another scale: the same chords on it. Nothing else a control does may touch what the next chord is.
    pub fn retune(&mut self, sc: &Scale) {
        self.drone = narrow(sc);
        let f = |c: &mut Chord| if let Some(d) = c.deg { *c = Chord::of(sc, d); };
        f(&mut self.now);
        f(&mut self.next);
        if let Some(p) = &mut self.pend { f(&mut p.2); f(&mut p.3); }
    }
    pub fn on_bar(&mut self, at: f64) { self.bars += 1.0; self.beats0 += self.beats; self.bar_t = at; }
    /// A bar line that is still ahead, at `at` ms: `beats` quarters long, over `now`, then `next`.
    pub fn bar_ahead(&mut self, at: f64, beats: f64, now: Chord, next: Chord) {
        self.advance(f64::INFINITY);
        self.pend = Some((at, beats, now, next));
    }
    /// The tank's clock reached `t`: the bar line it passed is now.
    pub fn advance(&mut self, t: f64) {
        if let Some((at, beats, now, next)) = self.pend {
            if t >= at - 1e-6 { self.on_bar(at); self.beats = beats; self.now = now; self.next = next; self.pend = None; }
        }
    }
    /// The last half of every fourth bar, where the tune breathes.
    pub fn breath(&self, t: f64, bpm: f64) -> bool { self.bars.rem_euclid(4.0) == 3.0 && self.beat(t, bpm).1 >= self.beats / 2.0 }
    /// The beat since the start, and since the bar line.
    pub fn beat(&self, t: f64, bpm: f64) -> (f64, f64) {
        let b = (t - self.bar_t) * bpm / 60000.0;
        (self.beats0 + b, b)
    }

    /// How badly a note at `c` cents sounding at `t` would sit in the line. `around` = the notes the other balls are
    /// about to ring: (when, cents).
    pub fn cost(&self, c: f64, t: f64, bpm: f64, around: &[(f64, f64)]) -> f64 {
        let (mut p, mut mine) = (self.last.map(|l| (l.t, l.c)), true);
        let mut q: Option<(f64, f64)> = None;
        let mut cost = 0.0;
        for &(ot, oc) in around {
            if ot <= t { if p.map_or(true, |x| ot > x.0) { p = Some((ot, oc)); mine = false; } }
            else if q.map_or(true, |x| ot < x.0) { q = Some((ot, oc)); }
            if (ot - t).abs() < 250.0 { cost += rub(oc - c, self.drone); }
        }
        if let Some((pt, pc)) = p {
            if mine && t - pt < 250.0 { cost += rub(pc - c, self.drone); }
            let w = if t - pt > 2500.0 { 0.4 } else { 1.0 };
            match self.loud {
                Some(l) if mine && l.t != pt => cost += (mv(c - pc) * 0.4 + mv(c - l.c) * 0.8) * w,
                _ => cost += mv(c - pc) * w,
            }
        }
        if let Some((_, qc)) = q { cost += mv(qc - c) * 0.5; }
        let (abs, at) = self.beat(t, bpm);
        let past = at >= self.beats - 1e-6;
        let at = if past { at - self.beats } else { at };
        if !(if past { &self.next } else { &self.now }).has(c) {
            // outside the chord: wrong on the bar's strong beats, fine in passing between them
            let k = at.round();
            let on = (at - k).abs() < 0.13;
            let step = p.map_or(false, |x| { let d = fold(c - x.1); d <= 250.0 && d > 20.0 });
            cost += if on { if k.rem_euclid(2.0) < 0.5 { 1.15 } else { 0.8 } } else if step { 0.15 } else { 0.45 };
        }
        let back = abs - 2.0 * self.beats;
        if self.mem.iter().any(|&(b, x)| (b - back).abs() < 0.2 && fold(x - c) < 60.0) { cost -= 0.35; }
        cost
    }

    /// The wall's own note in the octave nearest the line, inside the range the walls span. `r` = two random numbers.
    pub fn octave(&self, c: f64, t: f64, octs: i32, pane: bool, r: [f64; 2]) -> f64 {
        let p = match self.loud.or(self.last) { Some(p) if t - p.t <= 6000.0 => p, _ => return c };
        let span = 1200.0 * octs as f64;
        let top = span + if pane { 600.0 } else { 0.0 };
        if pane && c >= span && r[0] < 0.3 { return c; } // now and then the front glass keeps its high sparkle
        let dull = if p.run > 0 { 3000.0 } else if r[1] < 0.4 { 1500.0 } else { 0.0 };
        let (mut best, mut bv) = (c, 1e9);
        for o in -2..=2 {
            let q = c + 1200.0 * o as f64;
            if q < -20.0 || q > top { continue; }
            let v = (q - p.c).abs() + (q - span * 0.5).abs() * 0.25 + if (q - p.c).abs() < 20.0 { dull } else { 0.0 };
            if v < bv { bv = v; best = q; }
        }
        best
    }

    /// A note sounded.
    pub fn heard(&mut self, c: f64, t: f64, bpm: f64, sang: bool) {
        let run = match self.last { Some(l) if (l.c - c).abs() < 20.0 => l.run + 1, _ => 0 };
        let n = Note { t, c, run };
        self.last = Some(n);
        if sang || self.loud.map_or(true, |l| t - l.t > 4000.0) {
            self.loud = Some(n);
            self.mem[self.mem_n % MEM] = (self.beat(t, bpm).0, c);
            self.mem_n += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::scales::SCALES;
    fn major() -> &'static Scale { SCALES.iter().find(|s| s.id == "major").unwrap() }

    /// A bar line planned ahead is the bar's own moment, whatever the tempo, and the chord turns there, not before.
    #[test]
    fn a_bar_planned_ahead_lands_on_its_own_line() {
        let sc = major();
        for (bpm, beats) in [(80.0, 4.0), (140.0, 4.0), (174.0, 3.0), (100.0, 8.0)] {
            let mut s = Sing::new();
            s.set_chord(sc, 0, 4);
            let bar = beats * 60000.0 / bpm;
            for k in 0..6 {
                let at = k as f64 * bar;
                s.bar_ahead(at, beats, Chord::of(sc, if k % 2 == 0 { 0 } else { 4 }), Chord::of(sc, if k % 2 == 0 { 4 } else { 0 }));
                if k > 0 { s.advance(at - 1.0); assert!((s.beat(at, bpm).1 - beats).abs() < 1e-6, "the bar turned early"); }
                s.advance(at + 16.0);
                assert!(s.beat(at, bpm).1.abs() < 1e-6 && (s.beat(at, bpm).0 - k as f64 * beats - 4.0).abs() < 1e-6, "{bpm}: {:?}", s.beat(at, bpm));
                // beat 3 of the bar (a strong one): E fits C and not G; past the line, the other way round
                let (own, off) = if k % 2 == 0 { (400.0, 1100.0) } else { (1100.0, 400.0) };
                let on = at + 2.0 * 60000.0 / bpm;
                assert!(s.cost(off, on, bpm, &[]) - s.cost(own, on, bpm, &[]) > 1.1);
                assert!(s.cost(own, at + bar, bpm, &[]) - s.cost(off, at + bar, bpm, &[]) > 1.1);
            }
        }
    }
    /// A new scale keeps both chords; a chart's chord keeps its own tones.
    #[test]
    fn a_new_scale_keeps_the_next_chord() {
        let (sc, mi) = (major(), SCALES.iter().find(|s| s.id == "minor").unwrap());
        let mut s = Sing::new();
        s.set_chord(sc, 0, 4);
        s.retune(mi);
        assert!(s.now.has(300.0) && !s.now.has(400.0) && s.next.has(1000.0) && !s.next.has(300.0));
        s.now = Chord::exact([0.0, 400.0, 700.0, 1000.0, 0.0], 4);
        s.retune(sc);
        assert!(s.now.has(1000.0));
    }
}
