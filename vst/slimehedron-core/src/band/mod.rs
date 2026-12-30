//! The band: the site's drummer, bass player and keyboard player (index.html: drumSchedule's drum loop, genFill,
//! genBass, genComp, bandComp, advanceHarmony's auto chords, the humanize block, CHORD_MODE), as a plan made once a
//! bar: which drum hits, bass notes and chord notes fall on which 16th of it.
//!
//! A line-for-line port of the FM-1's C band (fm1/core/band.c), which fm1/host/check-band.js holds note for note to
//! the site. `band_matches_the_c` (tests) builds that C and compares the two plans bar by bar. Pure: no sound, no clock.

pub mod tables;

use crate::music::scales::Scale;
use tables::*;

pub const MAXD: usize = 64;
pub const MAXB: usize = 16;
pub const MAXC: usize = 48;
pub const CM_MAX: usize = 8;
pub const PLANES: usize = 8;

#[derive(Debug, Clone, Copy)]
pub struct Feel {
    pub seed_odds: f64,
    pub push: f64,
    pub dodge: f64,
    pub ring: u8,
    pub arp_fill: u8,
    pub density: [u8; 2],
    pub nseeds: u8,
    pub seeds: [[u8; 8]; 6],
    pub seed_n: [u8; 6],
    pub w: [u8; 16],
    pub progs: [[i8; 4]; 4],
    pub artic: [f64; 3],
    pub seventh: f64,
    pub ninth: f64,
    pub sus: f64,
    pub v7: u8,
    pub bw: [u8; 16],
    pub bdensity: [u8; 2],
    pub boct: f64,
    pub bapproach: f64,
    pub bfunk: f64,
    pub fill_every: u8,
    pub fill_len: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct KitFeel {
    pub dyn_: f64,
    pub time: f64,
    pub ghost: f64,
    pub sw8: f64,
    pub sw16: f64,
    pub ghost_and: u8,
    pub ghost_hat: u8,
    pub simple: u8,
    pub acc: [[u8; 16]; NDV],
}

/// a drum hit: GM note; kind 0 the pattern / a fill / a crash, 1 a ghost note, 2 the phrase pickup; nudge: ms off its 16th
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DHit {
    pub step: u8,
    pub note: u8,
    /// MIDI velocity (strength x 96, at most 127: the FM-1's and the MIDI out's)
    pub vel: u8,
    pub kind: u8,
    pub nudge: f64,
    /// the strength itself, as dHit takes it (up to 1.9: a loud accent is not clipped at 127)
    pub amp: f64,
}

/// a pitched note: cents over its part's root; len in 16ths; gate: the share of len the bass rings
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BNote {
    pub step: u8,
    pub len: u8,
    pub vel: u8,
    pub cents: f64,
    pub nudge: f64,
    pub gate: f64,
}

#[derive(Debug, Clone)]
pub struct BandBar {
    pub drum: [DHit; MAXD],
    pub nd: usize,
    /// cents over the bass root (the key's note between E2 and D#3)
    pub bass: [BNote; MAXB],
    pub nb: usize,
    /// cents over the key's root (the tank's)
    pub comp: [BNote; MAXC],
    pub nc: usize,
    pub chord: i32,
    pub next: i32,
    pub fill: bool,
    pub key_moved: bool,
}

impl Default for BandBar {
    fn default() -> Self {
        BandBar {
            drum: [DHit::default(); MAXD],
            nd: 0,
            bass: [BNote::default(); MAXB],
            nb: 0,
            comp: [BNote::default(); MAXC],
            nc: 0,
            chord: 0,
            next: 0,
            fill: false,
            key_moved: false,
        }
    }
}

impl BandBar {
    pub fn drums(&self) -> &[DHit] {
        &self.drum[..self.nd]
    }
    pub fn bass(&self) -> &[BNote] {
        &self.bass[..self.nb]
    }
    pub fn comp(&self) -> &[BNote] {
        &self.comp[..self.nc]
    }
}

#[derive(Debug, Clone)]
pub struct Band {
    pub kit: usize,
    pub salt: u32,
    pub bar: u32,
    pub prog: i32,
    pub hold: i32,
    pub chord: i32,
    pub next: i32,
    pub last_chord_bar: bool,
    /// bars one chord lasts (the site's S.chordBars)
    pub chord_bars: i32,
    pub chord_i: i32,
    padv: [f64; 5],
    npadv: usize,
    last_bass: f64,
    has_last_bass: bool,
    bass_block: i32,
    bass_tok: [u8; 16],
    pub key_crash: bool,
    /// move the key every this many bars (0 = never: the slime is off)
    pub journey: u32,
    since_key: u32,
    hum: u32,
    pub human: bool,
    /// set by the caller each bar: a 16th in ms, the tempo, the groove's breath 0..1
    pub step_ms: f64,
    pub bpm: f64,
    pub swmod: f64,
    drift: [f64; 4],
    swell: f64,
    last_ghost: i32,
    hr: u32,
    /// the hand's chord, a scale degree; -1: no hand (set by the caller before each next_bar)
    pub hand_deg: i32,
    pub cm_n: usize,
    pub cm_i: usize,
    pub cm_left: i32,
    pub cm_root: [i8; CM_MAX],
    pub cm_qual: [u8; CM_MAX],
    pub cm_bars: [u8; CM_MAX],
    pub cm_deg: [i8; CM_MAX],
    pub cm_col: [u8; CM_MAX],
    pub cm_cur: i32,
    pub cm_next: i32,
    /// a person's drum pattern (the step grid): a bit per 16th per lane
    pub pat_on: bool,
    pub pat: [u16; PLANES],
    /// the feel (the site's GROOVES): 0 its Human default (band.c's), 1 straight, 2 swing, 3 shuffle, 4 backbeat,
    /// 5 late, 6 early
    pub groove: u8,
    /// the performance pad (GarageBand Drummer's puck): x simple..complex, y soft..loud; 0.5, 0.5 plays the pattern as written
    pub pad_x: f64,
    pub pad_y: f64,
    /// studio's step grid (the site's KIT_EDITS): when on, it replaces the rhythm's own pattern in the same drummer
    pub grid: Grid,
}

/// The grid's drums, top to bottom (the site's GRID_VOICES, then the congas), as General MIDI notes
pub const NGRID: usize = 12;
pub const GRID_NOTE: [u8; NGRID] = [36, 38, 37, 42, 46, 51, 49, 50, 45, 75, 63, 62];
pub const GRID_NAME: [&str; NGRID] = ["kick", "snare", "side stick", "closed hat", "open hat", "ride", "crash", "high tom", "low tom", "clave", "high conga", "low conga"];
/// a grid row as the drummer's voice (DV_NOTE's index), for its accents and its feel; none: crash and the toms
const GRID_DV: [i8; NGRID] = [0, 1, 4, 2, 3, 8, -1, -1, -1, 5, 7, 6];

/// studio's step grid: 64 steps (4 bars) a drum, how many bars it loops (1, 2 or 4), each step's loudness and chance
/// (percent, 100 = full, always)
#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    pub on: bool,
    pub bars: u8,
    pub steps: [u64; NGRID],
    pub vel: [[u8; 64]; NGRID],
    pub prob: [[u8; 64]; NGRID],
}
impl Default for Grid {
    fn default() -> Self {
        Grid { on: false, bars: 1, steps: [0; NGRID], vel: [[100; 64]; NGRID], prob: [[100; 64]; NGRID] }
    }
}
impl Grid {
    /// the rhythm's own 4 bars, as a grid to start from (the site's editableKit), at the shortest length it repeats at
    pub fn from_kit(kit: usize) -> Grid {
        let mut g = Grid::default();
        for (gi, &dv) in GRID_DV.iter().enumerate() {
            if dv >= 0 {
                g.steps[gi] = KIT_STEPS[kit % NKITS][dv as usize];
            }
        }
        g.bars = 4;
        for l in [1u8, 2] {
            let p = 16 * l as u32;
            if g.steps.iter().all(|&b| (0..64).all(|i| ((b >> i) & 1) == ((b >> ((i + p) % 64)) & 1))) {
                g.bars = l;
                break;
            }
        }
        g
    }
}

/// the site's GROOVES: per-16th timing (fractions of a step, + later) and velocity, by its rule (grooveOf in index.html)
pub const GROOVE_NAMES: [&str; 7] = ["human", "straight", "swing", "shuffle", "backbeat", "late", "early"];
const GROOVES: [([f64; 16], [f64; 16]); 6] = [
    ([0.0; 16], [1.0; 16]),
    ([0.0, 0.167, 0.0, 0.167, 0.0, 0.167, 0.0, 0.167, 0.0, 0.167, 0.0, 0.167, 0.0, 0.167, 0.0, 0.167],
     [1.06, 0.7, 0.85, 0.7, 1.04, 0.7, 0.85, 0.7, 1.06, 0.7, 0.85, 0.7, 1.04, 0.7, 0.85, 0.7]),
    ([0.0, 0.333, 0.0, 0.333, 0.0, 0.333, 0.0, 0.333, 0.0, 0.333, 0.0, 0.333, 0.0, 0.333, 0.0, 0.333],
     [1.12, 0.64, 0.82, 0.64, 1.08, 0.64, 0.82, 0.64, 1.12, 0.64, 0.82, 0.64, 1.08, 0.64, 0.82, 0.64]),
    ([0.0, 0.0, 0.0, 0.0, 0.02, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.02, 0.0, 0.0, 0.0],
     [1.0, 0.6, 0.8, 0.6, 1.75, 0.6, 0.8, 0.6, 1.0, 0.6, 0.8, 0.6, 1.75, 0.6, 0.8, 0.6]),
    ([0.06, 0.08, 0.06, 0.08, 0.06, 0.08, 0.06, 0.08, 0.06, 0.08, 0.06, 0.08, 0.06, 0.08, 0.06, 0.08],
     [1.0, 0.62, 0.81, 0.62, 1.0, 0.62, 0.81, 0.62, 1.0, 0.62, 0.81, 0.62, 1.0, 0.62, 0.81, 0.62]),
    ([-0.045, -0.06, -0.045, -0.06, -0.045, -0.06, -0.045, -0.06, -0.045, -0.06, -0.045, -0.06, -0.045, -0.06, -0.045, -0.06],
     [1.12, 0.7, 0.85, 0.7, 1.15, 0.7, 0.85, 0.7, 1.12, 0.7, 0.85, 0.7, 1.15, 0.7, 0.85, 0.7]),
];

// ---- the web's mulberry32 -----------------------------------------------------------------------------------------
#[derive(Clone, Copy)]
struct Mb(u32);
impl Mb {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(1 | t);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
}
fn kit_hash(kit: usize) -> u32 {
    let mut h: u32 = 0;
    for b in KIT_NAME[kit].bytes() {
        h = h.wrapping_mul(31).wrapping_add(b as u32);
    }
    h
}

pub fn kit_by_name(name: &str) -> usize {
    KIT_NAME.iter().position(|k| *k == name).unwrap_or(0)
}

fn cents_deg(sc: &Scale, d: i32) -> f64 {
    sc.cents_for_degree(d) as f64
}
fn deg_near(sc: &Scale, target: f64) -> i32 {
    let mut best = 0;
    let mut bd = 1e9;
    for (i, &c) in sc.cents.iter().enumerate() {
        let d = (c as f64 - target).abs();
        if d < bd {
            bd = d;
            best = i as i32;
        }
    }
    best
}
fn harm_drone(sc: &Scale) -> bool {
    sc.cents.len() > 12
}
fn lround(x: f64) -> i64 {
    x.round() as i64
}

// ---- chords that follow the scale ---------------------------------------------------------------------------------
pub const PLANE_V: [usize; PLANES] = [0, 1, 2, 3, 4, 6, 7, 8];
pub const PLANE_NAME: [&str; PLANES] = ["kick", "snare", "hi hat", "open hat", "rim", "conga", "tom", "ride"];
pub const NCQ: usize = 18;
pub const CQ_NAME: [&str; NCQ] = ["", "m", "7", "maj7", "m7", "dim", "aug", "sus2", "sus4", "6", "m6", "m7b5", "dim7", "9", "maj9", "m9", "7sus4", "add9"];
pub const CQ_IV: [[u8; 5]; NCQ] = [
    [0, 4, 7, 255, 255], [0, 3, 7, 255, 255], [0, 4, 7, 10, 255], [0, 4, 7, 11, 255], [0, 3, 7, 10, 255], [0, 3, 6, 255, 255],
    [0, 4, 8, 255, 255], [0, 2, 7, 255, 255], [0, 5, 7, 255, 255], [0, 4, 7, 9, 255], [0, 3, 7, 9, 255], [0, 3, 6, 10, 255],
    [0, 3, 6, 9, 255], [0, 4, 7, 10, 14], [0, 4, 7, 11, 14], [0, 3, 7, 10, 14], [0, 5, 7, 10, 255], [0, 4, 7, 14, 255],
];
const CQ_MAJ: u8 = 0;
const CQ_MIN: u8 = 1;
const CQ_7: u8 = 2;
const CQ_MAJ7: u8 = 3;
const CQ_M7: u8 = 4;
const CQ_DIM: u8 = 5;
const CQ_AUG: u8 = 6;
const CQ_SUS2: u8 = 7;
const CQ_SUS4: u8 = 8;
const CQ_6: u8 = 9;
const CQ_M6: u8 = 10;
const CQ_M7B5: u8 = 11;
const CQ_DIM7: u8 = 12;
const CQ_9: u8 = 13;
const CQ_MAJ9: u8 = 14;
const CQ_M9: u8 = 15;
const CQ_7SUS4: u8 = 16;
const CQ_ADD9: u8 = 17;

pub struct Famous {
    pub name: &'static str,
    pub n: usize,
    pub step: [u8; 8],
    pub qual: [u8; 8],
}
macro_rules! fam {
    ($name:expr, $n:expr, [$($s:expr),*], [$($q:expr),*]) => {{
        let mut step = [0u8; 8]; let mut qual = [0u8; 8]; let s = [$($s),*]; let q = [$($q),*];
        let mut i = 0; while i < s.len() { step[i] = s[i]; qual[i] = q[i]; i += 1; }
        Famous { name: $name, n: $n, step, qual }
    }};
}
pub const NFAMOUS: usize = 20;
pub const FAMOUS: [Famous; NFAMOUS] = [
    fam!("ii-V-I", 4, [1, 4, 0, 0], [CQ_M7, CQ_7, CQ_MAJ7, CQ_MAJ7]),
    fam!("I-vi-ii-V", 4, [0, 5, 1, 4], [CQ_MAJ7, CQ_M7, CQ_M7, CQ_7]),
    fam!("iii-vi-ii-V", 4, [2, 5, 1, 4], [CQ_M7, CQ_M7, CQ_M7, CQ_7]),
    fam!("autumn leaves", 8, [1, 4, 0, 3, 6, 2, 5, 5], [CQ_M7, CQ_7, CQ_MAJ7, CQ_MAJ7, CQ_M7B5, CQ_7, CQ_MIN, CQ_MIN]),
    fam!("minor ii-V-i", 4, [1, 4, 0, 0], [CQ_M7B5, CQ_7, CQ_MIN, CQ_MIN]),
    fam!("montgomery-ward", 4, [0, 3, 1, 4], [CQ_MAJ7, CQ_MAJ7, CQ_M7, CQ_7]),
    fam!("coltrane-ish", 4, [0, 5, 3, 1], [CQ_MAJ7, CQ_7, CQ_MAJ7, CQ_7]),
    fam!("royal road", 4, [3, 4, 2, 5], [CQ_MAJ7, CQ_7, CQ_M7, CQ_M7]),
    fam!("50s ballad", 4, [0, 5, 1, 4], [CQ_MAJ7, CQ_M7, CQ_M7, CQ_7]),
    fam!("neo-soul I-IV", 4, [0, 3, 0, 3], [CQ_MAJ9, CQ_MAJ9, CQ_MAJ9, CQ_MAJ9]),
    fam!("backdoor ii-V", 4, [1, 4, 3, 0], [CQ_M7, CQ_7, CQ_M7, CQ_MAJ7]),
    fam!("andalusian", 4, [0, 6, 5, 4], [CQ_MIN, CQ_MAJ, CQ_MAJ7, CQ_7]),
    fam!("epic minor", 4, [0, 3, 5, 4], [CQ_MIN, CQ_M7, CQ_MAJ7, CQ_7]),
    fam!("lofi loop", 4, [0, 2, 5, 4], [CQ_MAJ7, CQ_M7, CQ_M7, CQ_7SUS4]),
    fam!("kiss from a rose", 4, [5, 3, 0, 4], [CQ_MIN, CQ_MAJ7, CQ_MAJ7, CQ_7]),
    fam!("turnaround", 4, [0, 5, 1, 4], [CQ_MAJ7, CQ_7, CQ_M7, CQ_7]),
    fam!("bossa cool", 4, [0, 1, 4, 0], [CQ_MAJ7, CQ_M7, CQ_7, CQ_MAJ7]),
    fam!("dorian vamp", 4, [0, 3, 0, 3], [CQ_M7, CQ_7, CQ_M7, CQ_7]),
    fam!("jazz blues", 4, [0, 3, 0, 4], [CQ_7, CQ_7, CQ_7, CQ_7]),
    fam!("sus-pop dream", 4, [0, 4, 5, 3], [CQ_ADD9, CQ_7SUS4, CQ_M7, CQ_MAJ7]),
];
const MAJSTEP: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];

pub const NCOL: usize = 9;
pub const COL_NAME: [&str; NCOL] = ["triad", "7th", "9th", "sus2", "sus4", "add9", "6th", "7sus4", "dom 7"];
pub const COL_TRIAD: u8 = 0;
pub const COL_7: u8 = 1;
pub const COL_9: u8 = 2;
pub const COL_SUS2: u8 = 3;
pub const COL_SUS4: u8 = 4;
pub const COL_ADD9: u8 = 5;
pub const COL_6: u8 = 6;
pub const COL_7SUS4: u8 = 7;
pub const COL_DOM7: u8 = 8;

/// the scale as 7 semitones over the key: its own when it is 7 notes on the semitones (-1), else the closest mode of major
fn seven_of(sc: &Scale, st: &mut [i32; 7]) -> i32 {
    let mut pcs = [false; 12];
    let n = sc.cents.len();
    let mut own = n == 7;
    for &c in sc.cents {
        let c = c as f64;
        let r = lround(c / 100.0);
        if (c - r as f64 * 100.0).abs() > 15.0 {
            own = false;
        }
        pcs[r.rem_euclid(12) as usize] = true;
    }
    if own {
        for i in 0..7 {
            st[i] = (lround(sc.cents[i] as f64 / 100.0) as i32).rem_euclid(12);
        }
        for i in 1..7 {
            if st[i] <= st[i - 1] {
                own = false;
            }
        }
        if own {
            return -1;
        }
    }
    let mut best = 0;
    let mut bs = -1e9;
    for m in 0..7 {
        let mut s2 = 0.0;
        for i in 0..7 {
            let pc = (MAJSTEP[(m + i) % 7] - MAJSTEP[m] + 12) % 12;
            s2 += if pcs[pc as usize] { 1.0 } else { -0.6 };
        }
        if pcs[3] && !pcs[4] && (m == 0 || m == 3 || m == 4) {
            s2 -= 2.0;
        }
        if pcs[4] && !pcs[3] && (m == 1 || m == 2 || m == 5 || m == 6) {
            s2 -= 2.0;
        }
        if s2 > bs {
            bs = s2;
            best = m;
        }
    }
    for i in 0..7 {
        st[i] = (MAJSTEP[(best + i) % 7] - MAJSTEP[best] + 12) % 12;
    }
    best as i32
}

/// the mode of major a scale is closest to: 0 ionian .. 6 locrian
pub fn mode_of(sc: &Scale) -> i32 {
    let mut st = [0; 7];
    let m = seven_of(sc, &mut st);
    if m >= 0 {
        return m;
    }
    for k in 0..7 {
        let mut same = true;
        for i in 0..7 {
            if st[i] != (MAJSTEP[(k + i) % 7] - MAJSTEP[k] + 12) % 12 {
                same = false;
            }
        }
        if same {
            return k as i32;
        }
    }
    if st[2] == 3 {
        5
    } else {
        0
    }
}

/// degree + colour in this scale: the chord quality, and the root's semitones over the key
pub fn chord_of(sc: &Scale, deg: i32, col: u8) -> (u8, i32) {
    let mut st = [0; 7];
    seven_of(sc, &mut st);
    let deg = deg.rem_euclid(7) as usize;
    let r = st[deg];
    let iv = |k: usize| (st[(deg + k) % 7] - r + 12) % 12;
    let (t, f, sv, nn, fo, sx) = (iv(2), iv(4), iv(6), iv(1), iv(3), iv(5));
    let mut has = [false; 12];
    for k in 0..7 {
        has[((st[k] - r + 12) % 12) as usize] = true;
    }
    let iv7 = has[7];
    let tri = if t == 4 && f == 7 {
        CQ_MAJ
    } else if t == 3 && f == 7 {
        CQ_MIN
    } else if t == 3 && f == 6 {
        CQ_DIM
    } else if t == 4 && f == 8 {
        CQ_AUG
    } else if fo == 5 && iv7 {
        CQ_SUS4
    } else if nn == 2 && iv7 {
        CQ_SUS2
    } else {
        CQ_MAJ
    };
    let sev = if tri == CQ_MAJ {
        if sv == 11 {
            CQ_MAJ7
        } else if sv == 10 {
            CQ_7
        } else {
            tri
        }
    } else if tri == CQ_MIN {
        if sv == 10 {
            CQ_M7
        } else {
            tri
        }
    } else if tri == CQ_DIM {
        if sv == 10 {
            CQ_M7B5
        } else if sv == 9 {
            CQ_DIM7
        } else {
            tri
        }
    } else {
        tri
    };
    let q = match col {
        COL_7 => sev,
        COL_9 => {
            if nn == 2 {
                if sev == CQ_MAJ7 {
                    CQ_MAJ9
                } else if sev == CQ_7 {
                    CQ_9
                } else if sev == CQ_M7 {
                    CQ_M9
                } else {
                    sev
                }
            } else {
                sev
            }
        }
        COL_SUS2 => {
            if nn == 2 && f == 7 {
                CQ_SUS2
            } else {
                tri
            }
        }
        COL_SUS4 => {
            if fo == 5 && f == 7 {
                CQ_SUS4
            } else {
                tri
            }
        }
        COL_ADD9 => {
            if tri == CQ_MAJ && nn == 2 {
                CQ_ADD9
            } else {
                tri
            }
        }
        COL_6 => {
            if sx == 9 {
                if tri == CQ_MAJ {
                    CQ_6
                } else if tri == CQ_MIN {
                    CQ_M6
                } else {
                    tri
                }
            } else {
                tri
            }
        }
        COL_7SUS4 => {
            if fo == 5 && f == 7 && sv == 10 {
                CQ_7SUS4
            } else {
                sev
            }
        }
        COL_DOM7 => CQ_7,
        _ => tri,
    };
    (q, r)
}

pub struct Chart {
    pub name: &'static str,
    pub n: usize,
    pub suits: u8,
    pub deg: [u8; 8],
    pub col: u8,
    pub bars: [u8; 8],
}
const M_ION: u8 = 1;
const M_DOR: u8 = 2;
const M_PHR: u8 = 4;
const M_LYD: u8 = 8;
const M_MIX: u8 = 16;
const M_AEO: u8 = 32;
macro_rules! chart {
    ($name:expr, $n:expr, $suits:expr, [$($d:expr),*], $col:expr, [$($b:expr),*]) => {{
        let mut deg = [0u8; 8]; let mut bars = [0u8; 8]; let d = [$($d),*]; let b = [$($b),*];
        let mut i = 0; while i < d.len() { deg[i] = d[i]; bars[i] = b[i]; i += 1; }
        Chart { name: $name, n: $n, suits: $suits, deg, col: $col, bars }
    }};
}
pub const NCHART: usize = 24;
pub const CHART: [Chart; NCHART] = [
    chart!("pop I V vi IV", 4, M_ION | M_LYD | M_MIX, [0, 4, 5, 3], COL_TRIAD, [1, 1, 1, 1]),
    chart!("ballad vi IV I V", 4, M_ION | M_MIX, [5, 3, 0, 4], COL_TRIAD, [1, 1, 1, 1]),
    chart!("doo-wop I vi IV V", 4, M_ION, [0, 5, 3, 4], COL_TRIAD, [1, 1, 1, 1]),
    chart!("rock I IV V", 4, M_ION | M_MIX, [0, 3, 4, 3], COL_TRIAD, [1, 1, 1, 1]),
    chart!("jazz ii V I", 4, M_ION, [1, 4, 0, 0], COL_7, [1, 1, 1, 1]),
    chart!("turnaround I vi ii V", 4, M_ION, [0, 5, 1, 4], COL_7, [1, 1, 1, 1]),
    chart!("circle vi ii V I", 4, M_ION | M_AEO, [5, 1, 4, 0], COL_7, [1, 1, 1, 1]),
    chart!("soul IV iii ii I", 4, M_ION | M_LYD, [3, 2, 1, 0], COL_9, [1, 1, 1, 1]),
    chart!("baroque 8", 8, M_ION, [0, 4, 5, 2, 3, 0, 3, 4], COL_TRIAD, [1, 1, 1, 1, 1, 1, 1, 1]),
    chart!("blues 12 bars", 7, M_ION | M_MIX | M_DOR, [0, 3, 0, 4, 3, 0, 4], COL_DOM7, [4, 2, 2, 1, 1, 1, 1]),
    chart!("minor pop i VI III VII", 4, M_AEO | M_DOR, [0, 5, 2, 6], COL_TRIAD, [1, 1, 1, 1]),
    chart!("epic i VI VII i", 4, M_AEO, [0, 5, 6, 0], COL_TRIAD, [1, 1, 1, 1]),
    chart!("aeolian cadence", 4, M_AEO, [5, 6, 0, 0], COL_TRIAD, [1, 1, 1, 1]),
    chart!("lament i VII VI v", 4, M_AEO | M_PHR, [0, 6, 5, 4], COL_TRIAD, [1, 1, 1, 1]),
    chart!("aeolian shuttle", 4, M_AEO, [0, 6, 5, 6], COL_TRIAD, [1, 1, 1, 1]),
    chart!("minor ii v i", 4, M_AEO, [1, 4, 0, 0], COL_7, [1, 1, 1, 1]),
    chart!("dorian shuttle i IV", 4, M_DOR, [0, 3, 0, 3], COL_7, [1, 1, 1, 1]),
    chart!("dorian groove", 4, M_DOR, [0, 3, 4, 3], COL_7, [1, 1, 1, 1]),
    chart!("phrygian i II", 4, M_PHR, [0, 1, 0, 1], COL_TRIAD, [1, 1, 1, 1]),
    chart!("phrygian walk", 4, M_PHR, [0, 1, 2, 1], COL_TRIAD, [1, 1, 1, 1]),
    chart!("lydian shuttle I II", 4, M_LYD, [0, 1, 0, 1], COL_TRIAD, [1, 1, 1, 1]),
    chart!("lydian dream", 4, M_LYD, [0, 1, 2, 1], COL_7, [1, 1, 1, 1]),
    chart!("mixolydian VII IV I", 4, M_MIX, [6, 3, 0, 0], COL_TRIAD, [1, 1, 1, 1]),
    chart!("subtonic shuttle", 4, M_MIX | M_AEO, [0, 6, 0, 6], COL_TRIAD, [1, 1, 1, 1]),
];

/// the k-th chart for this scale: the ones that suit its mode first, in the list's order
pub fn chart_for(sc: &Scale, k: i32) -> usize {
    let m = mode_of(sc);
    let bit = 1u8 << m;
    let mut order = [0usize; NCHART];
    let mut n = 0;
    if m != 0 {
        for bits in 1..=7u32 {
            for (i, c) in CHART.iter().enumerate() {
                if c.suits & bit != 0 && c.suits.count_ones() == bits {
                    order[n] = i;
                    n += 1;
                }
            }
        }
    }
    if m == 0 {
        for (i, c) in CHART.iter().enumerate() {
            if c.suits & bit != 0 {
                order[n] = i;
                n += 1;
            }
        }
    }
    for (i, c) in CHART.iter().enumerate() {
        if c.suits & bit == 0 {
            order[n] = i;
            n += 1;
        }
    }
    order[k.rem_euclid(NCHART as i32) as usize]
}

const NEXT_DEG: [[i8; 4]; 7] = [[3, 4, 5, 1], [4, 6, 3, -1], [5, 3, -1, -1], [4, 0, 1, -1], [0, 5, -1, -1], [3, 1, 4, -1], [0, 2, -1, -1]];
const MODE_MARK: [i32; 7] = [4, 3, 1, 1, 6, 6, 1];

fn deg_of_semis(sc: &Scale, semis: i32) -> i32 {
    let want = semis.rem_euclid(12) as f64;
    let mut best = 0;
    let mut bd = 1e9;
    for (i, &c) in sc.cents.iter().enumerate() {
        let c = c as f64 / 100.0;
        let mut d = (c - want).abs();
        if 12.0 - d < d {
            d = 12.0 - d;
        }
        if d < bd {
            bd = d;
            best = i as i32;
        }
    }
    best
}

/// the hand's chord from recent pitch classes (the site's manualRoot): pcs relative to the key, the last played last
pub fn hand_root(sc: &Scale, pcs: &[u8]) -> i32 {
    if pcs.is_empty() {
        return -1;
    }
    let mut set = [0i32; 12];
    let mut single = true;
    for &p in pcs {
        set[(p % 12) as usize] = 1;
        if p % 12 != pcs[0] % 12 {
            single = false;
        }
    }
    let last = (pcs[pcs.len() - 1] % 12) as usize;
    let mut best_pc = last as i32;
    let mut bs = -1.0;
    for r in 0..12 {
        if !single && set[r] == 0 {
            continue;
        }
        for t in 3..=4 {
            let mut s = (set[r] + set[(r + t) % 12] + set[(r + 7) % 12]) as f64;
            if set[r] != 0 {
                s += 0.7;
            }
            if r == last {
                s += 0.3;
            }
            if s > bs {
                bs = s;
                best_pc = r as i32;
            }
        }
    }
    deg_of_semis(sc, best_pc)
}

impl Band {
    pub fn new(kit: usize, salt: u32) -> Band {
        Band {
            kit: kit % NKITS,
            salt,
            bar: 0,
            prog: (salt % 4) as i32,
            hold: 0,
            chord: 0,
            next: 0,
            last_chord_bar: false,
            chord_bars: 2,
            chord_i: 0,
            padv: [0.0; 5],
            npadv: 0,
            last_bass: 0.0,
            has_last_bass: false,
            bass_block: -1,
            bass_tok: [0; 16],
            key_crash: false,
            journey: 0,
            since_key: 0,
            hum: salt ^ 0x51ED,
            human: true,
            step_ms: 150.0,
            bpm: 100.0,
            swmod: 0.6,
            drift: [0.0; 4],
            swell: 0.0,
            last_ghost: -9,
            hr: salt ^ 0xA5A5F00D,
            hand_deg: -1,
            cm_n: 0,
            cm_i: 0,
            cm_left: 0,
            cm_root: [0; CM_MAX],
            cm_qual: [0; CM_MAX],
            cm_bars: [0; CM_MAX],
            cm_deg: [0; CM_MAX],
            cm_col: [0; CM_MAX],
            cm_cur: -1,
            cm_next: -1,
            pat_on: false,
            pat: [0; PLANES],
            groove: 0,
            pad_x: 0.5,
            pad_y: 0.5,
            grid: Grid::default(),
        }
    }
    /// the drummer's pattern for voice v (DV index): the grid's when it is on, else the rhythm's
    fn kit_steps(&self, v: usize) -> u64 {
        if self.grid.on {
            match GRID_DV.iter().position(|&d| d == v as i8) {
                Some(gi) => self.grid.steps[gi],
                None => 0,
            }
        } else {
            KIT_STEPS[self.kit][v]
        }
    }
    /// the feel's velocity on this 16th (1 for the Human default)
    fn gv(&self, s: i32) -> f64 {
        if self.groove == 0 || !self.human {
            1.0
        } else {
            GROOVES[(self.groove as usize - 1).min(5)].1[s as usize & 15]
        }
    }
    fn pad_vel(&self) -> f64 {
        0.55 + self.pad_y * 0.9
    }
    /// padKeeps: below the middle the pattern thins from the outside in (the kick's 1 and 3 and the backbeat stay)
    fn pad_keeps(&self, v: usize, s: i32) -> bool {
        if self.pad_x >= 0.5 {
            return true;
        }
        let keep = self.pad_x * 2.0;
        let (lo, mid, hi) = (KIT_LMH[self.kit][0] as usize, KIT_LMH[self.kit][1] as usize, KIT_LMH[self.kit][2] as usize);
        if v == lo && (s == 0 || s == 8) {
            return true;
        }
        if v == mid && (s == 4 || s == 12) {
            return true;
        }
        if v == hi {
            return s % 4 == 0 || keep > 0.45;
        }
        keep > 0.3
    }
    pub fn set_kit(&mut self, kit: usize) {
        self.kit = kit % NKITS;
        self.bass_block = -1;
    }

    /// a famous progression into the band (cmRandomProg's transposition), each chord `bars` long
    pub fn cm_famous(&mut self, which: usize, minor_key: bool, bars: i32) {
        let f = &FAMOUS[which % NFAMOUS];
        self.cm_n = f.n;
        self.cm_i = 0;
        self.cm_left = 0;
        self.cm_cur = -1;
        self.cm_next = -1;
        for i in 0..f.n {
            let mut q = f.qual[i];
            let st = f.step[i];
            if minor_key {
                if st == 0 && (q == CQ_MAJ || q == CQ_MAJ7) {
                    q = if q == CQ_MAJ7 { CQ_M7 } else { CQ_MIN };
                }
                if st == 3 && q == CQ_MAJ {
                    q = CQ_MIN;
                }
            }
            self.cm_root[i] = MAJSTEP[(st % 7) as usize] as i8;
            self.cm_qual[i] = q;
            self.cm_bars[i] = bars.max(1) as u8;
        }
    }
    /// cm_root / cm_qual from cm_deg / cm_col, for this scale
    pub fn cm_derive(&mut self, sc: &Scale) {
        for i in 0..CM_MAX {
            let (q, r) = chord_of(sc, self.cm_deg[i] as i32, self.cm_col[i] % NCOL as u8);
            self.cm_qual[i] = q;
            self.cm_root[i] = r as i8;
        }
    }
    pub fn cm_chart(&mut self, which: usize, sc: &Scale, bars: i32) {
        let c = &CHART[which % NCHART];
        let n = c.n.min(CM_MAX);
        self.cm_n = n;
        self.cm_i = 0;
        self.cm_left = 0;
        self.cm_cur = -1;
        self.cm_next = -1;
        for i in 0..CM_MAX {
            let l = (if i < n { c.bars[i] as i32 } else { 1 }) * bars.max(1);
            self.cm_deg[i] = if i < n { c.deg[i] as i8 } else { 0 };
            self.cm_col[i] = c.col;
            self.cm_bars[i] = if l >= 4 {
                4
            } else if l >= 2 {
                2
            } else {
                1
            };
        }
        self.cm_derive(sc);
    }
    /// continue the progression to n chords by function (each next chord one of the usual moves out of the last)
    pub fn cm_grow(&mut self, n: usize, sc: &Scale) {
        let n = n.min(CM_MAX);
        if self.cm_n == 0 {
            self.cm_i = 0;
            self.cm_left = 0;
        }
        let mark = MODE_MARK[mode_of(sc) as usize];
        let dim = |d: i32| chord_of(sc, d, COL_TRIAD).0 == CQ_DIM;
        for i in self.cm_n..n {
            if i == 0 {
                self.cm_deg[0] = 0;
                self.cm_col[0] = COL_TRIAD;
                self.cm_bars[0] = 1;
                continue;
            }
            let prev = (self.cm_deg[i - 1] as i32).rem_euclid(7);
            let prev2 = if i >= 2 { (self.cm_deg[i - 2] as i32).rem_euclid(7) } else { -1 };
            let c = NEXT_DEG[prev as usize];
            let mut pick = -1;
            for k in 0..4 {
                let ck = c[k] as i32;
                if ck < 0 {
                    break;
                }
                if ck == mark && ck != prev && ck != prev2 && !dim(ck) {
                    pick = ck;
                }
            }
            for k in 0..4 {
                let ck = c[k] as i32;
                if ck < 0 || pick >= 0 {
                    break;
                }
                if ck != prev && ck != prev2 && !dim(ck) {
                    pick = ck;
                }
            }
            for k in 0..4 {
                let ck = c[k] as i32;
                if ck < 0 || pick >= 0 {
                    break;
                }
                if ck != prev {
                    pick = ck;
                }
            }
            self.cm_deg[i] = pick as i8;
            self.cm_col[i] = self.cm_col[i - 1];
            self.cm_bars[i] = if self.cm_bars[i - 1] != 0 { self.cm_bars[i - 1] } else { 1 };
        }
        self.cm_n = n;
        self.cm_derive(sc);
    }
    pub fn cm_clear(&mut self) {
        self.cm_n = 0;
        self.cm_cur = -1;
        self.cm_next = -1;
    }
    /// the rhythm's own first bar as a person's pattern: a place to start from
    pub fn pat_from_kit(&mut self) {
        for (l, p) in self.pat.iter_mut().enumerate() {
            *p = (KIT_STEPS[self.kit][PLANE_V[l]] & 0xFFFF) as u16;
        }
    }

    fn cm_tones(&self, i: usize, out: &mut [f64; 5]) -> usize {
        let mut n = 0;
        let iv = &CQ_IV[(self.cm_qual[i] as usize) % NCQ];
        for &k in iv.iter() {
            if k == 255 {
                break;
            }
            out[n] = (((self.cm_root[i] as i32).rem_euclid(12)) + k as i32) as f64 * 100.0;
            n += 1;
        }
        n
    }
    /// A chart's chord as the ear needs it (pitch classes): the one sounding, or the next. None without a chart.
    pub fn chart_tones(&self, next: bool) -> Option<([f64; 5], usize)> {
        let i = if next { self.cm_next } else { self.cm_cur };
        if i < 0 { return None; }
        let mut c = [0.0; 5];
        let n = self.cm_tones(i as usize, &mut c);
        for x in c[..n].iter_mut() { *x = x.rem_euclid(1200.0); }
        Some((c, n))
    }
    fn cm_root_cents(&self, i: usize) -> f64 {
        ((self.cm_root[i] as i32).rem_euclid(12)) as f64 * 100.0
    }

    // ---- humanize ----------------------------------------------------------------------------------------------
    fn hr_next(&mut self) -> f64 {
        let mut m = Mb(self.hr);
        let x = m.next();
        self.hr = m.0;
        x
    }
    fn human_beat(&mut self, bar_start: bool) {
        for g in 0..4 {
            let d = self.drift[g] * 0.6 + (self.hr_next() - 0.5) * 0.012;
            self.drift[g] = d.clamp(-0.009, 0.009);
        }
        if bar_start {
            let s = self.swell * 0.5 + (self.hr_next() - 0.5) * 0.1;
            self.swell = s.clamp(-0.08, 0.08);
        }
    }
    fn human_voice(&mut self, v: usize, s: i32, ms: &mut f64) -> f64 {
        let kf = &KITFEEL[self.kit];
        let g = match v {
            0 => 0,
            1 | 4 => 1,
            2 | 3 | 8 => 2,
            _ => 3,
        };
        let vel_var = match g {
            2 => 0.22,
            0 => 0.05,
            3 => 0.18,
            _ => 0.12,
        };
        let bias = match g {
            0 => 0.004,
            1 => -0.003,
            _ => 0.0,
        };
        let wob = match g {
            2 => 0.005,
            0 => 0.0012,
            3 => 0.004,
            _ => 0.002,
        };
        let (dk, tk) = (kf.dyn_ / 0.4, kf.time / 0.3);
        let vv = (((self.hr_next() * 2.0 - 1.0) * vel_var + self.swell) * dk).clamp(-0.45, 0.45);
        let ts = (100.0 / self.bpm.max(60.0)).min(1.5);
        let t = (bias + (self.hr_next() * 2.0 - 1.0) * wob + self.drift[g]) * tk * ts;
        let cap = (0.25 * self.step_ms / 1000.0).min(0.022);
        *ms = if s % 4 == 0 { 0.0 } else { 1000.0 * t.clamp(-cap, cap) };
        1.0 + vv
    }
    fn acc_for(&self, v: usize, s: i32) -> f64 {
        let mut m = KITFEEL[self.kit].acc[v][s as usize] as f64 / 100.0;
        if v == 2 || v == 3 || v == 8 {
            m *= if s % 4 == 0 {
                1.0
            } else if s % 2 == 0 {
                0.8
            } else {
                0.62
            };
        }
        m
    }
    fn genre_shift(&self, s: i32) -> f64 {
        let kf = &KITFEEL[self.kit];
        if kf.sw8 > 0.0 && s % 4 == 2 {
            return kf.sw8 * 0.667 * self.step_ms;
        }
        if kf.sw16 > 0.0 && s % 2 == 1 {
            return kf.sw16 * 0.333 * self.step_ms;
        }
        0.0
    }
    fn groove_off(&self, s: i32) -> f64 {
        if self.groove != 0 {
            return GROOVES[(self.groove as usize - 1).min(5)].0[s as usize & 15] * self.swmod * self.step_ms;
        }
        if s % 2 == 1 {
            0.025 * self.swmod * self.step_ms
        } else {
            0.0
        }
    }
    fn hum_next(&mut self) -> f64 {
        self.hum = self.hum.wrapping_mul(1664525).wrapping_add(1013904223);
        let k = &KITFEEL[self.kit];
        1.0 + ((self.hum >> 8) as f64 / 16777216.0 * 2.0 - 1.0) * 0.08 * if self.human { k.dyn_ / 0.4 } else { 1.0 }
    }

    // ---- the harmony -------------------------------------------------------------------------------------------
    fn advance_harmony(&mut self, sc: &Scale, o: &mut BandBar) {
        let f = &FEEL[self.kit];
        let n = if !sc.cents.is_empty() { sc.cents.len() as i32 } else { 7 };
        o.key_moved = false;
        if self.cm_n > 0 {
            self.cm_n = self.cm_n.min(CM_MAX);
            if self.cm_left <= 0 {
                let i = self.cm_i % self.cm_n;
                self.cm_cur = i as i32;
                self.cm_left = if self.cm_bars[i] != 0 { self.cm_bars[i] as i32 } else { 1 };
                self.cm_i = (i + 1) % self.cm_n;
            }
            self.cm_left -= 1;
            self.cm_next = (self.cm_i % self.cm_n) as i32;
            self.last_chord_bar = self.cm_left <= 0;
            self.chord = deg_of_semis(sc, self.cm_root[self.cm_cur as usize] as i32);
            self.next = deg_of_semis(sc, self.cm_root[self.cm_next as usize] as i32);
            o.chord = self.chord;
            o.next = self.next;
            return;
        }
        self.cm_cur = -1;
        self.cm_next = -1;
        if self.hand_deg >= 0 {
            self.chord = self.hand_deg.rem_euclid(n);
            self.next = self.chord;
            self.last_chord_bar = self.hold == 0;
            o.chord = self.chord;
            o.next = self.next;
            return;
        }
        if self.journey > 0 {
            self.since_key += 1;
            if self.since_key >= self.journey && self.hold <= 0 {
                self.since_key = 0;
                o.key_moved = true;
                self.next = 0;
                self.key_crash = true;
            }
        }
        if self.bar % 16 == 0 && self.bar != 0 {
            self.prog = (self.prog + 1) % 4;
        }
        if self.hold > 0 {
            self.hold -= 1;
        } else {
            let cur = if self.bar == 0 { f.progs[self.prog as usize][0] as i32 } else { self.next };
            let idx = ((self.chord_i + 1) % 4) as usize;
            self.chord_i += 1;
            let mut nx = f.progs[self.prog as usize][idx] as i32;
            let mut guard = 0;
            while nx.rem_euclid(n) == cur.rem_euclid(n) && {
                guard += 1;
                guard < 4
            } {
                nx = f.progs[self.prog as usize][(idx + guard as usize) % 4] as i32;
            }
            self.chord = cur.rem_euclid(n);
            self.next = nx.rem_euclid(n);
            self.hold = (if self.chord_bars > 0 { self.chord_bars } else { 2 }) - 1;
        }
        if harm_drone(sc) {
            self.chord = 0;
            self.next = 0;
        }
        self.last_chord_bar = self.hold == 0;
        o.chord = self.chord;
        o.next = self.next;
    }

    fn chord_cents(&mut self, sc: &Scale, out: &mut [f64; 5]) -> usize {
        let f = &FEEL[self.kit];
        let n = sc.cents.len() as i32;
        let rd = self.chord;
        let mut deg = [0i32; 4];
        let mut nd = 3;
        let mut r = Mb(self.salt ^ self.bar.wrapping_mul(2246822519) ^ 0x7777);
        if self.cm_cur >= 0 {
            let mut c = [0.0; 5];
            let m = self.cm_tones(self.cm_cur as usize, &mut c);
            for i in 0..m {
                let mut best = c[i];
                let mut bd = 1e9;
                if self.npadv > i {
                    for o in -1..=1 {
                        let c2 = c[i] + 1200.0 * o as f64;
                        let dd = (c2 - self.padv[i]).abs();
                        if dd < bd {
                            bd = dd;
                            best = c2;
                        }
                    }
                }
                out[i] = best;
            }
            self.padv[..m].copy_from_slice(&out[..m]);
            self.npadv = m;
            return m;
        }
        if harm_drone(sc) {
            deg[0] = rd;
            deg[1] = rd + deg_near(sc, 700.0);
            nd = 2;
        } else {
            deg[0] = rd;
            deg[1] = rd + 2;
            deg[2] = rd + 4;
            if n == 7 {
                let x = r.next();
                let a = f.seventh;
                let c2 = a + f.ninth;
                let c3 = c2 + f.sus;
                if f.v7 != 0 && rd == 4 {
                    deg[nd] = rd + 6;
                    nd += 1;
                } else if x < a {
                    deg[nd] = rd + 6;
                    nd += 1;
                } else if x < c2 {
                    let st = lround(cents_deg(sc, rd + 1) - cents_deg(sc, rd)) as i32 / 100;
                    if st == 2 {
                        deg[nd] = rd + 1;
                        nd += 1;
                    }
                } else if x < c3 {
                    deg[1] = rd + 3;
                }
            }
        }
        for i in 0..nd {
            let mut base = cents_deg(sc, deg[i]);
            if self.npadv > i {
                let mut best = base;
                let mut bd = 1e9;
                for o in -1..=1 {
                    let c2 = base + 1200.0 * o as f64;
                    if c2 < -1300.0 {
                        continue;
                    }
                    let dd = (c2 - self.padv[i]).abs();
                    if dd < bd {
                        bd = dd;
                        best = c2;
                    }
                }
                base = best;
            }
            out[i] = base;
        }
        self.padv[..nd].copy_from_slice(&out[..nd]);
        self.npadv = nd;
        nd
    }

    // ---- the drummer -------------------------------------------------------------------------------------------
    fn drums_pattern(&mut self, o: &mut BandBar) {
        let k = self.kit;
        o.fill = false;
        for s in 0..16i32 {
            if self.human && s % 4 == 0 {
                self.human_beat(s == 0);
            }
            for l in 0..PLANES {
                if (self.pat[l] >> s) & 1 == 0 {
                    continue;
                }
                let v = PLANE_V[l];
                let hum = self.hum_next();
                let mut a = (if s == 0 { 1.25 } else { 1.0 }) * hum;
                let mut nudge = 0.0;
                if self.human {
                    let acc = self.acc_for(v, s);
                    a *= if acc > 0.0 { acc } else { 1.0 };
                    nudge = self.groove_off(s) + self.genre_shift(s);
                    if s % 4 != 0 {
                        let mut hm = 0.0;
                        a *= self.human_voice(v, s, &mut hm);
                        nudge += hm;
                    }
                } else if v == 2 || v == 3 || v == 8 {
                    a *= 0.8;
                }
                push_dk(o, s, DV_NOTE[v], a, 0, nudge);
            }
        }
        if self.key_crash {
            self.key_crash = false;
            if CRASH_ON_KEY[k] != 0 {
                push_dk(o, 0, GM_CRASH, 0.95, 0, 0.0);
            }
        }
    }

    fn drums(&mut self, o: &mut BandBar) {
        if self.pat_on {
            self.drums_pattern(o);
            return;
        }
        let f = &FEEL[self.kit];
        let k = self.kit;
        let pb = (self.bar % 4) as i32;
        let from = 16 - f.fill_len as i32;
        let (lo, mid, hi) = (KIT_LMH[k][0] as usize, KIT_LMH[k][1] as usize, KIT_LMH[k][2] as usize);
        o.fill = (self.bar + 1) % f.fill_every as u32 == 0;
        for s in 0..16i32 {
            let in_fill = o.fill && s >= from;
            for v in 0..NDV {
                if (self.kit_steps(v) >> (16 * pb + s)) & 1 == 0 {
                    continue;
                }
                // the grid's own loudness and chance for this step (the site's stepVel / stepProb)
                let (mut gvel, mut skip) = (1.0, false);
                if self.grid.on {
                    if let Some(gi) = GRID_DV.iter().position(|&d| d == v as i8) {
                        let at = (16 * pb + s) as usize;
                        gvel = self.grid.vel[gi][at] as f64 / 100.0;
                        let pr = self.grid.prob[gi][at];
                        if pr < 100 && self.hr_next() * 100.0 >= pr as f64 {
                            skip = true;
                        }
                    }
                }
                if skip {
                    continue;
                }
                let anchor = v == lo && (s == 0 || s == 8);
                if in_fill && !anchor {
                    continue;
                }
                if !anchor && !self.pad_keeps(v, s) {
                    continue;
                }
                let hum = self.hum_next();
                let mut a = if anchor {
                    if s == 0 {
                        1.25
                    } else {
                        1.12
                    }
                } else {
                    (if s == 0 { 1.25 } else { 1.0 }) * hum
                };
                let mut nudge = 0.0;
                if self.human {
                    a *= self.acc_for(v, s);
                    nudge = self.groove_off(s) + self.genre_shift(s);
                    if !anchor {
                        let mut hm = 0.0;
                        a *= self.human_voice(v, s, &mut hm);
                        nudge += hm;
                    }
                } else if v == 2 || v == 3 || v == 8 {
                    a *= 0.8;
                }
                let (gv, pv) = (self.gv(s), self.pad_vel());
                push_dk(o, s, DV_NOTE[v], a * gv * pv * gvel, 0, nudge);
            }
            // the grid's drums the rhythms never play on their own: the crash and the toms
            if self.grid.on && !in_fill {
                for gi in 6..9 {
                    let at = (16 * pb + s) as usize;
                    if (self.grid.steps[gi] >> at) & 1 == 0 {
                        continue;
                    }
                    let pr = self.grid.prob[gi][at];
                    if pr < 100 && self.hr_next() * 100.0 >= pr as f64 {
                        continue;
                    }
                    let hum = self.hum_next();
                    let mut a = (if s == 0 { 1.25 } else { 1.0 }) * hum;
                    let mut nudge = 0.0;
                    if self.human {
                        nudge = self.groove_off(s) + self.genre_shift(s);
                        let mut hm = 0.0;
                        a *= self.human_voice(if gi == 6 { 8 } else { 7 }, s, &mut hm);
                        nudge += hm;
                    }
                    let (gv, pv) = (self.gv(s), self.pad_vel());
                    push_dk(o, s, GRID_NOTE[gi], a * gv * pv * self.grid.vel[gi][at] as f64 / 100.0, 0, nudge);
                }
            }
            if in_fill {
                let mut r = Mb(self.salt ^ self.bar.wrapping_mul(97) ^ (s as u32).wrapping_mul(7919));
                let frac = (s - from) as f64 / (if f.fill_len > 1 { f.fill_len - 1 } else { 1 }) as f64;
                if r.next() < 0.5 + 0.45 * frac {
                    let q = r.next();
                    let tom = TOM_FILL[k] != 0;
                    let fv: i32 = if tom {
                        -1
                    } else if q < 0.6 {
                        mid as i32
                    } else if q < 0.85 {
                        hi as i32
                    } else {
                        lo as i32
                    };
                    let fnote = if tom {
                        if frac >= 1.0 {
                            GM_LT
                        } else if q < 0.3 {
                            DV_NOTE[mid]
                        } else if frac < 0.5 {
                            GM_HT
                        } else {
                            GM_LT
                        }
                    } else {
                        DV_NOTE[fv as usize]
                    };
                    let mut fa = if tom { 0.55 + 0.45 * frac } else { 0.5 + 0.5 * frac };
                    let mut fnn = 0.0;
                    if self.human {
                        let mut hm = 0.0;
                        fa *= self.human_voice(if fv < 0 { 7 } else { fv as usize }, s, &mut hm);
                        fnn = self.groove_off(s) + self.genre_shift(s) + hm;
                    }
                    let pv = self.pad_vel();
                    push_dk(o, s, fnote, fa * pv, 0, fnn);
                }
            }
        }
        if self.key_crash {
            self.key_crash = false;
            if CRASH_ON_KEY[k] != 0 {
                push_dk(o, 0, GM_CRASH, 0.95, 0, 0.0);
            }
        }
        if self.pad_x > 0.72 && DV_NOTE[hi] == 42 {
            for s in (1..16).step_by(2) {
                let hat_on = (self.kit_steps(2) >> (16 * pb + s)) & 1 != 0;
                if !hat_on && self.hr_next() < (self.pad_x - 0.72) * 2.6 {
                    let hum = self.hum_next();
                    let nn = self.groove_off(s) + self.genre_shift(s);
                    let pv = self.pad_vel();
                    push_dk(o, s, 42, 0.22 * hum * pv, 1, nn);
                }
            }
        }
        if !self.human {
            return;
        }
        let kf = KITFEEL[k];
        let simple = kf.simple != 0;
        let hi_is_hat = DV_NOTE[hi] == 42;
        for s in 0..16i32 {
            let in_fill = o.fill && s >= from;
            let on_beat = s % 4 == 0;
            let back = s == 4 || s == 12;
            let where_ = if kf.ghost_and != 0 { s % 4 == 2 } else { true };
            let mid_on = (self.kit_steps(mid) >> (16 * pb + s)) & 1 != 0;
            if s % 4 == 0 {
                self.human_beat(s == 0);
            }
            if !on_beat && !back && where_ && !in_fill && !mid_on && self.last_ghost != s - 1
                && self.hr_next() < kf.ghost * if simple { 0.28 } else { 0.55 }
            {
                let mut hm = 0.0;
                let base = 0.14 + self.hr_next() * 0.14;
                let a = base * self.human_voice(mid, s, &mut hm);
                let nn = self.groove_off(s) + self.genre_shift(s) + hm;
                push_dk(o, s, DV_NOTE[mid], a, 1, nn);
                self.last_ghost = s;
            }
            let hat_on = (self.kit_steps(2) >> (16 * pb + s)) & 1 != 0;
            if hi_is_hat && kf.ghost_hat != 0 && s % 2 == 1 && !in_fill && !hat_on
                && self.hr_next() < kf.ghost * if simple { 0.4 } else { 0.63 }
            {
                let mut hm = 0.0;
                let base = 0.11 + self.hr_next() * 0.09;
                let a = base * self.human_voice(2, s, &mut hm);
                let nn = self.groove_off(s) + self.genre_shift(s) + hm;
                push_dk(o, s, 42, a, 1, nn);
            }
            if !simple && pb == 3 && s >= 14 {
                let mut hm = 0.0;
                let a = (0.45 + (s - 14) as f64 * 0.18) * self.human_voice(mid, s, &mut hm);
                let nn = self.groove_off(s) + self.genre_shift(s) + hm;
                push_dk(o, s, DV_NOTE[mid], a, 2, nn);
            }
        }
        self.last_ghost -= 16;
    }

    // ---- the bass player ---------------------------------------------------------------------------------------
    fn bass(&mut self, sc: &Scale, o: &mut BandBar) {
        let f = &FEEL[self.kit];
        let n = sc.cents.len() as i32;
        let block = (self.bar / 16) as i32;
        let drone = harm_drone(sc);
        if self.bass_block != block {
            let mut r = Mb(self.salt ^ (block as u32).wrapping_mul(40503) ^ kit_hash(self.kit));
            gen_bass(f, &mut r, &mut self.bass_tok);
            self.bass_block = block;
        }
        let mut tok = self.bass_tok;
        let industrial = KIT_NAME[self.kit] == "industrial";
        if industrial {
            tok = [0; 16];
            tok[0] = if self.bar % 4 == 3 { b'F' } else { b'R' };
        } else if self.last_chord_bar && tok[14] == 0 {
            let mut r = Mb(self.salt ^ self.bar.wrapping_mul(31337));
            if r.next() < f.bapproach {
                tok[14] = b'A';
            }
        }
        for s in 0..16usize {
            if tok[s] == 0 {
                continue;
            }
            let mut g = 1;
            while s + g < 16 && tok[s + g] == 0 {
                g += 1;
            }
            let mut deg = self.chord;
            let mut oct = 0;
            let fifth = if drone { deg_near(sc, 700.0) } else { 4 };
            let ghost = tok[s] == b'g';
            match tok[s] {
                b'F' => deg = self.chord + fifth,
                b'T' => deg = if drone { self.chord } else { self.chord + 2 },
                b'O' => oct = 1,
                b'A' => deg = if drone { self.chord } else { self.next + n - 1 },
                _ => {}
            }
            let mut c = cents_deg(sc, deg) + 1200.0 * oct as f64;
            if self.cm_cur >= 0 {
                let iv = CQ_IV[(self.cm_qual[self.cm_cur as usize] as usize) % NCQ];
                let r0 = self.cm_root_cents(self.cm_cur as usize);
                c = match tok[s] {
                    b'F' => r0 + iv[2] as f64 * 100.0,
                    b'T' => r0 + iv[1] as f64 * 100.0,
                    b'A' => self.cm_root_cents(self.cm_next as usize) - 100.0,
                    _ => r0,
                };
                c += 1200.0 * oct as f64;
            }
            if self.has_last_bass && tok[s] != b'O' {
                let mut best = c;
                let mut bd = 1e9;
                for k2 in -1..=1 {
                    let cc = c + 1200.0 * k2 as f64;
                    if !(-800.0..=700.0).contains(&cc) {
                        continue;
                    }
                    let dd = (cc - self.last_bass).abs();
                    if dd < bd {
                        bd = dd;
                        best = cc;
                    }
                }
                c = best;
            }
            self.last_bass = c;
            self.has_last_bass = true;
            if o.nb < MAXB {
                let anchor = s == 0 || s == 8;
                let acc = if ghost {
                    0.38
                } else if anchor {
                    1.0
                } else if tok[s] == b'O' {
                    1.15
                } else if s % 4 == 0 {
                    0.95
                } else if s % 2 == 0 {
                    0.9
                } else {
                    0.82
                };
                let v = ((112.0 * acc + 0.5) as i32).min(127);
                let gate = if industrial {
                    1.0
                } else if ghost {
                    0.35 / g as f64
                } else if anchor {
                    1.0 - 0.25 * f.bfunk
                } else {
                    1.0 - 0.45 * f.bfunk
                };
                let nudge = if self.human { (if anchor { 0.0 } else { 12.0 }) + self.genre_shift(s as i32) } else { 0.0 };
                o.bass[o.nb] = BNote { step: s as u8, len: if industrial { 16 } else { g as u8 }, vel: v as u8, cents: c, nudge, gate };
                o.nb += 1;
            }
        }
    }

    // ---- the keyboard player -----------------------------------------------------------------------------------
    fn comp(&mut self, sc: &Scale, o: &mut BandBar, bass_steps: u32) {
        let f = FEEL[self.kit];
        let mut tones = [0.0; 5];
        let nt = self.chord_cents(sc, &mut tones);
        let len = if f.ring != 0 { 4 } else { 2 };
        let nxc = if self.cm_cur >= 0 { self.cm_root_cents(self.cm_next as usize) } else { cents_deg(sc, self.next) };
        let mut r = Mb(self.salt ^ self.bar.wrapping_mul(40503) ^ kit_hash(self.kit));
        if self.bar % 4 == 3 {
            let mut s = tones;
            for a in 1..nt {
                let mut c = a;
                while c > 0 && s[c - 1] > s[c] {
                    s.swap(c, c - 1);
                    c -= 1;
                }
            }
            let pos = [0, 2, 4, 6, 9, 12];
            let run = [s[0], s[1 % nt], s[2 % nt], s[nt - 1] + 1200.0, s[2 % nt], s[1 % nt]];
            for i in 0..6 {
                let a = 0.55 + r.next() * 0.25;
                push_c(o, pos[i], run[i], a, 2);
            }
            push_c(o, 15, nxc, 0.7, 2);
            return;
        }
        let mut rc = Mb(self.salt ^ self.bar.wrapping_mul(2654435761) ^ kit_hash(self.kit));
        let hits = gen_comp(&f, &mut rc, bass_steps);
        let inv = if nt > 0 { (self.bar % nt as u32) as usize } else { 0 };
        let mut v = [0.0; 5];
        for i in 0..nt {
            v[i] = if i + inv < nt { tones[i + inv] } else { tones[i + inv - nt] + 1200.0 };
        }
        let x = r.next();
        let tot = f.artic[0] + f.artic[1] + f.artic[2];
        let pick = x * if tot > 0.0 { tot } else { 1.0 };
        let mode = if pick < f.artic[0] {
            0
        } else if pick < f.artic[0] + f.artic[1] {
            1
        } else {
            2
        };
        if mode == 1 {
            let d = r.next();
            let mut seq = [0.0; 8];
            let mut ns = 0;
            if d < 0.38 {
                for &t in v.iter().take(nt) {
                    seq[ns] = t;
                    ns += 1;
                }
            } else if d < 0.72 {
                for i in (0..nt).rev() {
                    seq[ns] = v[i];
                    ns += 1;
                }
            } else {
                for &t in v.iter().take(nt) {
                    seq[ns] = t;
                    ns += 1;
                }
                if nt >= 3 {
                    for i in (1..=nt - 2).rev() {
                        seq[ns] = v[i];
                        ns += 1;
                    }
                }
            }
            let mut ks = hits;
            if f.arp_fill != 0 && r.next() < 0.55 {
                ks = 0x5555;
            }
            let mut i = 0;
            for s in 0..16 {
                if (ks >> s) & 1 != 0 {
                    let a = 0.42 + r.next() * 0.26;
                    push_c(o, s, seq[i % ns], a, 2);
                    i += 1;
                }
            }
        } else if mode == 2 {
            let mut i = 0;
            for s in 0..16 {
                if (hits >> s) & 1 != 0 {
                    if i == 0 {
                        let a = 0.62 + r.next() * 0.18;
                        push_c(o, s, v[0], a, len);
                    } else {
                        for &vt in v.iter().take(nt).skip(1) {
                            let a = 0.40 + r.next() * 0.22;
                            push_c(o, s, vt, a, len);
                        }
                    }
                    i += 1;
                }
            }
        } else {
            for s in 0..16 {
                if (hits >> s) & 1 != 0 {
                    let a = 0.45 + r.next() * 0.3;
                    for &vt in v.iter().take(nt) {
                        push_c(o, s, vt, a, len);
                    }
                }
            }
        }
        if r.next() < f.push && self.next != self.chord && (hits >> 14) & 1 == 0 {
            push_c(o, 14, nxc, 0.5, 2);
        }
    }

    /// plan the next bar (advances the harmony one bar)
    pub fn next_bar(&mut self, sc: &Scale, o: &mut BandBar) {
        o.nd = 0;
        o.nb = 0;
        o.nc = 0;
        self.advance_harmony(sc, o);
        self.drums(o);
        self.bass(sc, o);
        let mut bass_steps = 0u32;
        for (i, &t) in self.bass_tok.iter().enumerate() {
            if t != 0 {
                bass_steps |= 1 << i;
            }
        }
        self.comp(sc, o, bass_steps);
        if self.human {
            for i in 0..o.nc {
                let s = o.comp[i].step as i32;
                o.comp[i].nudge = (if s % 2 == 1 { 0.025 * self.step_ms } else { 0.0 }) + self.genre_shift(s);
            }
        }
        self.bar += 1;
    }
}

fn pick_onsets(w: &[u8; 16], n: i32, r: &mut Mb, avoid: u32, dodge: f64, out: &mut [u8; 16]) -> usize {
    let mut pi = [0usize; 16];
    let mut pw = [0f64; 16];
    let mut m = 0;
    let keep = 1.0 - 0.9 * dodge;
    for i in 0..16 {
        if w[i] > 0 {
            pi[m] = i;
            pw[m] = w[i] as f64 * if (avoid >> i) & 1 != 0 { keep } else { 1.0 };
            m += 1;
        }
    }
    let mut no = 0;
    let mut k = 0;
    while k < n && m > 0 {
        let mut tot = 0.0;
        for &p in pw.iter().take(m) {
            tot += p;
        }
        let mut x = r.next() * tot;
        let mut i = 0;
        while i < m {
            x -= pw[i];
            if x <= 0.0 {
                break;
            }
            i += 1;
        }
        if i >= m {
            i = m - 1;
        }
        out[no] = pi[i] as u8;
        no += 1;
        while i < m - 1 {
            pi[i] = pi[i + 1];
            pw[i] = pw[i + 1];
            i += 1;
        }
        m -= 1;
        k += 1;
    }
    for a in 1..no {
        let mut c = a;
        while c > 0 && out[c - 1] > out[c] {
            out.swap(c, c - 1);
            c -= 1;
        }
    }
    no
}

fn gen_comp(f: &Feel, r: &mut Mb, avoid: u32) -> u32 {
    let mut on = [0u8; 16];
    let mut hits = 0u32;
    if r.next() < f.seed_odds {
        let s = (r.next() * f.nseeds as f64) as usize;
        for i in 0..f.seed_n[s] as usize {
            hits |= 1 << f.seeds[s][i];
        }
        if hits.count_ones() > 2 && r.next() < f.dodge {
            let clash = hits & avoid & !1u32;
            let nc = clash.count_ones();
            if nc > 0 {
                let mut pick = (r.next() * nc as f64) as i32;
                for i in 0..16 {
                    if (clash >> i) & 1 != 0 {
                        if pick == 0 {
                            hits &= !(1 << i);
                            break;
                        }
                        pick -= 1;
                    }
                }
            }
        }
        if r.next() < 0.35 && pick_onsets(&f.w, 1, r, avoid, f.dodge, &mut on) == 1 {
            hits |= 1 << on[0];
        }
        return hits;
    }
    let n = f.density[0] as i32 + (r.next() * (f.density[1] as i32 - f.density[0] as i32 + 1) as f64) as i32;
    let n = pick_onsets(&f.w, n, r, avoid, f.dodge, &mut on);
    for &o in on.iter().take(n) {
        hits |= 1 << o;
    }
    if hits != 0 {
        hits
    } else {
        1
    }
}

fn gen_bass(f: &Feel, r: &mut Mb, tok: &mut [u8; 16]) {
    let mut on = [0u8; 16];
    *tok = [0; 16];
    tok[0] = b'R';
    let mut n = f.bdensity[0] as i32 + (r.next() * (f.bdensity[1] as i32 - f.bdensity[0] as i32 + 1) as f64) as i32 - 1;
    if n < 1 {
        n = 1;
    }
    let no = pick_onsets(&f.bw, n, r, 0, 0.5, &mut on);
    for &oi in on.iter().take(no) {
        if oi == 0 {
            continue;
        }
        let x = r.next();
        tok[oi as usize] = if x < f.boct {
            b'O'
        } else if x < f.boct + 0.34 {
            b'F'
        } else if x < f.boct + 0.5 {
            b'T'
        } else {
            b'R'
        };
    }
    if f.bfunk > 0.0 {
        for k in 1..16 {
            if tok[k] == b'R' && k & 1 == 1 {
                if r.next() < f.bfunk * 0.4 {
                    tok[k] = b'O';
                }
            } else if tok[k] == 0 && (k == 15 || tok[k + 1] != 0) && r.next() < f.bfunk * 0.55 {
                tok[k] = b'g';
            }
        }
    }
}

fn push_c(o: &mut BandBar, step: i32, cents: f64, a: f64, len: u8) {
    if o.nc >= MAXC || step > 15 {
        return;
    }
    let v = ((a * 127.0 + 0.5) as i32).clamp(1, 127);
    o.comp[o.nc] = BNote { step: step as u8, len, vel: v as u8, cents, nudge: 0.0, gate: 1.0 };
    o.nc += 1;
}
fn push_dk(o: &mut BandBar, step: i32, note: u8, a: f64, kind: u8, nudge: f64) {
    if o.nd >= MAXD {
        return;
    }
    let a = a.min(1.9);
    let v = ((a * 96.0 + 0.5) as i32).clamp(1, 127);
    o.drum[o.nd] = DHit { step: step as u8, note, vel: v as u8, kind, nudge, amp: a };
    o.nd += 1;
}

#[cfg(test)]
mod tests;
