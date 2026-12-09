//! What the host's threads share: every parameter's value (atomics: the host, the window and the audio thread all
//! read and write them without locks), the parts of a song that are not parameters (the sequencer's steps, a drum
//! pattern), the window's picture of the engine, and the window's taps. The audio thread only ever `try_lock`s.

use crate::params::{table, P};
use slimehedron_core::band::{Grid, NGRID};
use slimehedron_core::studio::seq::Step;
use slimehedron_core::studio::{Settings, View};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

/// The song's parts that are not parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct Extra {
    pub a: [Step; 8],
    pub b: [Step; 8],
    pub pat: [u16; 8],
    /// the step grid (its on/off is the "my drum grid" parameter)
    pub grid: Grid,
}
impl Extra {
    pub fn from(s: &Settings) -> Extra {
        Extra { a: s.seq.a, b: s.seq.b, pat: s.pat, grid: s.grid.clone() }
    }
    pub fn apply_to(&self, s: &mut Settings) {
        s.seq.a = self.a;
        s.seq.b = self.b;
        s.pat = self.pat;
        let on = s.grid.on;
        s.grid = self.grid.clone();
        s.grid.on = on;
    }
}

/// What the window asks the engine to do.
#[derive(Debug, Clone, Copy)]
pub enum Cmd {
    Tap(f64, f64),
    Clear,
    /// play a note now, as a hand (a key on the window's keyboard)
    Note(u8),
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
        o
    }
    pub fn load(&self, text: &str) -> bool {
        let mut lines = text.lines();
        if !lines.next().map_or(false, |h| h.starts_with("slimehedron")) {
            return false;
        }
        let mut e = self.extra.lock().map(|e| e.clone()).unwrap_or_else(|e| e.into_inner().clone());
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
        self.extra_gen.fetch_add(1, Ordering::Release);
        self.gen.fetch_add(1, Ordering::Release);
        true
    }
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
