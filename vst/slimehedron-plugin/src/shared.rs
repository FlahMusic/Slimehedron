//! What the host's threads share: every parameter's value (atomics: the host, the window and the audio thread all
//! read and write them without locks), the parts of a song that are not parameters (the sequencer's steps, a drum
//! pattern), the window's picture of the engine, and the window's taps. The audio thread only ever `try_lock`s.

use crate::params::{table, P};
use slimehedron_core::band::{Grid, NGRID};
use slimehedron_core::studio::ring::{Rings, NSRC};
use slimehedron_core::studio::seq::Step;
use slimehedron_core::studio::{Settings, View};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use slimehedron_core::tank::drawn::Drawing;
use std::sync::{Arc, Mutex};

/// The song's parts that are not parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct Extra {
    pub a: [Step; 8],
    pub b: [Step; 8],
    pub pat: [u16; 8],
    /// the step grid (its on/off is the "my drum grid" parameter)
    pub grid: Grid,
    /// what a person drew (ADR 0023)
    pub drawing: Option<Arc<Drawing>>,
    /// the sources dragged onto knobs
    pub rings: Rings,
}
impl Extra {
    pub fn from(s: &Settings) -> Extra {
        Extra { a: s.seq.a, b: s.seq.b, pat: s.pat, grid: s.grid.clone(), drawing: s.drawing.clone(), rings: s.rings }
    }
    pub fn apply_to(&self, s: &mut Settings) {
        s.seq.a = self.a;
        s.seq.b = self.b;
        s.pat = self.pat;
        let on = s.grid.on;
        s.grid = self.grid.clone();
        s.grid.on = on;
        s.drawing = self.drawing.clone();
        s.rings = self.rings;
    }
}

/// What the window asks the engine to do.
#[derive(Debug, Clone, Copy)]
pub enum Cmd {
    Tap(f64, f64),
    Clear,
    /// a key on the window's keyboard goes down, or comes up
    Note(u8),
    NoteOff(u8),
    /// a stroke across the walls, from one point to the next (tank pixels)
    Strum(f64, f64, f64, f64),
    /// a flick: spin momentum, radians a tick
    Flick(f64),
    /// hold to loop: a seed here (or away, if one is here)
    Seed(f64, f64),
}

pub struct Shared {
    vals: Vec<AtomicU64>,
    /// bumped by the main thread (a host's flush, a load, the window) when values changed
    pub gen: AtomicU64,
    /// params the window changed, for the audio thread to report to the host (bits by table index)
    pub to_host: Vec<AtomicBool>,
    pub extra: Mutex<Extra>,
    pub extra_gen: AtomicU64,
    pub view: Mutex<View>,
    pub cmds: Mutex<Vec<Cmd>>,
    /// the page has loaded and is asking for the engine's picture (how many times: a test reads it)
    pub page_polls: AtomicU64,
    /// every drawing something may still hold: the audio thread only ever lets go of a copy, so the memory (megabytes of
    /// ring) is freed here, never in the middle of a block
    drawings: Mutex<Vec<Arc<Drawing>>>,
    /// bumped when the drawing changes: the page reads /draw again
    pub draw_gen: AtomicU64,
    /// what was just played, for the MIDI a person drags out
    pub take: Mutex<crate::take::Take>,
    /// the plugin's window (0: none), for a drag to start from
    pub hwnd: std::sync::atomic::AtomicIsize,
}

impl Shared {
    pub fn new() -> Shared {
        let s = Settings::default();
        Shared {
            vals: table().iter().map(|p| AtomicU64::new((p.get)(&s).to_bits())).collect(),
            gen: AtomicU64::new(1),
            to_host: table().iter().map(|_| AtomicBool::new(false)).collect(),
            extra: Mutex::new(Extra::from(&s)),
            extra_gen: AtomicU64::new(1),
            view: Mutex::new(View::default()),
            cmds: Mutex::new(Vec::with_capacity(64)),
            page_polls: AtomicU64::new(0),
            drawings: Mutex::new(Vec::new()),
            draw_gen: AtomicU64::new(1),
            take: Mutex::new(crate::take::Take::default()),
            hwnd: std::sync::atomic::AtomicIsize::new(0),
        }
    }
    pub fn get(&self, i: usize) -> f64 {
        f64::from_bits(self.vals[i].load(Ordering::Relaxed))
    }
    pub fn set(&self, i: usize, v: f64) {
        let p: &P = &table()[i];
        let v = if v.is_finite() { v.clamp(p.min, p.max) } else { p.def };
        self.vals[i].store(v.to_bits(), Ordering::Relaxed);
    }
    /// a change from the main thread (the window, a load): the audio thread picks it up next block
    pub fn set_from_ui(&self, i: usize, v: f64) {
        self.set(i, v);
        self.to_host[i].store(true, Ordering::Relaxed);
        self.gen.fetch_add(1, Ordering::Release);
    }

    /// A drawing from the window or a song (the main thread). None: it was no drawing.
    pub fn take_drawing(&self, text: &str) -> Option<Arc<Drawing>> {
        let d = Arc::new(Drawing::parse(text)?);
        if let Ok(mut k) = self.drawings.lock() {
            k.retain(|q| Arc::strong_count(q) > 1);
            k.push(d.clone());
        }
        Some(d)
    }

    /// The song as text: one parameter a line, then the steps and the pattern. Old songs load (missing lines keep
    /// their defaults; unknown ones are skipped), and nothing in a file can push a value out of its range.
    pub fn save(&self) -> String {
        let mut o = String::from("slimehedron 1\n");
        for (i, p) in table().iter().enumerate() {
            o.push_str(&format!("p {} {}\n", p.id, self.get(i)));
        }
        let e = self.extra.lock().map(|e| e.clone()).unwrap_or_else(|e| e.into_inner().clone());
        for (row, steps) in [("a", &e.a), ("b", &e.b)] {
            for (k, s) in steps.iter().enumerate() {
                o.push_str(&format!("seq{} {} {} {} {} {}\n", row, k, s.on as u8, s.deg, s.vel, s.dr));
            }
        }
        for (l, bits) in e.pat.iter().enumerate() {
            o.push_str(&format!("pat {} {}\n", l, bits));
        }
        o.push_str(&format!("gridbars {}\n", e.grid.bars));
        for gi in 0..NGRID {
            o.push_str(&format!("grid {} {}\n", gi, e.grid.steps[gi]));
            for i in 0..64 {
                if e.grid.vel[gi][i] != 100 {
                    o.push_str(&format!("gridvel {} {} {}\n", gi, i, e.grid.vel[gi][i]));
                }
                if e.grid.prob[gi][i] != 100 {
                    o.push_str(&format!("gridprob {} {} {}\n", gi, i, e.grid.prob[gi][i]));
                }
            }
        }
        for (k, id) in crate::params::RING_KNOBS.iter().enumerate() {
            for q in 0..NSRC {
                if e.rings.get(k, q) != 0.0 { o.push_str(&format!("ring {} {} {}\n", id, q, e.rings.get(k, q))); }
            }
        }
        if let Some(d) = &e.drawing {
            o.push_str(&format!("draw {}\n", d.text));
        }
        o
    }
    pub fn load(&self, text: &str) -> bool {
        let mut lines = text.lines();
        if !lines.next().map_or(false, |h| h.starts_with("slimehedron")) {
            return false;
        }
        let mut e = self.extra.lock().map(|e| e.clone()).unwrap_or_else(|e| e.into_inner().clone());
        e.drawing = None;
        e.rings = Rings::default();
        // every parameter back to its default first: a song saved before a parameter existed opens as it sounded
        for (i, p) in table().iter().enumerate() {
            self.set(i, p.def);
        }
        for line in lines.take(4096) {
            let w: Vec<&str> = line.split_whitespace().collect();
            match w.as_slice() {
                ["p", id, v] => {
                    if let (Ok(id), Ok(v)) = (id.parse::<u32>(), v.parse::<f64>()) {
                        if let Some((i, _)) = crate::params::by_id(id) {
                            self.set(i, v);
                        }
                    }
                }
                [row @ ("seqa" | "seqb"), k, on, deg, vel, dr] => {
                    if let (Ok(k), Ok(on), Ok(deg), Ok(vel), Ok(dr)) = (k.parse::<usize>(), on.parse::<u8>(), deg.parse::<i32>(), vel.parse::<f64>(), dr.parse::<u8>()) {
                        if k < 8 && vel.is_finite() {
                            let st = Step { on: on != 0, deg: deg.clamp(0, 14), vel: vel.clamp(0.0, 1.0), dr: dr % 8 };
                            if *row == "seqa" {
                                e.a[k] = st;
                            } else {
                                e.b[k] = st;
                            }
                        }
                    }
                }
                ["pat", l, bits] => {
                    if let (Ok(l), Ok(bits)) = (l.parse::<usize>(), bits.parse::<u16>()) {
                        if l < 8 {
                            e.pat[l] = bits;
                        }
                    }
                }
                ["draw", t] => {
                    if let Some(d) = self.take_drawing(t) {
                        e.drawing = Some(d);
                    }
                }
                ["ring", id, q, v] => { ring_line(&mut e.rings, id, q, v); }
                [kind @ ("grid" | "gridvel" | "gridprob" | "gridbars"), rest @ ..] => {
                    let line = format!("{} {}", kind, rest.join(" "));
                    grid_line(&mut e.grid, &line);
                }
                _ => {}
            }
        }
        if let Ok(mut g) = self.extra.lock() {
            *g = e;
        }
        self.draw_gen.fetch_add(1, Ordering::Release);
        self.extra_gen.fetch_add(1, Ordering::Release);
        self.gen.fetch_add(1, Ordering::Release);
        true
    }
}

/// one ring: `ring <parameter id> <source 0..3> <depth -1..1>` (0 takes it off). True if it was one.
pub fn ring_line(r: &mut Rings, id: &str, q: &str, v: &str) -> bool {
    let (Ok(id), Ok(q), Ok(v)) = (id.parse::<u32>(), q.parse::<usize>(), v.parse::<f32>()) else { return false };
    let Some(k) = crate::params::RING_KNOBS.iter().position(|x| *x == id) else { return false };
    if q >= NSRC || !v.is_finite() { return false; }
    r.set(k, q, v);
    true
}

/// one grid edit (the song file's lines and the window's commands share them): `grid <row> <64-bit steps>`,
/// `gridvel <row> <step> <percent>`, `gridprob <row> <step> <percent>`, `gridbars <1|2|4>`. True if it was one.
pub fn grid_line(g: &mut Grid, line: &str) -> bool {
    let w: Vec<&str> = line.split_whitespace().collect();
    match w.as_slice() {
        ["grid", r, bits] => {
            if let (Ok(r), Ok(bits)) = (r.parse::<usize>(), bits.parse::<u64>()) {
                if r < NGRID {
                    g.steps[r] = bits;
                    return true;
                }
            }
        }
        [k @ ("gridvel" | "gridprob"), r, i, v] => {
            if let (Ok(r), Ok(i), Ok(v)) = (r.parse::<usize>(), i.parse::<usize>(), v.parse::<u8>()) {
                if r < NGRID && i < 64 {
                    let v = v.clamp(1, 100);
                    if *k == "gridvel" {
                        g.vel[r][i] = v;
                    } else {
                        g.prob[r][i] = v;
                    }
                    return true;
                }
            }
        }
        ["gridbars", l] => {
            if let Ok(l) = l.parse::<u8>() {
                if l == 1 || l == 2 || l == 4 {
                    g.bars = l;
                    return true;
                }
            }
        }
        _ => {}
    }
    false
}

impl Default for Shared {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slimehedron_core::studio::{Studio, Transport};

    fn golden(k: usize) -> &'static str {
        include_str!("../../slimehedron-core/src/tank/drawn_golden.txt").split("\n\n").nth(k).unwrap().trim().lines().nth(1).unwrap()
    }

    #[test]
    fn a_drawing_is_kept_with_the_song() {
        let sh = Shared::new();
        crate::gui::command(&sh, "draw not/a/drawing");
        assert!(sh.extra.lock().unwrap().drawing.is_none());
        crate::gui::command(&sh, &format!("draw {}", golden(0)));
        crate::gui::command(&sh, "p 84 1");
        let song = sh.save();
        let two = Shared::new();
        assert!(two.load(&song));
        assert_eq!(two.extra.lock().unwrap().drawing.as_ref().unwrap().text, golden(0));
        assert_eq!(two.get(crate::params::by_id(84).unwrap().0), 1.0);
        // an old song has none, and takes this one's away
        let old: String = song.lines().filter(|l| !l.starts_with("draw ")).map(|l| format!("{l}\n")).collect();
        assert!(two.load(&old));
        assert!(two.extra.lock().unwrap().drawing.is_none());
        // what nothing holds any more is freed when the next one comes
        for k in 0..6 { crate::gui::command(&sh, &format!("draw {}", golden(k % 2))); }
        assert!(sh.drawings.lock().unwrap().len() <= 2, "{} kept", sh.drawings.lock().unwrap().len());
    }

    #[test]
    fn the_rings_are_kept_with_the_song() {
        let sh = Shared::new();
        for l in ["ring 28 0 0.4", "ring 51 3 -0.25", "ring 28 9 1", "ring 2 0 1", "ring 28 1 nan", "ring 25 1 7"] { crate::gui::command(&sh, l); }
        crate::gui::command(&sh, "p 87 4");
        let song = sh.save();
        assert_eq!(song.lines().filter(|l| l.starts_with("ring ")).collect::<Vec<_>>(), ["ring 25 1 1", "ring 28 0 0.4", "ring 51 3 -0.25"]);
        assert!(crate::gui::params_json(&sh).contains("\"rings\":[[25,1,1.0000],[28,0,0.4000],[51,3,-0.2500]]"));
        let two = Shared::new();
        assert!(two.load(&song));
        assert_eq!(two.save(), song);
        // each knob's id is the parameter the engine's knob is
        let names: Vec<&str> = crate::params::RING_KNOBS.iter().map(|id| crate::params::by_id(*id).unwrap().1.name).collect();
        assert_eq!(names, ["sub bass", "attack", "decay", "sustain", "release", "cutoff", "resonance", "env to cutoff", "volume", "echo", "warmth", "beat speed"]);
        // an old song has none and takes these off; a ring dragged to nothing is gone
        let old: String = song.lines().filter(|l| !l.starts_with("ring ")).map(|l| format!("{l}\n")).collect();
        assert!(two.load(&old) && !two.save().contains("\nring "));
        crate::gui::command(&sh, "ring 28 0 0");
        assert!(!sh.save().contains("ring 28"));
    }

    /// The whole engine: the drawing is the tank, sounds unlike the plain wave, keeps its own notes, and stays through a burst.
    #[test]
    fn the_studio_plays_a_drawing() {
        let sh = Shared::new();
        let run = |draw: bool, own: bool, secs: f64| {
            let mut st = Studio::new(48000.0, 5);
            if draw {
                st.s.drawing = sh.take_drawing(golden(0));
                st.s.draw_on = true;
                st.s.draw_own = own;
                st.changed();
            }
            let (mut l, mut r, mut out, mut beat) = (vec![0f32; 512], vec![0f32; 512], vec![], 0.0);
            let (mut sum, mut peak) = (0.0f64, 0.0f32);
            for _ in 0..(secs * 48000.0 / 512.0) as usize {
                out.clear();
                st.process(&Transport { playing: true, bpm: 160.0, beat, tsig_num: 4, tsig_den: 4, bar_beat: f64::NAN, bar_no: 0 }, &[], &mut l, &mut r, &mut out);
                beat += 512.0 / 48000.0 * 160.0 / 60.0;
                for x in l.iter() { assert!(x.is_finite()); sum += (*x as f64).powi(2); peak = peak.max(x.abs()); }
            }
            let mut v = View::default();
            st.view(&mut v);
            (st.scale().id, v.imp, v.walls.len(), (sum / (secs * 48000.0)).sqrt(), peak)
        };
        let n = sh.take_drawing(golden(0)).unwrap().px.len();
        let (plain, drawn, own) = (run(false, false, 20.0), run(true, false, 20.0), run(true, true, 20.0));
        assert_eq!((drawn.0, drawn.1, drawn.2), ("major", 5, n));
        assert_eq!(own.0, "doodle");
        let db = 20.0 * (drawn.3 / plain.3).log10();
        assert!(db.abs() < 3.0 && drawn.4 < 1.0, "the drawing is {db:.1} dB off the plain tank, peak {}", drawn.4);
        let long = run(true, false, 150.0); // 100 bars: past the burst
        assert_eq!((long.1, long.2), (5, n), "a burst took the drawing");
    }
}
