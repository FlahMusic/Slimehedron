//! The studio sequencer (index.html: SEQ, seqAdvance, seqTick, seqPlay; spec _docs/specs/2026-11-07-studio-sequencer):
//! Korg SQ-1 ease, two rows of 8 steps, a knob per step, rows played as A, A then B (16), or A and B on alternate passes;
//! forward / reverse / bounce / random; Studio One's movement in four macros: chance, humanize, wander, repeat. A pitch is
//! a SCALE DEGREE (0..14, 7 = the key note), so a key move or a scale change carries the pattern with it.

use super::voices::Piece;
use crate::music::scales::Scale;
use crate::rng::Rng;

pub const DEG_MAX: i32 = 14;
pub const ROOT: i32 = 7;
pub const DRUMS: [Piece; 8] = [Piece::K, Piece::S, Piece::R, Piece::H, Piece::O, Piece::Lt, Piece::Ht, Piece::Cl];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    pub on: bool,
    pub deg: i32,
    pub vel: f64,
    /// the drum it plays when the target is drums (an index into DRUMS)
    pub dr: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rows {
    A,
    AB,
    Alt,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Fwd,
    Rev,
    Bounce,
    Random,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Macros {
    pub chance: f64,
    pub human: f64,
    pub wander: f64,
    pub repeat: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Seq {
    pub on: bool,
    pub rows: Rows,
    pub dir: Dir,
    /// 16ths a step
    pub rate: u32,
    pub drums: bool,
    pub arp: bool,
    pub mac: Macros,
    pub a: [Step; 8],
    pub b: [Step; 8],
    i: Option<i32>,
    pass: u32,
    sign: i32,
    last: i32,
    n: u32,
    arpk: u32,
    /// the step lit now: row*8 + k (row 0 A, 1 B), -1 none
    pub lit: i32,
}

fn row(degs: [i32; 8], ons: [bool; 8]) -> [Step; 8] {
    let dr = [0u8, 3, 1, 3, 0, 3, 1, 4];
    let mut out = [Step { on: false, deg: 7, vel: 0.8, dr: 0 }; 8];
    for i in 0..8 {
        out[i] = Step { on: ons[i], deg: degs[i], vel: 0.8, dr: dr[i] };
    }
    out
}

impl Default for Seq {
    /// a pattern ready to play (A: a little tune up and back; B: its answer)
    fn default() -> Self {
        Seq {
            on: false,
            rows: Rows::A,
            dir: Dir::Fwd,
            rate: 2,
            drums: false,
            arp: false,
            mac: Macros { chance: 0.0, human: 0.0, wander: 0.0, repeat: 0.0 },
            a: row([7, 9, 11, 9, 12, 11, 9, 7], [true; 8]),
            b: row([11, 12, 14, 12, 11, 9, 8, 7], [true, false, true, true, true, false, true, true]),
            i: None,
            pass: 0,
            sign: 1,
            last: -1,
            n: 0,
            arpk: 0,
            lit: -1,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum What {
    Note(i32),
    Drum(Piece),
}

#[derive(Debug, Clone, Copy)]
pub struct Hit {
    pub what: What,
    /// seconds after the step's grid time
    pub off: f64,
    pub vel: f64,
    pub len: f64,
}

/// degree (7 = the key note) to cents, below the key too
pub fn deg_cents(sc: &Scale, deg: i32) -> f64 {
    let d = deg - ROOT;
    let len = sc.cents.len() as i32;
    let o = d.div_euclid(len);
    o as f64 * 1200.0 + sc.cents[d.rem_euclid(len) as usize] as f64
}

impl Seq {
    pub fn reset(&mut self) {
        self.i = None;
        self.pass = 0;
        self.n = 0;
        self.arpk = 0;
        self.lit = -1;
    }
    fn len(&self) -> i32 {
        if self.rows == Rows::AB {
            16
        } else {
            8
        }
    }
    fn advance(&mut self, rng: &mut Rng) -> (i32, usize, usize) {
        let n = self.len();
        let mut i = self.i.filter(|&i| i < n);
        match self.dir {
            Dir::Fwd => {
                let mut j = i.map_or(0, |x| x + 1);
                if j >= n {
                    j = 0;
                    self.pass += 1;
                }
                i = Some(j);
            }
            Dir::Rev => {
                let mut j = i.map_or(n - 1, |x| x - 1);
                if j < 0 {
                    j = n - 1;
                    self.pass += 1;
                }
                i = Some(j);
            }
            Dir::Bounce => match i {
                None => {
                    i = Some(0);
                    self.sign = 1;
                }
                Some(x) => {
                    if x + self.sign >= n || x + self.sign < 0 {
                        self.sign = -self.sign;
                    }
                    let j = x + self.sign;
                    if j == 0 {
                        self.pass += 1;
                    }
                    i = Some(j);
                }
            },
            Dir::Random => {
                let mut j;
                loop {
                    j = (rng.next_f32() as f64 * n as f64) as i32;
                    if !(n > 1 && j == self.last) {
                        break;
                    }
                }
                i = Some(j);
                self.n += 1;
                if self.n % n as u32 == 0 {
                    self.pass += 1;
                }
            }
        }
        let i = i.unwrap_or(0);
        self.i = Some(i);
        self.last = i;
        let rowi = match self.rows {
            Rows::AB => {
                if i < 8 {
                    0
                } else {
                    1
                }
            }
            Rows::Alt => (self.pass % 2) as usize,
            Rows::A => 0,
        };
        (i, rowi, (i % 8) as usize)
    }
    fn arp_deg(&mut self, chord: i32, rng: &mut Rng) -> i32 {
        let tones = [chord + ROOT, chord + 2 + ROOT, chord + 4 + ROOT, chord + 7 + ROOT];
        let n = 4u32;
        let k = self.arpk;
        self.arpk += 1;
        match self.dir {
            Dir::Rev => tones[(n - 1 - k % n) as usize],
            Dir::Bounce => {
                let p = k % (2 * n - 2);
                tones[if p < n { p } else { 2 * n - 2 - p } as usize]
            }
            Dir::Random => tones[(rng.next_f32() as f64 * n as f64) as usize % 4],
            Dir::Fwd => tones[(k % n) as usize],
        }
    }

    /// one of its steps (the conductor calls this every `rate` 16ths): up to 4 hits (a repeat stutters)
    pub fn tick(&mut self, chord: i32, sd: f64, rng: &mut Rng) -> [Option<Hit>; 4] {
        let mut out = [None; 4];
        let (i, rowi, k) = self.advance(rng);
        let step = if rowi == 0 { self.a[k] } else { self.b[k] };
        self.lit = (rowi * 8 + k) as i32;
        if !step.on {
            return out;
        }
        let dur = sd * self.rate as f64;
        let m = self.mac;
        fn rf(rng: &mut Rng) -> f64 {
            rng.next_f32() as f64
        }
        let beat = (i * self.rate as i32) % 4 == 0;
        if i != 0 && m.chance > 0.0 && rf(rng) >= 1.0 - (if beat { 0.3 } else { 0.6 }) * m.chance {
            return out;
        }
        let mut deg = step.deg;
        let mut vel = step.vel;
        let notes = !self.drums;
        if self.arp && notes {
            deg = self.arp_deg(chord, rng);
        }
        if m.wander > 0.0 && notes && rf(rng) < 0.25 * m.wander {
            let by = if m.wander > 0.5 && rf(rng) < 0.5 { 2 } else { 1 };
            deg = (deg + if rf(rng) < 0.5 { -by } else { by }).clamp(0, DEG_MAX);
        }
        let mut off = 0.0;
        if m.human > 0.0 {
            off = (rf(rng) * 2.0 - 1.0) * m.human * (0.25 * dur).min(0.03);
            vel += (rf(rng) * 2.0 - 1.0) * m.human * 24.0 / 127.0;
        }
        let vel = vel.clamp(1.0 / 127.0, 1.0);
        let mut hits = 1;
        if m.repeat > 0.0 && rf(rng) < 0.35 * m.repeat {
            hits = if m.repeat < 0.5 {
                2
            } else if m.repeat < 0.8 {
                2 + (rf(rng) * 2.0) as usize
            } else {
                2 + (rf(rng) * 3.0) as usize
            };
            while hits > 1 && dur / hits as f64 > 0.0 && dur / (hits as f64) < 0.03 {
                hits -= 1;
            }
        }
        for (h, o) in out.iter_mut().enumerate().take(hits.min(4)) {
            let th = off + h as f64 * dur / hits as f64;
            let vh = vel * 0.85f64.powi(h as i32);
            let what = if self.drums { What::Drum(DRUMS[(step.dr as usize) % 8]) } else { What::Note(deg) };
            *o = Some(Hit { what, off: th, vel: vh, len: dur / hits as f64 });
        }
        out
    }
}
