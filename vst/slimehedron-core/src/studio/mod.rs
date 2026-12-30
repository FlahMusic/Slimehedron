//! Studio mode as an engine (spec _docs/specs/2026-12-09-vst3-studio): the site's studio, run on a host's clock.
//!
//! One `Studio` holds the tank, the band, the step sequencer, every voice and the whole mix, and `process()` makes one
//! block of stereo audio. The routing is the site's `initAudio` (index.html), bus for bus:
//!
//! ```text
//!  melody voices -> melBus (triangle x mixer) ----------------------------+-> master (x VOL_REF) -> masterFilt (LP 14k)
//!        \-> melEcho -> ping-pong delay -> dlyWet ------------------------|      -> masterHP (HP 20)
//!  bass -> duck (the kick) -> bandEQ (+3.5 dB at 120) -> bandMix --------+                 |
//!  chords (plucks) -> padBus (mixer) -------------------------------------+                 v
//!  drums -> drumBus -> glue comp -> body EQ -> presence dip -> kit trim ---------------> slimeEQ -> slimeComp -> tape
//!  sends: mel .17, band .20, pads .26, drums .09 -> HP 380 -> the room -> x .85 -> masterFilt     -> outVol -> limiter
//!                                                                                                 -> the .891 ceiling
//! ```
//! Times are seconds on the engine's own clock (`now`, which only moves forward); the host's song position maps onto it
//! every block. Scheduling looks `LOOK` ahead, as the site's conductor does, so a drum played 6 ms early or a hit
//! nudged before its 16th still starts on time.

pub mod meter;
pub mod midiout;
pub mod range;
pub mod ring;
pub mod seq;
pub mod tones;
pub mod voices;

use crate::band::{self, tables::NKITS, Band, BandBar};
use crate::music::scales::{Scale, SCALES};
use crate::rng::Rng;
use crate::tank::{drawn::Drawing, sing::Chord, Clock, Tank, TankSettings, CX, CY, DRAWN, FIXED, R};
use std::sync::Arc;
use crate::web::fx::{Compressor, Convolver, DelayLine, Shaper};
use crate::web::{db_gain, pan_gains, BqType, Biq, NoiseBuf};
use seq::Seq;
use voices::{Bass, Drum, Lead, LeadSound, Piece, Pluck, KIT_DB, BASS_TRIM};

pub const LOOK: f64 = 0.06;
pub const VOL_REF: f64 = 0.4675;
const MASTER_LIFT_DB: f64 = 5.0;
const LIM_MAKEUP_DB: f64 = 4.6;
const BASS_DB: f64 = -7.5;
const DRUM_LEAD_S: f64 = 0.006;
const NLEAD: usize = 40;
const NPLUCK: usize = 64;
const NBASS: usize = 8;
const NDRUM: usize = 64;
/// how long the wreckage stays after a burst (the site's BURST_MS)
const BURST_S: f64 = 6.0;
pub const SEED_MAX: usize = 6;
/// the most samples one process call renders (the plugin splits bigger host blocks)
pub const MAXBLOCK: usize = 2048;

/// One mixer strip (the site's MIX): a level, mute and solo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Track {
    pub v: f64,
    pub m: bool,
    pub s: bool,
}
impl Default for Track {
    fn default() -> Self {
        Track { v: 1.0, m: false, s: false }
    }
}
pub const MEL: usize = 0;
pub const DRUMS: usize = 1;
pub const BASS: usize = 2;
pub const CHORDS: usize = 3;

/// The sound-shaping settings the slime wobbles (MODS): which have been touched by hand this slime session
pub mod touched {
    pub const SUB: u32 = 1;
    pub const CUT: u32 = 2;
    pub const FENV: u32 = 4;
    pub const ATK: u32 = 8;
    pub const DEC: u32 = 16;
    pub const SUS: u32 = 32;
    pub const REL: u32 = 64;
    pub const CHAOS: u32 = 128;
    pub const SWING: u32 = 256;
}

/// Everything a person sets in studio (the site's S, MIX, SEQ, CHORD_MODE, the kit). The plugin's parameters and saved
/// state map onto this.
#[derive(Debug, Clone)]
pub struct Settings {
    /// the key, as a MIDI note (the site's S.root, 52..64 after a key move)
    pub root: f64,
    pub scale: usize,
    pub octs: i32,
    pub walls: usize,
    pub spin: f64,
    pub chaos: f64,
    pub swing: f64,
    pub quantize: bool,
    pub div: f64,
    pub vel_rand: bool,
    pub vel_fix: u8,
    pub vel_min: u8,
    pub vel_max: u8,
    pub kit: usize,
    pub drums_on: bool,
    pub band_on: bool,
    pub slime: bool,
    pub auto_notes: bool,
    pub chord_bars: i32,
    pub human: bool,
    pub vol: f64,
    pub dly: f64,
    pub dly_fb: f64,
    pub warm: f64,
    /// the triangle mixer: melody, drums, band (they sum to 1)
    pub w_m: f64,
    pub w_d: f64,
    pub w_k: f64,
    pub bp_mix: f64,
    pub mix: [Track; 4],
    pub lead: LeadSound,
    /// a progression a person picked: -1 none, else a chart index for the scale (chart_for)
    pub chart: i32,
    /// a person's drum pattern: on, and a bit per 16th per lane (band::PLANES lanes)
    pub pat_on: bool,
    pub pat: [u16; band::PLANES],
    pub seq: Seq,
    /// MODS: settings a hand has moved this slime session (the slime leaves them alone)
    pub touched: u32,
    /// a solid instead of the flat shape (0 none, else tank::SOLIDS[i - 1])
    pub solid: u8,
    /// an impossible shape (0 none, else tank::IMPS[i - 1]: Mobius strip, Klein bottle, torus, Penrose stairs)
    pub imp: u8,
    /// the space: 0 auto (the slime mixes portal or curved in on a new shape), 1 normal, 2 portal, 3 curved
    pub space: u8,
    /// studio's step grid (replaces the rhythm's pattern when on)
    pub grid: band::Grid,
    /// 4/4 as the 12/8 shuffle (the site's S.triplet): the drums on triplet 8ths
    pub triplet: bool,
    /// the meter: 0 follows the DAW's time signature, else one of `meter::FIXED` (index - 1), bars counted from the song's start
    pub meter: u8,
    /// MIDI out's tuning: `midiout::MODES` (rounded, MPE, MTS-ESP) and MPE's bend range in semitones
    pub midi_tune: u8,
    pub mpe_range: u8,
    /// the drums' speed (the site's drumFeel): 0 normal, 1 double time, 2 half time
    pub feel: u8,
    /// the drums' feel (band::GROOVE_NAMES) and the performance pad
    pub groove: u8,
    pub pad_x: f64,
    pub pad_y: f64,
    /// what a person drew (ADR 0023), whether it is the tank now, and whether the scale is its own notes
    pub drawing: Option<Arc<Drawing>>,
    pub draw_on: bool,
    pub draw_own: bool,
    /// separate outs: each part leaves on an output of its own (`Studio::stems`), the main output keeps the echo and the room
    pub split: bool,
    /// the sources dragged onto knobs, and the wobble's length (`ring::WOBBLES`)
    pub rings: ring::Rings,
    pub wobble: u8,
    /// the bass: round, or the reese and how fast its two saws beat (0..1, `ring::beat_hz`)
    pub reese: bool,
    pub beat: f64,
    /// where the echo, the room and the warmth work: the low and the high end of each, 0..1 (`range::hz`)
    pub fx_lo: [f64; range::NFX],
    pub fx_hi: [f64; range::NFX],
}

impl Settings {
    /// The drawing, when it is the tank.
    pub fn drawn(&self) -> Option<&Arc<Drawing>> { self.drawing.as_ref().filter(|_| self.draw_on) }
    pub fn scale_now(&self) -> &'static Scale {
        match self.drawn() {
            Some(d) if self.draw_own => d.scale,
            _ => &SCALES[self.scale.min(SCALES.len() - 1)],
        }
    }
    /// (solid, impossible shape) as picked: a drawing stands in for both
    fn shape_now(&self) -> (u8, u8) { if self.drawn().is_some() { (0, DRAWN) } else { (self.solid, self.imp.min(4)) } }
}

impl Default for Settings {
    /// studio as it opens, with the slime on (the site's S, studio's defaults)
    fn default() -> Self {
        let lead = LeadSound { atk: 0.0, dec: 0.15, sus: 0.18, rel: 0.28, fenv: 0.30, ..LeadSound::default() };
        Settings {
            root: 60.0,
            scale: scale_index("major"),
            octs: 2,
            walls: 6,
            spin: 0.0,
            chaos: 0.12,
            swing: 0.15,
            quantize: true,
            div: 0.0625,
            vel_rand: true,
            vel_fix: 100,
            vel_min: 12,
            vel_max: 94,
            kit: 0,
            drums_on: true,
            band_on: true,
            slime: true,
            auto_notes: true,
            chord_bars: 2,
            human: true,
            vol: VOL_REF,
            dly: 0.0,
            dly_fb: 0.2,
            warm: 0.3,
            w_m: 0.34,
            w_d: 0.33,
            w_k: 0.33,
            bp_mix: 0.5,
            mix: [Track::default(); 4],
            lead,
            chart: -1,
            pat_on: false,
            pat: [0; band::PLANES],
            seq: Seq::default(),
            touched: 0,
            solid: 0,
            imp: 0,
            space: 0,
            grid: band::Grid::default(),
            triplet: false,
            meter: 0,
            midi_tune: 0,
            mpe_range: 48,
            feel: 0,
            groove: 0,
            pad_x: 0.5,
            pad_y: 0.5,
            drawing: None,
            draw_on: false,
            draw_own: false,
            split: false,
            rings: ring::Rings::default(),
            wobble: 2,
            reese: false,
            beat: 0.5,
            fx_lo: [0.0; range::NFX],
            fx_hi: [1.0; range::NFX],
        }
    }
}

pub fn scale_index(id: &str) -> usize {
    SCALES.iter().position(|s| s.id == id).unwrap_or(1)
}

/// The host's clock for one block.
#[derive(Debug, Clone, Copy)]
pub struct Transport {
    pub playing: bool,
    pub bpm: f64,
    /// the song position at the block's first sample, in quarter notes
    pub beat: f64,
    pub tsig_num: u32,
    pub tsig_den: u32,
    /// where the bar the block is in starts, in quarter notes, and its number (0 = the song's first bar); NAN when the
    /// host does not say (the bars are then counted from beat 0 in the meter it says now)
    pub bar_beat: f64,
    pub bar_no: i64,
}
impl Default for Transport {
    fn default() -> Self {
        Transport { playing: false, bpm: 80.0, beat: 0.0, tsig_num: 4, tsig_den: 4, bar_beat: f64::NAN, bar_no: 0 }
    }
}

/// A note from the host's MIDI in, at a sample inside the block.
#[derive(Debug, Clone, Copy)]
pub enum InEv {
    NoteOn { at: usize, key: u8, vel: f32 },
    NoteOff { at: usize, key: u8 },
    /// the sustain pedal, the pitch wheel (-1..1: two semitones each way), the mod wheel (0..1: vibrato)
    Pedal { at: usize, on: bool },
    /// every key and the pedal up
    AllOff { at: usize },
    Bend(f32),
    Mod(f32),
}
impl InEv {
    /// Its sample in the block (a wheel moves at the block's start; the pitch glides there).
    pub fn at(&self) -> usize {
        match *self { InEv::NoteOn { at, .. } | InEv::NoteOff { at, .. } | InEv::Pedal { at, .. } | InEv::AllOff { at } => at, _ => 0 }
    }
    /// The same event, `by` samples earlier (a long host block rendered in pieces).
    pub fn sooner(self, by: usize) -> InEv {
        match self {
            InEv::NoteOn { at, key, vel } => InEv::NoteOn { at: at.saturating_sub(by), key, vel },
            InEv::NoteOff { at, key } => InEv::NoteOff { at: at.saturating_sub(by), key },
            InEv::Pedal { at, on } => InEv::Pedal { at: at.saturating_sub(by), on },
            InEv::AllOff { at } => InEv::AllOff { at: at.saturating_sub(by) },
            e => e,
        }
    }
}

/// A note as it was played, for the MIDI a person drags out of the window: `take` is the engine's own beat count, which only
/// moves forward and keeps its place in the bar when the DAW loops.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Played {
    pub take: f64,
    /// the part (CH_MEL, CH_DRUM, CH_BASS, CH_CHORD)
    pub part: u8,
    pub key: f64,
    pub vel: u8,
    pub on: bool,
}

/// How long the tank goes on by itself after a hand touched it while the DAW is stopped.
pub const FREE_S: f64 = 12.0;

/// A message for the host's MIDI out: a note (each part on its own channel: melody 1, drums 2, bass 3, chords 4; in MPE
/// the pitched notes on member channels 2..15, the drums on 16), or with `raw` set any other message (a pitch bend, a
/// controller; the note fields are then empty). See `midiout`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OutEv {
    pub at: usize,
    pub ch: u8,
    pub key: u8,
    pub vel: u8,
    pub on: bool,
    /// a pitched note-on's exact frequency (MTS-ESP tunes `key` to it); 0 otherwise
    pub hz: f32,
    pub raw: Option<[u8; 3]>,
}

pub const CH_MEL: u8 = 1;
pub const CH_DRUM: u8 = 2;
pub const CH_BASS: u8 = 3;
pub const CH_CHORD: u8 = 4;

/// What the window draws: the engine's state after a block (copied out by the plugin, never on the audio path's lock)
#[derive(Debug, Clone, Default)]
pub struct View {
    pub walls: Vec<[f32; 6]>, // ax ay bx by flash broken(0/1)
    /// each wall's middle (a curved wall's arc bows through it)
    pub mids: Vec<[f32; 2]>,
    /// curved space: the disk's radius on screen (0 otherwise)
    pub disk: f32,
    /// an impossible shape (0 none, else 1..4), and its seams: ax ay bx by, glued partner, flipped (0/1)
    pub imp: u8,
    pub seams: Vec<[f32; 6]>,
    /// a solid's faces turned by rot: each face's corners (x, y relative to the middle, z in px), degree and flash
    pub faces: Vec<(Vec<[f32; 3]>, i32, f32)>,
    /// total degrees (for a face's colour)
    pub td: i32,
    pub balls: Vec<[f32; 3]>, // x y z
    pub drops: Vec<[f32; 3]>,
    pub fill: f32,
    pub rot: f32,
    pub root: f32,
    pub chord: i32,
    pub next: i32,
    /// the sounding chord's root as a pitch class, its third minor (3 semitones) or not, and the next chord's root
    pub chord_pc: i32,
    pub chord_minor: bool,
    pub next_pc: i32,
    pub bar: i64,
    pub step: i64,
    pub playing: bool,
    /// 0..1: how far through the burst's wreckage (0 when the shape is whole)
    pub burst: f32,
    /// the seeds' places (tank pixels)
    pub seeds: Vec<[f32; 2]>,
    /// the wormholes (portal space): x, y (tank px), radius, the wall's normal x, y; empty when none
    pub worms: Vec<[f32; 7]>,

    pub seq_lit: i32,
    pub level: [f32; 4],
    /// where the next step falls in its bar, and the bar's steps (the DAW's bar lines, the meter as it plays)
    pub in_bar: i64,
    pub spb: i64,
    pub meter: [u32; 2],
    pub bpm: f32,
    /// the engine skipped its last block as silence (stopped, nothing ringing)
    pub asleep: bool,
    /// the keys sounding now (a bit a MIDI key), and whether the tank is playing by itself with the DAW stopped
    pub keys: [u64; 2],
    pub free: bool,
    /// where the rings' sources stand, 0..1
    pub src: [f32; ring::NSRC],
}

struct Stereo {
    l: Biq,
    r: Biq,
}
impl Stereo {
    fn new(sr: f64, k: BqType, f: f64, q: f64, db: f64) -> Stereo {
        Stereo { l: Biq::new(sr, k, f, q).with_gain(db), r: Biq::new(sr, k, f, q).with_gain(db) }
    }
    #[inline]
    fn tick(&mut self, l: f64, r: f64, now: f64) -> (f64, f64) {
        (self.l.tick(l, now), self.r.tick(r, now))
    }
}

/// EACH PART IN ITS OWN SPACE (mix pass, Flah 2026-12-30): the melody was nearly the whole mix, all of it at 200 to 500 Hz. It gives up its
/// bottom and some of its body, and gets its brightness back; the bass, the drums and the chords come up to it, each clear of the others.
/// The November rule holds: drums 6 LU or more under the melody (bossa and jazz 9), bass 3 to 10 under (the chip kit's a hair more).
/// Measured on seven moods against 93 of Flah's own tracks (examples/clips.rs, tests/balance.rs).
struct PartEq { m: [Stereo; 3], mg: f64, b: Biq, bg: f64, c: [Biq; 2], cg: f64, d: [Stereo; 2], dg: f64 }
impl PartEq {
    fn new(sr: f64) -> PartEq {
        PartEq {
            m: [Stereo::new(sr, BqType::Highpass, 90.0, -3.0, 0.0), Stereo::new(sr, BqType::Peaking, 320.0, 0.7, -4.5), Stereo::new(sr, BqType::Highshelf, 2500.0, 0.0, 2.0)],
            mg: db_gain(-1.0),
            b: Biq::new(sr, BqType::Peaking, 350.0, 0.7).with_gain(-4.0), bg: db_gain(2.5),
            c: [Biq::new(sr, BqType::Highpass, 220.0, -3.0), Biq::new(sr, BqType::Peaking, 2200.0, 0.7).with_gain(3.0)], cg: db_gain(2.5),
            d: [Stereo::new(sr, BqType::Peaking, 62.0, 0.9, 2.0), Stereo::new(sr, BqType::Peaking, 3800.0, 0.8, 4.0)], dg: db_gain(0.5),
        }
    }
    #[inline]
    fn melody(&mut self, l: f64, r: f64, now: f64) -> (f64, f64) { let (mut l, mut r) = (l * self.mg, r * self.mg); for f in self.m.iter_mut() { (l, r) = f.tick(l, r, now); } (l, r) }
    #[inline]
    fn bass(&mut self, x: f64, now: f64) -> f64 { self.b.tick(x * self.bg, now) }
    #[inline]
    fn chords(&mut self, x: f64, now: f64) -> f64 { let y = self.c[0].tick(x * self.cg, now); self.c[1].tick(y, now) }
    #[inline]
    fn drums(&mut self, l: f64, r: f64, now: f64) -> (f64, f64) { let (l, r) = self.d[0].tick(l * self.dg, r * self.dg, now); self.d[1].tick(l, r, now) }
}

/// a one-pole glide toward a target (setTargetAtTime with a fixed time constant)
#[derive(Clone, Copy)]
struct Glide {
    v: f64,
    k: f64,
    /// its own speed, and the one it takes while a ring moves what it follows (10 ms, or the ring's reach would be ironed out)
    own: f64,
    fast: f64,
}
impl Glide {
    fn new(v: f64, tau: f64, sr: f64) -> Glide {
        let k = 1.0 - (-1.0 / (tau * sr)).exp();
        Glide { v, k, own: k, fast: 1.0 - (-1.0 / (0.01 * sr)).exp() }
    }
    fn ringed(&mut self, on: bool) {
        self.k = if on { self.fast } else { self.own };
    }
    #[inline]
    fn to(&mut self, t: f64) -> f64 {
        self.v += (t - self.v) * self.k;
        self.v
    }
}

/// The site's makeRoomIR: each octave of noise decaying at its own rate (a 1.3 s room, the top dying first), 16 ms
/// of pre-delay, eight early reflections, independent left and right.
pub fn room_ir(sr: f64, seed: u64) -> [Vec<f32>; 2] {
    const RT: [(f64, f64); 8] = [(125.0, 1.6), (250.0, 1.5), (500.0, 1.4), (1000.0, 1.3), (2000.0, 1.0), (4000.0, 0.75), (8000.0, 0.5), (16000.0, 0.35)];
    let mut rng = Rng::new(seed);
    let pre = 0.016;
    let len = (sr * (pre + 1.05 * 1.6)).round() as usize;
    let p0 = (sr * pre).round() as usize;
    let fade = sr * 0.004;
    let mut out = [vec![0f32; len], vec![0f32; len]];
    for d in out.iter_mut() {
        for &(fc, rt) in RT.iter() {
            if fc >= sr * 0.45 {
                continue;
            }
            let w = 2.0 * std::f64::consts::PI * fc / sr;
            let al = w.sin() / (2.0 * 1.41);
            let a0 = 1.0 + al;
            let (b0, b2, a1, a2) = (al / a0, -al / a0, -2.0 * w.cos() / a0, (1.0 - al) / a0);
            let (mut x1, mut x2, mut y1, mut y2, mut u1, mut u2, mut v1, mut v2) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
            let mut bd = vec![0f64; len];
            for i in p0..len {
                let t = (i - p0) as f64 / sr;
                let x = rng.next_f32() as f64 * 2.0 - 1.0;
                let y = b0 * x + b2 * x2 - a1 * y1 - a2 * y2;
                x2 = x1;
                x1 = x;
                y2 = y1;
                y1 = y;
                let v = b0 * y + b2 * u2 - a1 * v1 - a2 * v2;
                u2 = u1;
                u1 = y;
                v2 = v1;
                v1 = v;
                bd[i] = v * (-6.908 * t / rt).exp() * ((i - p0) as f64 / fade).min(1.0);
            }
            let e: f64 = bd.iter().map(|q| q * q).sum();
            let sc = (rt * fc / 1000.0 / (e / sr + 1e-20)).sqrt() * 0.01;
            for i in p0..len {
                d[i] += (bd[i] * sc) as f32;
            }
        }
        for _ in 0..8 {
            let t = 0.005 + rng.next_f32() as f64 * 0.055;
            let i = p0 + (t * sr).round() as usize;
            if i < len {
                let s = if rng.next_f32() < 0.5 { -1.0 } else { 1.0 };
                d[i] += (s * 0.5 * (-t / 0.05).exp() * 0.35) as f32;
            }
        }
    }
    out
}

/// keyJourneyBars: a key move about every 90 s, on an 8-bar phrase, 16..64 bars
pub fn key_journey_bars(bpm: f64, steps_per_bar: f64) -> u32 {
    let mut sec = steps_per_bar * 60.0 / bpm.max(1.0) / 4.0;
    if !(sec > 0.05 && sec < 30.0) {
        sec = 4.0 * 60.0 / bpm.max(1.0);
    }
    let want = ((90.0 / sec / 8.0).round() * 8.0) as i64;
    want.clamp(16, 64) as u32
}

fn c3(x: f64) -> f64 {
    (x * 3.0).min(1.0)
}

/// the odd meters' skeletons (the site's PATTERNS): lo = kick, mid = snare, hi = the pulse; steps a bar
pub struct Studio {
    sr: f64,
    /// studio's settings; after changing them, set `dirty` (or call `changed()`)
    pub s: Settings,
    pub dirty: bool,
    hit_buf: Vec<(crate::tank::Hit, f64)>,
    applied: Settings,
    rng: Rng,
    seed: u64,
    noise1: NoiseBuf,
    noise2: NoiseBuf,
    leads: Vec<Lead>,
    plucks: Vec<Pluck>,
    basses: Vec<Bass>,
    drums: Vec<Drum>,
    pub band: Band,
    plan: BandBar,
    plan_bar: i64,
    pub tank: Tank,
    // the clock
    now: f64,
    playing: bool,
    beat0: f64,
    t_block: f64,
    bpm: f64,
    next_step: i64,
    next_tick: f64,
    steps_per_bar: i64,
    last_bass_f: Option<f64>,
    root_now: f64,
    key_pinned: bool,
    slime_was: bool,
    held: Vec<(u8, f64)>,
    hand: Vec<(u8, f64)>,
    /// (time, part channel, exact key, velocity, on)
    midi_q: Vec<(f64, u8, f64, u8, bool)>,
    mo: midiout::MidiOut,
    mods_t: f64,
    lead_eff: LeadSound,
    /// what the rings are doing now, and the melody's sound with them on it
    src: ring::Sources,
    lead_now: LeadSound,
    beat_now: f64,
    eq: PartEq,
    fx: [range::Range; range::NFX],
    /// the warmth's bracket: what is outside it goes round the tape, through the tape at rest (and each part's own copy, separate outs)
    tape_by: [[Shaper; 2]; 2],
    tape_by_dry: [DelayLine; 2],
    tape_by_tone: Stereo,
    tape_by_left: usize,
    stem_by: [(range::Range, Stereo); 4],
    chaos_eff: f64,
    swing_eff: f64,
    // the mix
    duck: crate::web::Param,
    band_eq: Biq,
    g_mel: Glide,
    g_echo: Glide,
    g_bass: Glide,
    g_pad: Glide,
    g_drum: Glide,
    g_trim: Glide,
    g_out: Glide,
    g_dly: Glide,
    g_tdry: Glide,
    g_twet: Glide,
    g_tdrive: Glide,
    g_hiss: Glide,
    g_seq: Glide,
    g_sratio: Glide,
    g_seq_eq: Glide,
    drum_comp: Compressor,
    drum_eq: Stereo,
    drum_pres: Stereo,
    dly_l: DelayLine,
    dly_r: DelayLine,
    dly_lp: Biq,
    rvb_pre: Stereo,
    room: Convolver,
    master_filt: Stereo,
    master_hp: Stereo,
    slime_eq: Stereo,
    slime_comp: Compressor,
    tape_sh: [Shaper; 2],
    tape_tone: Stereo,
    /// the dry side waits for the saturator's oversampling filters (the site's dry/wet split is in phase)
    tape_dry: [DelayLine; 2],
    hiss_lp: Biq,
    hiss_pos: usize,
    lim: Compressor,
    clip: [Shaper; 2],
    pub level: [f32; 4],
    seq_lit: i32,
    /// the shape the tank has now (a burst reforms it into a new one; a shape picked by hand stays)
    /// seeds a hand planted (hold to loop): where, and where in the bar (beats, to the half beat); at most SEED_MAX
    seeds: Vec<(f64, f64, f64)>,
    cur_walls: usize,
    cur_solid: u8,
    /// the space the tank has now: 1 normal, 2 portal, 3 curved
    cur_space: u8,
    /// the impossible shape the tank has now (0 none)
    cur_imp: u8,
    /// the wall the next melody note is struck on (a drawn tank's walls each have their own ring)
    wall_hit: Option<usize>,
    /// the meter's steps a bar (16 for 4/4) and the grid the conductor counts in (triplets, speed)
    meter_spb: i64,
    pub meter: meter::Meter,
    /// the step (16ths from beat 0, in the grid's steps) where bar number `anchor_bar` starts: the DAW's bar lines
    anchor_step: i64,
    anchor_bar: i64,
    /// the host's bar at the last block (beat it starts on, its number)
    bar_ref: (f64, i64),
    grid_key: (bool, u8),
    shape_pinned: bool,
    prev_walls: usize,
    /// the burst: when it happened (the wreckage stays BURST_S, then the next shape forms)
    burst_at: Option<f64>,
    /// The slime's level as the sound hears it: the fill, glided over 0.45 s (the web's slimeEar). The low-pass, the echo, the
    /// room and every new note's envelope follow this one number, also while the slime pours out of a burst.
    slime_ear: f64,
    /// The slime's low-pass now, Hz, and the melody's room send.
    wash_lp: f64,
    g_room: Glide,
    pressure: u32,
    slime_bars: u64,
    /// time spent (seconds, summed): scheduling, voices, buses and effects (benchmarks read it)
    pub prof: [f64; 3],
    /// samples in a row the output has been under -120 dB; stopped with nothing ringing, the engine sleeps
    quiet: usize,
    asleep: bool,
    bus: [Vec<f64>; 7],
    /// the parts alone (melody, drums, bass, chords; left, right), written when `Settings::split` is on
    pub stems: [[Vec<f32>; 2]; 4],
    stem_fx: [[Stereo; 4]; 4],
    /// the stems wait as long as the main output's look-ahead takes, so all five line up
    stem_wait: Vec<[f32; 8]>,
    stem_at: usize,
    g_split: Glide,
    /// the wheels and the pedal (MIDI in)
    wheel: f64,
    modw: f64,
    pedal: bool,
    /// a hand touched the tank while the DAW is stopped: it plays on by itself until then
    free_until: f64,
    free_was: bool,
    /// every note as it was played (the plugin takes them after each block), and the beats played so far
    pub played: Vec<Played>,
    pub take: f64,
    /// `take` less the DAW's beat, since the last jump
    take_off: f64,
    /// the keys sounding now, melody and hands (a bit a MIDI key: the window's keyboard)
    keys_now: [u64; 2],
}

/// The stems' level: what the master chain gives a whole song (its makeup less its squeeze, measured 4.73), less 3 dB so no part
/// alone goes over full scale (`the_parts_alone_add_up_to_the_mix`). The echo and the room left alone on the main output are
/// quiet, so the chain would lift them by its whole makeup (11.5): SPLIT_FX puts them back where they sit in the mix.
const STEM_GAIN: f64 = 3.35;
const SPLIT_FX: f64 = 3.35 / 11.5;
/// A part alone has no limiter after it: up to 0.8 it is left as it is, over that it bends and never reaches full scale. (Some songs'
/// melodies peaked at 1.38 for a few samples: 8 seeds, 24 s each, 2026-12-30.)
fn ceiling(v: f32) -> f32 {
    let a = v.abs();
    if a <= 0.8 { v } else { v.signum() * (0.8 + 0.19 * ((a - 0.8) / 0.19).tanh()) }
}

impl Studio {
    pub fn new(sr: f64, seed: u64) -> Studio {
        let s = Settings::default();
        let ir = room_ir(sr, seed ^ 0x2007);
        let ts = Self::tank_settings(&s, s.walls, s.solid, s.imp, Self::space_of(s.space), s.swing, s.chaos);
        let mut st = Studio {
            sr,
            dirty: false,
            hit_buf: Vec::with_capacity(128),
            applied: s.clone(),
            rng: Rng::new(seed ^ 0x51),
            seed,
            noise1: NoiseBuf::new(sr, 1.0, seed ^ 0x11),
            noise2: NoiseBuf::new(sr, 2.0, seed ^ 0x22),
            leads: (0..NLEAD).map(|_| Lead::idle(sr)).collect(),
            plucks: (0..NPLUCK).map(|_| Pluck::idle(sr)).collect(),
            basses: (0..NBASS).map(|_| Bass::idle(sr)).collect(),
            drums: (0..NDRUM).map(|_| Drum::idle(sr)).collect(),
            band: Band::new(s.kit, (seed as u32) ^ 0x5EED),
            plan: BandBar::default(),
            plan_bar: -1,
            tank: Tank::new(ts, seed),
            now: 0.0,
            playing: false,
            beat0: 0.0,
            t_block: 0.0,
            bpm: 80.0,
            next_step: 0,
            next_tick: 0.0,
            steps_per_bar: 16,
            last_bass_f: None,
            root_now: s.root,
            key_pinned: false,
            slime_was: s.slime,
            held: Vec::with_capacity(32),
            hand: Vec::with_capacity(32),
            midi_q: Vec::with_capacity(512),
            mo: midiout::MidiOut::default(),
            mods_t: 0.0,
            lead_eff: s.lead,
            src: ring::Sources::new(seed),
            lead_now: s.lead,
            beat_now: s.beat,
            eq: PartEq::new(sr),
            fx: std::array::from_fn(|_| range::Range::new(sr)),
            tape_by: std::array::from_fn(|_| std::array::from_fn(|_| Shaper::new(Shaper::tanh_curve(2.2)))),
            tape_by_dry: std::array::from_fn(|_| DelayLine::new(sr, 0.01)),
            tape_by_tone: Stereo::new(sr, BqType::Lowpass, 18000.0, 0.7, 0.0),
            tape_by_left: 0,
            stem_by: std::array::from_fn(|_| (range::Range::new(sr), Stereo::new(sr, BqType::Lowpass, 18000.0, 0.7, 0.0))),
            chaos_eff: s.chaos,
            swing_eff: s.swing,
            duck: crate::web::Param::new(1.0),
            band_eq: Biq::new(sr, BqType::Peaking, 120.0, 0.8).with_gain(3.5),
            g_mel: Glide::new(1.0, 0.09, sr),
            g_echo: Glide::new(1.0, 0.09, sr),
            g_bass: Glide::new(1.0, 0.09, sr),
            g_pad: Glide::new(1.0, 0.09, sr),
            g_drum: Glide::new(1.0, 0.09, sr),
            g_trim: Glide::new(1.0, 0.09, sr),
            g_out: Glide::new(1.0, 0.05, sr),
            g_dly: Glide::new(0.0, 0.09, sr),
            g_tdry: Glide::new(1.0, 0.12, sr),
            g_twet: Glide::new(0.3, 0.12, sr),
            g_tdrive: Glide::new(1.5, 0.12, sr),
            g_hiss: Glide::new(0.0, 0.6, sr),
            g_seq: Glide::new(0.0, 0.2, sr),
            g_sratio: Glide::new(1.0, 0.2, sr),
            g_seq_eq: Glide::new(0.0, 0.2, sr),
            drum_comp: Compressor::new(sr, -16.0, 8.0, 3.2, 0.004, 0.12),
            drum_eq: Stereo::new(sr, BqType::Peaking, 180.0, 0.7, 2.2),
            drum_pres: Stereo::new(sr, BqType::Peaking, 3800.0, 0.8, -8.5),
            dly_l: DelayLine::new(sr, 2.0),
            dly_r: DelayLine::new(sr, 2.0),
            dly_lp: Biq::new(sr, BqType::Lowpass, 3500.0, 0.5),
            rvb_pre: Stereo::new(sr, BqType::Highpass, 380.0, 1.0, 0.0),
            room: Convolver::new([&ir[0], &ir[1]], sr),
            master_filt: Stereo::new(sr, BqType::Lowpass, 14000.0, 0.5, 0.0),
            master_hp: Stereo::new(sr, BqType::Highpass, 20.0, 0.6, 0.0),
            slime_eq: Stereo::new(sr, BqType::Highshelf, 3800.0, 1.0, 0.0),
            slime_comp: Compressor::new(sr, 0.0, 6.0, 1.0, 0.012, 0.25),
            tape_sh: [Shaper::new(Shaper::tanh_curve(2.2)), Shaper::new(Shaper::tanh_curve(2.2))],
            tape_tone: Stereo::new(sr, BqType::Lowpass, 18000.0, 0.7, 0.0),
            tape_dry: [DelayLine::new(sr, 0.01), DelayLine::new(sr, 0.01)],
            hiss_lp: Biq::new(sr, BqType::Lowpass, 3200.0, 0.5),
            hiss_pos: 0,
            lim: Compressor::new(sr, -8.5, 0.0, 16.0, 0.003, 0.25),
            clip: [Shaper::new(Shaper::clamp_curve(0.891)), Shaper::new(Shaper::clamp_curve(0.891))],
            level: [0.0; 4],
            seq_lit: -1,
            seeds: Vec::with_capacity(8),
            cur_walls: s.walls,
            cur_solid: s.shape_now().0,
            cur_space: Self::space_of(s.space),
            cur_imp: s.shape_now().1,
            wall_hit: None,
            meter_spb: 16,
            meter: meter::Meter::new(4, 4),
            anchor_step: 0,
            anchor_bar: 0,
            bar_ref: (f64::NAN, 0),
            grid_key: (false, 0),
            shape_pinned: false,
            prev_walls: s.walls,
            burst_at: None,
            slime_ear: 0.0,
            wash_lp: 14000.0,
            g_room: Glide::new(0.17, 0.2, sr),
            pressure: 0,
            slime_bars: 0,
            prof: [0.0; 3],
            quiet: 0,
            asleep: false,
            bus: [vec![0.0; MAXBLOCK], vec![0.0; MAXBLOCK], vec![0.0; MAXBLOCK], vec![0.0; MAXBLOCK], vec![0.0; MAXBLOCK], vec![0.0; MAXBLOCK], vec![0.0; MAXBLOCK]],
            stems: std::array::from_fn(|_| [vec![0.0; MAXBLOCK], vec![0.0; MAXBLOCK]]),
            stem_fx: std::array::from_fn(|_| [Stereo::new(sr, BqType::Lowpass, 14000.0, 0.5, 0.0), Stereo::new(sr, BqType::Highpass, 20.0, 0.6, 0.0),
                Stereo::new(sr, BqType::Highshelf, 3800.0, 1.0, 0.0), Stereo::new(sr, BqType::Lowpass, 18000.0, 0.7, 0.0)]),
            stem_wait: Vec::new(),
            stem_at: 0,
            g_split: Glide::new(if s.split { 1.0 } else { 0.0 }, 0.02, sr),
            wheel: 0.0,
            modw: 0.0,
            pedal: false,
            free_until: -1.0,
            free_was: false,
            played: Vec::with_capacity(1024),
            take: 0.0,
            take_off: 0.0,
            keys_now: [0; 2],
            s,
        };
        st.stem_wait = vec![[0.0; 8]; st.latency().max(1)];
        st.apply_settings(true);
        st.tank.set_goo_deferred(true); // the goo's work spread over the blocks (process)
        st
    }

    /// Samples between a note's time and its sound at the output (report to the host): the slime compressor's and the
    /// limiter's look-ahead (as in the browser) and the tape and the ceiling's oversampling.
    pub fn latency(&self) -> usize {
        (self.slime_comp.latency() + self.lim.latency()) + (self.tape_sh[0].latency() + self.clip[0].latency()).round() as usize
    }
    /// the space a setting asks for now (auto starts normal; the slime rolls one at each new shape)
    fn space_of(pick: u8) -> u8 {
        match pick {
            2 => 2,
            3 => 3,
            _ => 1,
        }
    }
    /// grid steps a beat: 16ths (4), triplet 8ths (3), doubled or halved by the feel (4/4 only for the triplets)
    fn steps_per_beat(&self) -> f64 {
        let base = if self.triplet_now() { 3.0 } else { 4.0 };
        base * match self.s.feel {
            1 => 2.0,
            2 => 0.5,
            _ => 1.0,
        }
    }
    fn triplet_now(&self) -> bool {
        self.s.triplet && self.meter.four()
    }
    /// the settings were changed: carry them in at the next block
    pub fn changed(&mut self) {
        self.dirty = true;
    }
    /// the tempo the engine last ran at
    pub fn bpm(&self) -> f64 {
        self.bpm
    }
    pub fn sample_rate(&self) -> f64 {
        self.sr
    }
    /// the key as it is now (the key journey moves it)
    pub fn root(&self) -> f64 {
        self.root_now
    }
    pub fn scale(&self) -> &'static Scale {
        self.s.scale_now()
    }
    /// A key picked by hand: it stays (the journey stops until the slime is switched off and on again).
    pub fn pin_key(&mut self, root: f64) {
        self.s.root = root;
        self.root_now = root;
        self.key_pinned = true;
    }

    /// `space`: 1 normal, 2 portal, 3 curved (a solid too: its holes on its faces, or the hyperbolic ball)
    fn tank_settings(s: &Settings, walls: usize, solid: u8, imp: u8, space: u8, swing: f64, chaos: f64) -> TankSettings {
        // an impossible shape is its own space and no solid; a solid is no impossible shape
        let (imp, solid) = if imp > 0 && solid == 0 { (imp.min(DRAWN), 0) } else { (0, solid) };
        let space = if imp > 0 { 1 } else { space };
        TankSettings {
            imp,
            solid,
            portal: space == 2,
            curved: space == 3,
            walls,
            scale: s.scale_now(),
            octs: s.octs.clamp(1, 4),
            div: s.div,
            swing,
            quantize: s.quantize,
            spin: s.spin,
            chaos,
            vel_rand: s.vel_rand,
            vel_fix: s.vel_fix,
            vel_min: s.vel_min,
            vel_max: s.vel_max,
            auto_notes: s.auto_notes && s.slime,
        }
    }

    /// Settings changed since the last block: carry them into the tank, the band and the mix.
    fn apply_settings(&mut self, force: bool) {
        let s = self.s.clone();
        let a = &self.applied;
        if force || s.root != a.root {
            self.root_now = s.root;
        }
        if s.slime && !self.slime_was {
            self.key_pinned = false;
            self.s.touched = 0;
        }
        if s.slime && !self.slime_was {
            self.shape_pinned = false;
        }
        self.slime_was = s.slime;
        if !force && (s.walls != a.walls || s.solid != a.solid || s.imp != a.imp || (s.drawn().is_some() && s.drawn() != a.drawn())) {
            // a shape picked by hand stays through every burst, until the slime is switched on again
            self.shape_pinned = true;
            self.cur_walls = s.walls;
            (self.cur_solid, self.cur_imp) = s.shape_now();
            self.burst_at = None;
        }
        else if !force && s.drawn().is_none() && a.drawn().is_some() {
            // back to shapes: they move on by themselves again
            self.shape_pinned = false;
            self.cur_walls = s.walls;
            (self.cur_solid, self.cur_imp) = s.shape_now();
        }
        if force {
            self.cur_walls = s.walls;
            (self.cur_solid, self.cur_imp) = s.shape_now();
        }
        if force || s.space != a.space {
            self.cur_space = Self::space_of(s.space);
        }
        let ts = Self::tank_settings(&s, self.cur_walls, self.cur_solid, self.cur_imp, self.cur_space, self.swing_eff, self.chaos_eff);
        self.tank.set_drawing(s.drawing.clone());
        self.tank.set_settings(ts);
        if force || s.kit != a.kit {
            self.band.set_kit(s.kit % NKITS);
        }
        self.band.chord_bars = s.chord_bars.clamp(1, 8);
        self.band.human = s.human;
        if force || s.chart != a.chart || !std::ptr::eq(s.scale_now(), a.scale_now()) {
            if s.chart >= 0 {
                let sc = self.scale();
                let k = band::chart_for(sc, s.chart);
                self.band.cm_chart(k, sc, 1);
            } else {
                self.band.cm_clear();
            }
        }
        self.band.pat_on = s.pat_on;
        self.band.pat = s.pat;
        self.band.groove = s.groove.min(6);
        self.band.grid = s.grid.clone();
        self.band.pad_x = s.pad_x.clamp(0.0, 1.0);
        self.band.pad_y = s.pad_y.clamp(0.0, 1.0);
        self.applied = s;
    }

    fn free<T>(pool: &mut [T], busy: impl Fn(&T) -> bool, start_of: impl Fn(&T) -> f64) -> usize {
        // a free voice, else the one that started longest ago
        let mut best = 0;
        let mut bt = f64::INFINITY;
        for (i, v) in pool.iter().enumerate() {
            if !busy(v) {
                return i;
            }
            let t = start_of(v);
            if t < bt {
                bt = t;
                best = i;
            }
        }
        best
    }

    fn freq(&self, cents: f64) -> f64 {
        440.0 * 2f64.powf((self.root_now + cents / 100.0 - 69.0) / 12.0)
    }
    fn track_gain(&self, k: usize) -> f64 {
        let m = &self.s.mix;
        let any_solo = m.iter().any(|t| t.s);
        let t = m[k];
        if any_solo && !t.s {
            return 0.0;
        }
        if t.m && !t.s {
            return 0.0;
        }
        t.v
    }
    fn mod_level(&self) -> f64 {
        self.slime_ear
    }
    /// One physics tick of it.
    fn slime_ear_tick(&mut self) {
        let m = (self.tank.goo().fill() / 0.9).min(1.0);
        self.slime_ear += (m - self.slime_ear) * (1.0 - (-FIXED / 450.0).exp());
        if (m - self.slime_ear).abs() < 1e-4 { self.slime_ear = m; }
    }
    fn midi_at(&mut self, t: f64, ch: u8, key: f64, vel: f64, dur: f64) {
        let k = key.clamp(0.0, 127.0);
        let v = vel.round().clamp(1.0, 127.0) as u8;
        if self.midi_q.len() + 2 <= self.midi_q.capacity() {
            self.midi_q.push((t, ch, k, v, true));
            self.midi_q.push((t + dur.max(0.01), ch, k, 0, false));
        }
    }

    /// playSynth for a note the tank, the sequencer or a hand made
    pub fn play_lead(&mut self, cents: f64, vel: f64, imp: f64, hold: Option<f64>, firm: bool, at: f64, pan: f64) {
        let wall = self.wall_hit.take();
        let busy = self.leads.iter().filter(|v| v.sounding(self.now) && v.key < 0).count(); // (held keys and the pedal's never hush the tank)
        if busy > 32 {
            return;
        }
        let i = Self::free(&mut self.leads, |v| v.sounding(at.min(self.now)), |v| v.claim());
        let f = self.freq(cents);
        let ff = self.mod_level();
        let nl = self.noise1.d.len();
        let sound = self.lead_now;
        self.src.hit(vel);
        // a drawn tank rings with its own sound, whoever plays it: the wall that was struck, or its longest
        let skin = self.tank.drawn().map(|d| (d.clone(), wall.unwrap_or(d.belly)));
        self.leads[i].start(self.sr, &sound, f, vel, imp, hold, firm, at, pan, ff, busy, &mut self.rng, nl, skin);
        self.midi_at(at, CH_MEL, self.root_now + cents / 100.0, vel, hold.unwrap_or(0.18).max(0.1));
    }

    fn play_drum(&mut self, p: Piece, t: f64, a: f64) {
        let kit = self.s.kit % NKITS;
        // the MIDI says the hit you hear, at the true time; the sound goes DRUM_LEAD_S early (the glue's look-ahead)
        self.midi_at(t, CH_DRUM, p.gm() as f64, (90.0 * a).min(127.0), 0.15);
        let a = a * db_gain(voices::piece_db(kit, p));
        let ts = if t - DRUM_LEAD_S >= self.now { t - DRUM_LEAD_S } else { t };
        if p == Piece::H || p == Piece::O {
            for d in self.drums.iter_mut() {
                d.choke(ts);
            }
        }
        let i = Self::free(&mut self.drums, |d| d.on, |d| d.t);
        let nl = self.noise2.d.len();
        let root = self.root_now;
        self.drums[i].start(p, ts, a, kit, root, &mut self.rng, nl);
        if p == Piece::K && self.s.band_on && self.s.w_d > 0.02 && self.track_gain(DRUMS) > 0.0 {
            self.duck.restart_at(ts);
            self.duck.set(0.7, ts).lin(1.0, ts + 0.12);
        }
    }

    fn bass_root_midi(&self) -> f64 {
        let mut r = self.root_now - 12.0;
        while r > 51.0 {
            r -= 12.0;
        }
        while r < 40.0 {
            r += 12.0;
        }
        r
    }
    fn play_bass(&mut self, cents: f64, t: f64, hum: f64, dur: f64) {
        let f = 440.0 * 2f64.powf((self.bass_root_midi() + cents / 100.0 - 69.0) / 12.0);
        let v = 0.17 * BASS_TRIM * hum * ((1.0 - self.s.bp_mix) * 2.0).min(1.0);
        let i = Self::free(&mut self.basses, |b| b.on, |_| 0.0);
        let last = self.last_bass_f;
        self.basses[i].start(self.sr, f, v.max(1e-6), t, dur, last);
        if self.s.reese { self.basses[i].reese(self.sr, ring::beat_hz(self.beat_now)); }
        self.last_bass_f = Some(f);
        self.midi_at(t, CH_BASS, self.bass_root_midi() + cents / 100.0, 96.0, (dur * 0.95).max(0.2));
    }
    fn play_pluck(&mut self, cents: f64, t: f64, vel: f64) {
        let i = Self::free(&mut self.plucks, |p| p.on, |_| 0.0);
        let f0 = self.freq(cents);
        self.plucks[i].start(self.sr, f0, t, vel, true);
        self.midi_at(t, CH_CHORD, self.root_now + cents / 100.0, 70.0 * vel, 0.13 * 0.9);
    }

    /// step `k` of the song (a 16th from beat 0) at time `t`: the conductor (the site's drumSchedule)
    fn conduct(&mut self, k: i64, t: f64) {
        let spb = self.steps_per_bar;
        let bar = self.anchor_bar + (k - self.anchor_step).div_euclid(spb);
        let in_bar = (k - self.anchor_step).rem_euclid(spb);
        let sd = 60.0 / self.bpm / self.steps_per_beat();
        let sc = self.scale();
        if in_bar == 0 || self.plan_bar != bar {
            // the harmony brain, always (even with the band off): one plan a bar
            self.band.step_ms = sd * 1000.0;
            self.band.bpm = self.bpm;
            self.band.swmod = if self.s.slime { 0.5 + 0.5 * (self.now * 0.08).sin() } else { 0.6 };
            self.band.journey = if self.s.slime && !self.key_pinned && self.band.cm_n == 0 { key_journey_bars(self.bpm, spb as f64) } else { 0 };
            self.band.hand_deg = self.hand_deg();
            let mut plan = std::mem::take(&mut self.plan);
            self.band.next_bar(sc, &mut plan);
            self.plan = plan;
            self.plan_bar = bar;
            if self.plan.key_moved {
                let step = if self.rng.next_f32() < 0.5 { 7.0 } else { -7.0 };
                let mut nr = self.root_now + step;
                while nr < 52.0 {
                    nr += 12.0;
                }
                while nr > 64.0 {
                    nr -= 12.0;
                }
                self.root_now = nr;
            }
            let ear = |next: bool, d: i32| match self.band.chart_tones(next) { Some((c, n)) => Chord::exact(c, n), None => Chord::of(sc, d) };
            let (now, next) = (ear(false, self.plan.chord), ear(true, self.plan.next));
            self.tank.bar_ahead(t * 1000.0, spb as f64 / self.steps_per_beat(), self.plan.chord, now, next);
            if self.s.slime && self.burst_at.is_none() {
                self.slime_bars += 1;
                if self.slime_bars % 128 == 0 {
                    self.start_burst(t);
                }
            }
        }
        let s16 = self.meter.four() && !self.triplet_now();
        if self.triplet_now() {
            // THE SHUFFLE (the site's triplet grid): "ting -- ting-a", the hat skipping the middle triplet; kick 1 and 3,
            // snare 2 and 4, a soft pickup into the phrase; the bass from the plan, no comp (it is a 16th player)
            let hum = 1.0 + (self.rng.next_f32() as f64 * 2.0 - 1.0) * 0.08;
            let bar_i = bar.rem_euclid(4);
            if self.s.drums_on {
                let (vl, vm, vh) = kit_lmh(self.s.kit);
                let sub = in_bar % 3;
                if sub == 0 {
                    self.play_drum(vh, t, (if in_bar == 0 { 1.15 } else { 0.92 }) * hum);
                } else if sub == 2 {
                    self.play_drum(vh, t, 0.6 * hum);
                }
                if in_bar == 0 {
                    self.play_drum(vl, t, (if bar_i == 0 { 1.3 } else { 1.12 }) * hum);
                }
                if in_bar == 6 {
                    self.play_drum(vl, t, 0.95 * hum);
                }
                if in_bar == 3 || in_bar == 9 {
                    self.play_drum(vm, t, 1.1 * hum);
                }
                if bar_i == 3 && in_bar == 11 {
                    self.play_drum(vm, t, 0.55 * hum);
                }
            }
            if self.s.band_on {
                let plan = std::mem::take(&mut self.plan);
                for b in plan.bass().iter().filter(|b| b.step as i64 == in_bar) {
                    self.play_bass(b.cents, t, b.vel as f64 / 112.0, (b.len as f64 * sd * b.gate).max(sd));
                }
                self.plan = plan;
            }
        }
        // the band and the drums for this 16th
        if s16 {
            let plan = std::mem::take(&mut self.plan);
            if self.s.drums_on {
                for d in plan.drums().iter().filter(|d| d.step as i64 == in_bar) {
                    if let Some(p) = Piece::from_gm(d.note) {
                        self.play_drum(p, t + d.nudge / 1000.0, d.amp);
                    }
                }
            }
            if self.s.band_on {
                for b in plan.bass().iter().filter(|b| b.step as i64 == in_bar) {
                    let anchor = in_bar == 0 || in_bar == 8;
                    let hum = if anchor { 1.0 } else { 1.0 + (self.rng.next_f32() as f64 * 2.0 - 1.0) * 0.08 };
                    let dur = if b.len >= 16 { 16.0 * sd * 1.06 } else { b.len as f64 * sd * b.gate };
                    self.play_bass(b.cents, t + b.nudge / 1000.0, hum * b.vel as f64 / 112.0, dur);
                }
                for c in plan.comp().iter().filter(|c| c.step as i64 == in_bar) {
                    self.play_pluck(c.cents, t + c.nudge / 1000.0, c.vel as f64 / 127.0);
                }
            }
            self.plan = plan;
        } else if !self.triplet_now() {
            // any other meter: its skeleton on the kit's own voices (the site's drumSchedule, PATTERNS), the bass on the
            // meter's own figure, each note held to the next (BASSPAT)
            let m = self.meter;
            let hum = 1.0 + (self.rng.next_f32() as f64 * 2.0 - 1.0) * 0.08;
            if self.s.drums_on {
                let (vl, vm, vh) = kit_lmh(self.s.kit);
                if meter::Meter::has(m.lo, in_bar) {
                    self.play_drum(vl, t, (if in_bar == 0 { 1.3 } else { 1.05 }) * hum);
                }
                if meter::Meter::has(m.mid, in_bar) {
                    self.play_drum(vm, t, hum);
                }
                if meter::Meter::has(m.hi, in_bar) {
                    self.play_drum(vh, t, (if meter::Meter::has(m.acc, in_bar) { 1.1 } else { 0.8 }) * hum);
                }
                if bar.rem_euclid(4) == 3 && in_bar > spb - 4 {
                    self.play_drum(vm, t, (0.5 + (in_bar - (spb - 3)) as f64 * 0.15) * hum);
                }
            }
            if self.s.band_on {
                if let Some(tok) = m.bass.get(in_bar as usize).copied().flatten() {
                    let (deg, up) = match tok {
                        meter::Tok::Root => (self.plan.chord, 0.0),
                        meter::Tok::Fifth => (self.plan.chord + 4, 0.0),
                        meter::Tok::Octave => (self.plan.chord, 1200.0),
                    };
                    let anchor = in_bar == 0 || in_bar == 8;
                    let acc = if anchor { 1.0 } else if tok == meter::Tok::Octave { 1.15 } else if in_bar % 4 == 0 { 0.95 } else if in_bar % 2 == 0 { 0.9 } else { 0.82 };
                    let c = sc.cents_for_degree(deg) as f64 + up;
                    let len = m.bass_gap(in_bar) as f64 * sd;
                    self.play_bass(c, t + if anchor { 0.0 } else { 0.012 }, (if anchor { 1.0 } else { hum }) * acc, len);
                }
            }
        }
        // the seeds: each rings its spot once a bar, on the half beat it was planted on (the site's seedTick): the nearest
        // wall struck (it does not steer the band) and a ball dropped there
        if !self.seeds.is_empty() && in_bar % 2 == 0 {
            let here = in_bar as f64 / 4.0;
            for j in 0..self.seeds.len() {
                let (x, y, ph) = self.seeds[j];
                if (ph - here).abs() < 1e-6 {
                    let walls = self.tank.walls();
                    let mut best = (f64::INFINITY, usize::MAX);
                    for (i, w) in walls.iter().enumerate() {
                        let (ex, ey) = (w.bx - w.ax, w.by - w.ay);
                        let l2 = (ex * ex + ey * ey).max(1e-9);
                        let tt = (((x - w.ax) * ex + (y - w.ay) * ey) / l2).clamp(0.0, 1.0);
                        let d = (x - (w.ax + ex * tt)).hypot(y - (w.ay + ey * tt));
                        if d < best.0 {
                            best = (d, i);
                        }
                    }
                    if best.1 != usize::MAX {
                        let w = walls[best.1];
                        let pan = (((w.ax + w.bx) / 2.0 - CX) / R).clamp(-1.0, 1.0);
                        self.wall_hit = Some(best.1);
                        self.play_lead(w.cents, 0.7 * 127.0, 0.5, None, true, t, pan);
                    }
                    self.tank.drop_ball(x, y);
                }
            }
        }
        // the step sequencer rides the same clock
        if self.s.seq.on && in_bar.rem_euclid(self.s.seq.rate.max(1) as i64) == 0 {
            let chord = self.plan.chord;
            let mut seq = std::mem::take(&mut self.s.seq);
            let hits = seq.tick(chord, sd, &mut self.rng);
            self.seq_lit = seq.lit;
            for h in hits.iter().flatten() {
                let th = t + h.off;
                match h.what {
                    seq::What::Note(deg) => {
                        let c = seq::deg_cents(sc, deg);
                        self.play_lead(c, (h.vel * 127.0).round().max(1.0), 0.7, Some((h.len * 0.5).max(0.03)), true, th, 0.0);
                    }
                    seq::What::Drum(p) => self.play_drum(p, th, h.vel * 1.25),
                }
            }
            self.s.seq = seq;
        }
    }

    fn hand_deg(&mut self) -> i32 {
        // the chord of the notes a hand played in the last 1.6 s holds while it plays (the site's manualRoot)
        let now = self.now;
        self.hand.retain(|(_, t)| now - *t < 1.6);
        if self.hand.is_empty() {
            return -1;
        }
        let root = self.root_now.round() as i64;
        let mut pcs = [0u8; 32];
        let n = self.hand.len().min(32);
        for (i, (k, _)) in self.hand.iter().take(n).enumerate() {
            pcs[i] = ((*k as i64 - root).rem_euclid(12)) as u8;
        }
        band::hand_root(self.scale(), &pcs[..n])
    }

    /// the slime's MODS: the sound's knobs drift on slow sines (seconds a swing); a knob touched by hand is left alone
    fn mods(&mut self) {
        let base = self.s.lead;
        let mut l = base;
        let (mut chaos, mut swing) = (self.s.chaos, self.s.swing);
        if self.s.slime {
            let t = self.mods_t;
            let tg = |i: usize, rate: f64, c: f64, d: f64| c + (t * rate * std::f64::consts::TAU + i as f64 * 1.7).sin() * d;
            // a knob with a ring on it is a hand's: the slime leaves it to the ring
            let on = |k: ring::Knob, bit: u32| if self.s.rings.on(k) { bit } else { 0 };
            use ring::Knob::*;
            let tc = self.s.touched | on(Sub, touched::SUB) | on(Cutoff, touched::CUT) | on(Fenv, touched::FENV) | on(Attack, touched::ATK)
                | on(Decay, touched::DEC) | on(Sustain, touched::SUS) | on(Release, touched::REL);
            let pick = |bit: u32, own: f64, target: f64, map: f64| if tc & bit != 0 { own } else { target * map };
            l.sub = pick(touched::SUB, base.sub, tg(0, 0.025, 35.0, 22.0), 0.01);
            l.cut = pick(touched::CUT, base.cut, tg(1, 0.035, 62.0, 20.0), 0.01);
            l.fenv = pick(touched::FENV, base.fenv, tg(2, 0.03, 42.0, 24.0), 0.01);
            l.atk = pick(touched::ATK, base.atk, tg(3, 0.02, 4.0, 4.0), 0.015);
            l.dec = pick(touched::DEC, base.dec, tg(4, 0.025, 14.0, 8.0), 0.015);
            l.sus = pick(touched::SUS, base.sus, tg(5, 0.022, 22.0, 10.0), 0.01);
            l.rel = pick(touched::REL, base.rel, tg(6, 0.025, 18.0, 9.0), 0.02);
            chaos = pick(touched::CHAOS, chaos, tg(7, 0.02, 22.0, 14.0), 0.01);
            swing = pick(touched::SWING, swing, tg(8, 0.016, 22.0, 9.0), 0.01);
        }
        // a glide, as the site's sliders move toward their targets
        let k = 0.05;
        let g = |a: f64, b: f64| a + (b - a) * k;
        let e = &mut self.lead_eff;
        *e = LeadSound { sub: g(e.sub, l.sub), cut: g(e.cut, l.cut), fenv: g(e.fenv, l.fenv), atk: g(e.atk, l.atk), dec: g(e.dec, l.dec),
            sus: g(e.sus, l.sus), rel: g(e.rel, l.rel), ..l };
        self.chaos_eff = g(self.chaos_eff, chaos);
        self.swing_eff = g(self.swing_eff, swing);
        self.lead_now = self.lead_eff;
        if self.s.reese {
            let was = self.beat_now;
            self.beat_now = self.s.rings.at(ring::Knob::Beat, self.s.beat, &self.src.now);
            if self.beat_now != was { for b in self.basses.iter_mut().filter(|b| b.on) { b.beat(ring::beat_hz(self.beat_now)); } }
        }
        if !self.s.rings.any() { return; }
        let (q, src, e) = (self.s.rings, self.src.now, &mut self.lead_now);
        let turn = |k, v: f64, range: f64| if q.on(k) { q.at(k, v / range, &src) * range } else { v };
        use ring::Knob::*;
        e.sub = if q.on(Sub) { turn(Sub, e.sub, 1.0).max(1e-4) } else { e.sub }; // (never quite 0: the note needs one to move)
        e.atk = turn(Attack, e.atk, 1.5);
        e.dec = turn(Decay, e.dec, 1.5);
        e.sus = turn(Sustain, e.sus, 1.0);
        e.rel = turn(Release, e.rel, 2.0);
        e.cut = turn(Cutoff, e.cut, 1.0);
        e.res = turn(Resonance, e.res, 1.0);
        e.fenv = turn(Fenv, e.fenv, 1.0);
        // the notes already ringing move too
        for v in self.leads.iter_mut().filter(|v| v.on) {
            v.ride(q.on(Cutoff).then_some(e.cut), q.on(Resonance).then_some(e.res), q.on(Sub).then_some(e.sub));
        }
    }

    fn start_burst(&mut self, t: f64) {
        self.tank.burst();
        self.burst_at = Some(t);
        self.pressure = 0;
    }
    fn reform(&mut self) {
        // the next shape: a new one from the pool (never the same twice running), or the one picked by hand
        if self.s.slime && !self.shape_pinned && self.s.drawn().is_none() {
            // shapes as codes: 3..12 a flat shape, 100 + i a solid, 200 + i an impossible shape (the site's studio pool in
            // 3D: the polygons, the five seeds and the impossible shapes)
            let code = |w: usize, so: u8, im: u8| if im > 0 { 200 + im as usize } else if so > 0 { 100 + so as usize } else { w };
            let (cur, prev) = (code(self.cur_walls, self.cur_solid, self.cur_imp), self.prev_walls);
            let mut pick;
            loop {
                let r = (self.rng.next_f32() * 19.0) as usize;
                pick = if r < 10 { 3 + r } else if r < 15 { 100 + (r - 9) } else { 200 + (r - 14) };
                if pick != cur && pick != prev {
                    break;
                }
            }
            self.prev_walls = cur;
            self.cur_solid = 0;
            self.cur_imp = 0;
            if pick >= 200 {
                self.cur_imp = (pick - 200) as u8;
            } else if pick >= 100 {
                self.cur_solid = (pick - 100) as u8;
            } else {
                self.cur_walls = pick;
            }
        }
        // the space the next shape lands in (the site's rollSpace): one picked by hand holds; on auto, studio mixes portal
        // or curved in on about one new shape in three, and only while the slime is on (solids too: the site's rollSpace)
        self.cur_space = match self.s.space {
            0 => {
                if self.s.slime && self.cur_imp == 0 && self.rng.next_f32() < 1.0 / 3.0 {
                    let curved = self.rng.next_f32() >= 0.5;
                    if curved { 3 } else { 2 }
                } else {
                    1
                }
            }
            k => k.min(3),
        };
        {
            let ts = Self::tank_settings(&self.s, self.cur_walls, self.cur_solid, self.cur_imp, self.cur_space, self.swing_eff, self.chaos_eff);
            self.tank.set_settings(ts);
        }
        self.tank.reform(self.cur_walls);
        self.burst_at = None;
    }
    /// the shape the tank has now (its number of walls)
    pub fn walls_now(&self) -> usize {
        self.cur_walls
    }
    /// the solid the tank has now (0: a flat shape)
    pub fn solid_now(&self) -> u8 {
        self.cur_solid
    }
    /// The DAW jumped, stopped or started: forget what was scheduled ahead, restart the grid here.
    fn relocate(&mut self, beat: f64) {
        let now = self.now;
        for v in self.leads.iter_mut() {
            if v.on && v.start_time() > now {
                v.on = false;
            }
        }
        for v in self.plucks.iter_mut() {
            if v.on && v.start_time() > now {
                v.on = false;
            }
        }
        for v in self.basses.iter_mut() {
            if v.on && v.start_time() > now {
                v.on = false;
            }
        }
        for v in self.drums.iter_mut() {
            if v.on && v.t > now {
                v.on = false;
            }
        }
        self.midi_q.retain(|e| !e.4 || e.0 <= now);
        let spbt = self.steps_per_beat();
        self.next_step = (beat * spbt - 1e-6).ceil() as i64;
        self.grid_key = (self.s.triplet, self.s.feel);
        self.plan_bar = -1;
        // the bar lines: the DAW's (where its bar starts and its number), or every bar from beat 0 in this meter
        let (bb, bn) = self.bar_ref;
        if bb.is_finite() {
            self.anchor_step = (bb * spbt).round() as i64;
            self.anchor_bar = bn;
        } else {
            self.anchor_step = 0;
            self.anchor_bar = 0;
        }
        if beat.abs() < 1e-6 {
            // position 0: everything from the seed again, so a song renders the same twice
            let seed = self.seed;
            self.rng = Rng::new(seed ^ 0x51);
            self.band = Band::new(self.s.kit % NKITS, (seed as u32) ^ 0x5EED);
            self.cur_walls = self.s.walls;
            self.burst_at = None;
            self.pressure = 0;
            self.slime_ear = 0.0;
            self.slime_bars = 0;
            (self.cur_solid, self.cur_imp) = self.s.shape_now();
            self.cur_space = Self::space_of(self.s.space);
            self.tank = Tank::new(Self::tank_settings(&self.s, self.cur_walls, self.cur_solid, self.cur_imp, self.cur_space, self.s.swing, self.s.chaos), seed);
            self.tank.set_drawing(self.s.drawing.clone());
            self.tank.set_goo_deferred(true);
            self.lead_eff = self.s.lead;
            self.lead_now = self.s.lead;
            self.src = ring::Sources::new(self.seed);
            self.chaos_eff = self.s.chaos;
            self.swing_eff = self.s.swing;
            self.root_now = self.s.root;
            self.last_bass_f = None;
            self.s.seq.reset();
            self.apply_settings(true);
            self.next_step = 0;
        }
        // the tank's grid starts on the 16th line at or before here
        let sd_ms = 60000.0 / self.bpm / 4.0;
        let since = (beat * 4.0 - (beat * 4.0).floor()) * sd_ms;
        let _ = spbt;
        self.tank.relocate(self.now * 1000.0 - since);
        self.next_tick = self.now;
    }

    /// One block. `l` and `r` are written (not added to).
    pub fn process(&mut self, tr: &Transport, input: &[InEv], l: &mut [f32], r: &mut [f32], midi_out: &mut Vec<OutEv>) {
        let n = l.len().min(r.len()).min(MAXBLOCK);
        let sr = self.sr;
        let t0 = self.now;
        let t1 = t0 + n as f64 / sr;
        if self.dirty {
            self.dirty = false;
            self.apply_settings(false);
        }
        let bpm = if tr.bpm.is_finite() && tr.bpm > 1.0 { tr.bpm.clamp(20.0, 400.0) } else { 120.0 };
        // MIDI out's tuning changed: everything off, then the new way (MPE sends its zone)
        self.mo.switch(self.s.midi_tune, self.s.mpe_range, 0, midi_out);
        // the meter: the DAW's time signature (any n/2, n/4, n/8, n/16), or the one picked over it
        let (num, den) = match self.s.meter {
            0 => (tr.tsig_num.max(1), tr.tsig_den.max(1)),
            k => meter::FIXED[(k as usize - 1).min(meter::FIXED.len() - 1)],
        };
        let new_meter = if (num, den) == (self.meter.num, self.meter.den) { self.meter } else { meter::Meter::new(num, den) };
        let meter_moved = new_meter != self.meter;
        self.meter = new_meter;
        let spb = self.meter.steps;
        self.bar_ref = if self.s.meter == 0 && tr.bar_beat.is_finite() { (tr.bar_beat, tr.bar_no) } else { (f64::NAN, 0) };
        // where we are: a stop, a start, a jump?
        let expected = if self.playing { self.beat0 + (t0 - self.t_block) * self.bpm / 60.0 } else { f64::NAN };
        self.meter_spb = spb;
        // in triplets a 4/4 bar is 12 steps
        self.steps_per_bar = if self.triplet_now() { 12 } else { spb };
        if tr.playing {
            // a new grid (triplets, the speed or the meter changed while playing): pick the clock up from here, in the
            // new steps, on the DAW's bar line
            let regrid = self.playing && (self.grid_key != (self.s.triplet, self.s.feel) || meter_moved);
            let jumped = !self.playing || (tr.beat - expected).abs() > 0.05 || regrid;
            self.bpm = bpm;
            if !self.playing {
                // a start: the MPE zone again, at the top of what the DAW records
                self.mo.configure(0, midi_out);
            }
            if jumped {
                // the take goes on at the same place in the bar (a loop's second time round is the next bars of it)
                let len = (self.meter.num as f64 * 4.0 / self.meter.den as f64).max(0.25);
                let from = if tr.bar_beat.is_finite() && self.s.meter == 0 { tr.bar_beat } else { 0.0 };
                let at = (tr.beat - from).rem_euclid(len);
                // (a loop's end is a sample or so off the bar line: a hair past it is still on it, not a bar further on)
                self.take = ((self.take - at - 0.05) / len).ceil().max(0.0) * len + at;
                self.free_until = -1.0;
                self.take_off = self.take - tr.beat;
                self.playing = true;
                self.relocate(tr.beat);
            }
            self.take = tr.beat + self.take_off; // the DAW's own beat, through a tempo that moves
            self.beat0 = tr.beat;
            self.t_block = t0;
        } else if self.playing {
            self.playing = false;
            // stopped: what was scheduled ahead goes, the notes ringing now ring out; held MIDI notes end
            self.relocate(tr.beat);
            for e in self.midi_q.iter_mut() {
                if !e.4 {
                    e.0 = t0;
                }
            }
        }
        self.mods_t = t0;
        if self.s.rings.any() {
            let beat = if self.playing { tr.beat } else { t0 * bpm / 60.0 };
            self.src.step(beat, n as f64 / sr, self.s.wobble as usize, self.slime_ear);
        }
        self.mods();
        // MIDI in: a hand's notes sound now (never quantized) and steer the chords
        for ev in input {
            match *ev {
                InEv::NoteOn { at, key, vel } => {
                    let t = t0 + at.min(n) as f64 / sr;
                    let cents = (key as f64 - self.root_now) * 100.0;
                    let v = ((vel as f64) * 127.0).round().clamp(1.0, 127.0);
                    let i = Self::free(&mut self.leads, |v| v.sounding(t0), |v| v.claim());
                    let f = 440.0 * 2f64.powf((key as f64 - 69.0) / 12.0);
                    let ff = self.mod_level();
                    let nl = self.noise1.d.len();
                    let busy = self.leads.iter().filter(|v| v.sounding(t0)).count();
                    let sound = self.lead_now;
                    self.src.hit(v);
                    let skin = self.tank.drawn().map(|d| (d.clone(), d.belly));
                    self.leads[i].start(sr, &sound, f, v, 0.5, Some(voices::KEY_MAX_S), true, t, 0.0, ff, busy, &mut self.rng, nl, skin);
                    let bend = self.bend_cents();
                    self.leads[i].hold_key(key, bend);
                    let _ = cents;
                    self.light(key as f64, true);
                    self.held.push((key, t));
                    if self.hand.len() < 32 {
                        self.hand.push((key, t));
                    }
                }
                InEv::NoteOff { at, key } => {
                    self.held.retain(|(k, _)| *k != key);
                    self.light(key as f64, false);
                    let t = t0 + at.min(n) as f64 / sr;
                    for v in self.leads.iter_mut().filter(|v| v.on && v.key == key as i16) {
                        if self.pedal { v.pedal = true; } else { v.let_go(t); }
                    }
                }
                InEv::Pedal { at, on } => {
                    self.pedal = on;
                    if !on {
                        let t = t0 + at.min(n) as f64 / sr;
                        for v in self.leads.iter_mut().filter(|v| v.on && v.pedal) { v.let_go(t); }
                    }
                }
                InEv::AllOff { at } => {
                    let t = t0 + at.min(n) as f64 / sr;
                    self.pedal = false;
                    self.held.clear();
                    self.keys_now = [0; 2];
                    for v in self.leads.iter_mut().filter(|v| v.on && (v.key >= 0 || v.pedal)) { v.let_go(t); }
                }
                InEv::Bend(b) => self.wheel = (b as f64).clamp(-1.0, 1.0),
                InEv::Mod(m) => self.modw = (m as f64).clamp(0.0, 1.0),
            }
        }
        let bend = self.bend_cents();
        for v in self.leads.iter_mut().filter(|v| v.on && v.key >= 0) { v.bend = bend; }
        // THE TANK WITHOUT THE DAW: a touch while it is stopped plays, for a while; then the notes in the air go, gently
        let free = !self.playing && t0 < self.free_until;
        if free && !self.free_was {
            self.bpm = bpm;
            self.tank.relocate(t0 * 1000.0);
            self.next_tick = t0;
        } else if self.free_was && !free && !self.playing {
            self.tank.clear();
        }
        self.free_was = free;
        // asleep: stopped, no notes, nothing ringing for half a second (the room's tail, the echo, all under -120 dB):
        // the block is silence and costs nothing. Any note, a start or a ringing voice wakes it.
        let ringing = self.leads.iter().any(|v| v.on) || self.basses.iter().any(|v| v.on) || self.plucks.iter().any(|v| v.on) || self.drums.iter().any(|v| v.on);
        if !self.playing && !free && input.is_empty() && !ringing && self.midi_q.is_empty() && self.quiet as f64 >= 0.5 * sr {
            l[..n].fill(0.0);
            r[..n].fill(0.0);
            for v in self.level.iter_mut() {
                *v *= 0.8;
            }
            for s in self.stems.iter_mut().flatten() { s[..n].fill(0.0); }
            self.asleep = true;
            self.now = t1;
            return;
        }
        self.asleep = false;
        let pt0 = std::time::Instant::now();
        if self.playing {
            // the conductor, LOOK ahead
            loop {
                let tk = self.t_block + (self.next_step as f64 / self.steps_per_beat() - self.beat0) * 60.0 / self.bpm;
                if tk >= t1 + LOOK {
                    break;
                }
                self.conduct(self.next_step, tk);
                self.next_step += 1;
            }
        }
        if self.playing || free {
            // the tank, a 60 Hz tick at a time
            while self.next_tick < t1 {
                let clock = Clock { now_ms: self.next_tick * 1000.0, bpm: self.bpm, playing: true };
                self.hit_buf.clear();
                {
                    let hits = if free { self.tank.tick_by_hand(&clock) } else { self.tank.tick(&clock) };
                    for h in hits {
                        if self.hit_buf.len() < self.hit_buf.capacity() {
                            self.hit_buf.push((*h, 0.0));
                        }
                    }
                }
                let walls = self.tank.walls();
                for (h, pan) in self.hit_buf.iter_mut() {
                    *pan = match h.wall {
                        Some(w) if w < walls.len() => (((walls[w].ax + walls[w].bx) / 2.0 - CX) / R).clamp(-1.0, 1.0),
                        _ => 0.0,
                    };
                }
                for j in 0..self.hit_buf.len() {
                    let (h, pan) = self.hit_buf[j];
                    let at = (h.sound_ms / 1000.0).max(self.next_tick);
                    let shep = h.wall.is_some_and(|w| self.tank.walls().get(w).is_some_and(|e| e.shep));
                    if shep && !h.pane {
                        // a Penrose step: its loudest octave is THE note, the rest ring under it (the web's trigger)
                        let mut parts = [(0.0, 0.0); 8];
                        let n = crate::tank::shep_partials(h.cents, self.s.octs, &mut parts);
                        let vel = (h.vel as f64 * 0.8).round().max(1.0);
                        for (k, &(c, w)) in parts[..n].iter().enumerate() {
                            let v = if k == 0 { vel } else { (vel * w).round().max(1.0) };
                            self.play_lead(c, v, h.imp, None, false, at, pan);
                        }
                    } else {
                        self.wall_hit = h.wall;
                        self.play_lead(h.cents, h.vel as f64, h.imp, None, false, at, pan);
                    }
                }
                // a brimming tank bursts (the site's pressure: 40 ticks at 90 % full); 6 s later the next shape forms
                match self.burst_at {
                    None => {
                        if self.tank.goo().fill() >= 0.9 {
                            self.pressure += 1;
                        } else {
                            self.pressure = self.pressure.saturating_sub(2);
                        }
                        if self.pressure > 40 {
                            self.start_burst(self.next_tick);
                        }
                    }
                    Some(at) if self.next_tick - at >= BURST_S => self.reform(),
                    _ => {}
                }
                self.slime_ear_tick();
                self.next_tick += FIXED / 1000.0;
            }
            // the goo's work after its moves, spread over the blocks before the next tick (tank/goo.rs): this block
            // takes its share, so no one block carries a whole full tank's tick (1.2 ms, up to 4) on a small buffer
            let pend = self.tank.goo_pending();
            if pend > 0 {
                let blk = (t1 - t0).max(1e-9);
                let share = blk / ((self.next_tick - t1).max(0.0) + blk);
                self.tank.goo_work(((pend as f64 * share).ceil() as usize).max(1));
            }
        }
        self.prof[0] += pt0.elapsed().as_secs_f64();
        // the mix's targets for this block
        let tg_mel = c3(self.s.w_m) * self.track_gain(MEL);
        let tg_echo = self.track_gain(MEL);
        let bass_focus = ((self.s.w_k - 1.0 / 3.0) / (2.0 / 3.0)).clamp(0.0, 1.0);
        let tg_bass = c3(self.s.w_k) * self.track_gain(BASS) * db_gain(BASS_DB * (1.0 - bass_focus));
        let tg_pad = self.track_gain(CHORDS);
        let tg_drum = 0.88 * c3(self.s.w_d) * self.track_gain(DRUMS);
        let tg_trim = db_gain(KIT_DB[self.s.kit % NKITS]);
        let (rg, src) = (self.s.rings, self.src.now);
        let vol = if rg.on(ring::Knob::Volume) { rg.at(ring::Knob::Volume, self.s.vol / 0.85, &src) * 0.85 } else { self.s.vol };
        let tg_out = vol / VOL_REF * db_gain(MASTER_LIFT_DB - LIM_MAKEUP_DB);
        let w = rg.at(ring::Knob::Warmth, self.s.warm, &src);
        let (tg_tdry, tg_twet, tg_tdrive) = (1.0 - w * 0.55, 0.12 + w * 0.9, 1.0 + w * 1.7);
        let tone = 18000.0 - w * 13000.0;
        self.tape_tone.l.freq.value(tone);
        self.tape_tone.r.freq.value(tone);
        let tg_hiss = if self.playing { w * 0.0004 } else { 0.0 };
        let (tg_sthr, tg_sratio, tg_seq) = if self.s.slime { (-18.0, 3.0, -3.5) } else { (0.0, 1.0, 0.0) };
        let dly_t = 60.0 / self.bpm * 0.75;
        // THE WASH (the web's fillPhysics): the slime rises, the top closes (14 kHz -> 1.4), the echo and the room bloom; it
        // pours out, they open again. Never under what the person set; an echo turned off stays off.
        let (m, wash) = (self.slime_ear, self.slime_ear * self.slime_ear);
        let fb = self.s.dly_fb.max((self.s.dly_fb + wash * 0.12).min(0.26));
        let dly = if rg.on(ring::Knob::Echo) { rg.at(ring::Knob::Echo, (self.s.dly / 0.5).sqrt(), &src).powi(2) * 0.5 } else { self.s.dly };
        let wet = if dly > 0.0 { dly.max((dly + wash * 0.18).min(0.42)) } else { 0.0 };
        self.g_out.ringed(rg.on(ring::Knob::Volume));
        self.g_dly.ringed(rg.on(ring::Knob::Echo));
        for g in [&mut self.g_tdry, &mut self.g_twet, &mut self.g_tdrive] { g.ringed(rg.on(ring::Knob::Warmth)); }
        let tg_room = 0.17 + wash * 0.09;
        let lp = 14000.0 * 0.1f64.powf(m.powf(1.5));
        self.wash_lp += (lp - self.wash_lp) * (1.0 - (-(n as f64) / (0.15 * sr)).exp());
        if (self.wash_lp - lp).abs() < 1.0 { self.wash_lp = lp; }
        self.master_filt.l.freq.value(self.wash_lp);
        self.master_filt.r.freq.value(self.wash_lp);
        for (k, f) in self.fx.iter_mut().enumerate() { f.set(self.s.fx_lo[k], self.s.fx_hi[k]); }
        // (it runs on for 50 ms after the bracket opens: its tail rings out, and its two shapers end in step for the next time)
        self.tape_by_left = if self.fx[2].on() { (0.05 * sr) as usize } else { self.tape_by_left.saturating_sub(n) };
        let round_tape = self.tape_by_left > 0;
        let mut peaks = [0f32; 4];
        let noise1 = std::mem::take(&mut self.noise1);
        let noise2 = std::mem::take(&mut self.noise2);
        let pt1 = std::time::Instant::now();
        // pass 1: the voices, into the bus buffers
        for i in 0..n.min(MAXBLOCK) {
            let now = t0 + i as f64 / sr;
            let (mut ml, mut mr, mut echo) = (0.0, 0.0, 0.0);
            for v in self.leads.iter_mut() {
                if v.on {
                    let (a, b, e) = v.tick(now, &noise1);
                    ml += a;
                    mr += b;
                    echo += e;
                }
            }
            let mut bass = 0.0;
            for v in self.basses.iter_mut() {
                if v.on {
                    bass += v.tick(now);
                }
            }
            let mut pad = 0.0;
            for v in self.plucks.iter_mut() {
                if v.on {
                    pad += v.tick(now);
                }
            }
            let (mut dl, mut dr) = (0.0, 0.0);
            for v in self.drums.iter_mut() {
                if v.on {
                    let (a, b) = v.tick(now, &noise2);
                    dl += a;
                    dr += b;
                }
            }
            self.bus[0][i] = ml;
            self.bus[1][i] = mr;
            self.bus[2][i] = echo;
            self.bus[3][i] = bass;
            self.bus[4][i] = pad;
            self.bus[5][i] = dl;
            self.bus[6][i] = dr;
        }
        self.prof[1] += pt1.elapsed().as_secs_f64();
        let pt2 = std::time::Instant::now();
        // SEPARATE OUTS: each part's own copy of the master chain's filters (none of its squeezing: that is the mixer's job)
        let split = self.s.split;
        let tg_split = if split { 1.0 } else { 0.0 };
        let stems_on = split || self.g_split.v > 1e-4;
        if stems_on {
            for f in self.stem_fx.iter_mut() {
                for (k, hz) in [(0, self.wash_lp), (3, tone)] {
                    f[k].l.freq.value(hz);
                    f[k].r.freq.value(hz);
                }
            }
            for (f, _) in self.stem_by.iter_mut() { f.set(self.s.fx_lo[2], self.s.fx_hi[2]); }
        }
        // pass 2: the buses and the effects
        for i in 0..n.min(MAXBLOCK) {
            let now = t0 + i as f64 / sr;
            let (ml, mr, echo, bass, pad, dl, dr) = (self.bus[0][i], self.bus[1][i], self.bus[2][i], self.bus[3][i], self.bus[4][i], self.bus[5][i], self.bus[6][i]);
            // the buses
            let gm = self.g_mel.to(tg_mel);

            let (ml, mr) = self.eq.melody(ml * gm, mr * gm, now);
            let echo = echo * self.g_echo.to(tg_echo);
            let b = self.band_eq.tick(bass * self.duck.at(now), now) * self.g_bass.to(tg_bass);
            let b = self.eq.bass(b, now);
            let p = self.eq.chords(pad * self.g_pad.to(tg_pad), now);
            let gd = self.g_drum.to(tg_drum);
            let (cl, cr) = self.drum_comp.tick((dl * gd) as f32, (dr * gd) as f32);
            let (el, er) = self.drum_eq.tick(cl as f64, cr as f64, now);
            let (pl, pr) = self.drum_pres.tick(el, er, now);
            let trim = self.g_trim.to(tg_trim);
            let (dl, dr) = self.eq.drums(pl * trim, pr * trim, now);
            peaks[MEL] = peaks[MEL].max(ml.abs().max(mr.abs()) as f32);
            peaks[DRUMS] = peaks[DRUMS].max(dl.abs().max(dr.abs()) as f32);
            peaks[BASS] = peaks[BASS].max(b.abs() as f32);
            peaks[CHORDS] = peaks[CHORDS].max(p.abs() as f32);
            // the ping-pong echo: left, then right, every hop through the feedback, each a little darker
            let echo = self.fx[0].tick(echo, echo, now).0;
            let yl = self.dly_l.read(dly_t);
            let yr = self.dly_r.read(dly_t);
            let lp = self.dly_lp.tick(yl, now);
            self.dly_l.write(echo + yr * fb);
            self.dly_r.write(lp * fb);
            let gw = self.g_dly.to(wet);
            let (al, ar) = pan_gains(-0.8);
            let (bl, br) = pan_gains(0.8);
            let s2 = std::f64::consts::SQRT_2;
            let (wl, wr) = ((yl * s2 * al + yr * s2 * bl) * gw, (yl * s2 * ar + yr * s2 * br) * gw);
            // the room
            let rs = self.g_room.to(tg_room);
            let sl = ml * rs + b * 0.20 + p * 0.26 + dl * 0.09;
            let srr = mr * rs + b * 0.20 + p * 0.26 + dr * 0.09;
            let (sl, srr) = self.fx[1].tick(sl, srr, now);
            let (rl, rr) = self.rvb_pre.tick(sl, srr, now);
            let (vl, vr) = self.room.tick(rl, rr);
            // master
            let sp = if stems_on { self.g_split.to(tg_split) } else { 0.0 };
            let part = (1.0 - sp) * VOL_REF;
            let ms_l = (ml + b + p) * part + wl + vl * 0.85;
            let ms_r = (mr + b + p) * part + wr + vr * 0.85;
            let (fl, fr) = self.master_filt.tick(ms_l, ms_r, now);
            let (hl, hr) = self.master_hp.tick(fl, fr, now);
            let seq_g = self.g_seq_eq.to(tg_seq);
            self.slime_eq.l.set_gain(seq_g);
            self.slime_eq.r.set_gain(seq_g);
            let (ql, qr) = self.slime_eq.tick(hl + dl * (1.0 - sp), hr + dr * (1.0 - sp), now);
            self.slime_comp.threshold = self.g_seq.to(tg_sthr) as f32;
            self.slime_comp.ratio = self.g_sratio.to(tg_sratio) as f32;
            let (xl, xr) = self.slime_comp.tick(ql as f32, qr as f32);
            // tape
            let (dry, wetg, drive) = (self.g_tdry.to(tg_tdry), self.g_twet.to(tg_twet), self.g_tdrive.to(tg_tdrive));
            let lag = self.tape_sh[0].latency() / sr;
            // (what is outside its bracket goes round it: through the tape as it is at no warmth. `x` is the whole, then only what is inside)
            let (mut xl, mut xr, mut by) = (xl as f64, xr as f64, (0.0, 0.0));
            if round_tape {
                let (il, ir) = self.fx[2].tick(xl, xr, now);
                let mut rest = [0.0; 2];
                for (c, (all, inside)) in [(xl, il), (xr, ir)].into_iter().enumerate() {
                    let sat = self.tape_by[c][0].tick(all as f32) as f64 - self.tape_by[c][1].tick(inside as f32) as f64;
                    rest[c] = self.tape_by_dry[c].tick(all - inside, lag) + sat * 0.12;
                }
                by = self.tape_by_tone.tick(rest[0], rest[1], now);
                (xl, xr) = (il, ir);
            }
            let tl = self.tape_dry[0].tick(xl as f64, lag) * dry + self.tape_sh[0].tick((xl as f64 * drive) as f32) as f64 * wetg;
            let trr = self.tape_dry[1].tick(xr as f64, lag) * dry + self.tape_sh[1].tick((xr as f64 * drive) as f32) as f64 * wetg;
            let (ol, or) = self.tape_tone.tick(tl, trr, now);
            let (ol, or) = if round_tape { (ol + by.0, or + by.1) } else { (ol, or) };
            let hz = self.hiss_lp.tick(noise1.at(self.hiss_pos), now) * self.g_hiss.to(tg_hiss);
            self.hiss_pos = self.hiss_pos.wrapping_add(1);
            let go = self.g_out.to(tg_out);
            let fxg = 1.0 - sp * (1.0 - SPLIT_FX);
            if stems_on {
                let k = sp * go * STEM_GAIN;
                let raw = [(ml * VOL_REF, mr * VOL_REF), (dl, dr), (b * VOL_REF, b * VOL_REF), (p * VOL_REF, p * VOL_REF)];
                let mut w = [0f32; 8];
                for (j, (x, y)) in raw.into_iter().enumerate() {
                    let f = &mut self.stem_fx[j];
                    // the drums join the mix after the slime's low-pass, as on the main output
                    let (x, y) = if j == DRUMS { (x, y) } else { let q = f[0].tick(x, y, now); f[1].tick(q.0, q.1, now) };
                    f[2].l.set_gain(seq_g);
                    f[2].r.set_gain(seq_g);
                    let q = f[2].tick(x, y, now);
                    let (by, tone) = &mut self.stem_by[j];
                    let q = if round_tape {
                        let i = by.tick(q.0, q.1, now);
                        let (a, b) = (tone.tick(q.0 - i.0, q.1 - i.1, now), f[3].tick(i.0, i.1, now));
                        (a.0 + b.0, a.1 + b.1)
                    } else { f[3].tick(q.0, q.1, now) };
                    (w[2 * j], w[2 * j + 1]) = ((q.0 * k) as f32, (q.1 * k) as f32);
                }
                let o = std::mem::replace(&mut self.stem_wait[self.stem_at], w);
                self.stem_at = (self.stem_at + 1) % self.stem_wait.len();
                for j in 0..4 {
                    for c in 0..2 {
                        let v = o[2 * j + c];
                        self.stems[j][c][i] = if v.is_finite() { ceiling(v) } else { 0.0 };
                    }
                }
            }
            let (zl, zr) = self.lim.tick(((ol + hz) * go * fxg) as f32, ((or + hz) * go * fxg) as f32);
            let out_l = self.clip[0].tick(zl);
            let out_r = self.clip[1].tick(zr);
            l[i] = if out_l.is_finite() { out_l } else { 0.0 };
            r[i] = if out_r.is_finite() { out_r } else { 0.0 };
        }
        self.prof[2] += pt2.elapsed().as_secs_f64();
        if !stems_on {
            for s in self.stems.iter_mut().flatten() { s[..n].fill(0.0); }
        }
        let pk = self.stems.iter().flatten().flat_map(|s| s[..n].iter()).fold(0f32, |m, x| m.max(x.abs()));
        let pk = pk + l[..n].iter().chain(r[..n].iter()).fold(0f32, |m, x| m.max(x.abs()));
        self.quiet = if pk < 1e-6 { self.quiet + n } else { 0 };
        self.noise1 = noise1;
        self.noise2 = noise2;
        for (k, p) in peaks.iter().enumerate() {
            self.level[k] = (self.level[k] * 0.8).max(*p);
        }
        // MIDI out for this block
        self.midi_q.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let mut keep = 0;
        for j in 0..self.midi_q.len() {
            let e = self.midi_q[j];
            if e.0 < t1 {
                let at = (((e.0 - t0) * sr).floor().max(0.0) as usize).min(n.saturating_sub(1));
                self.mo.note(at, e.1, e.2, e.3, e.4, midi_out);
                if e.1 == CH_MEL { self.light(e.2, e.4); }
                // a note that ends after the stop still ends
                if (self.playing || free || !e.4) && self.played.len() < self.played.capacity() {
                    self.played.push(Played { take: self.take + (e.0 - t0).max(0.0) * self.bpm / 60.0, part: e.1, key: e.2, vel: e.3, on: e.4 });
                }
            } else {
                self.midi_q[keep] = e;
                keep += 1;
            }
        }
        self.midi_q.truncate(keep);
        if self.playing || free { self.take += (t1 - t0) * self.bpm / 60.0; }
        self.now = t1;
    }

    /// The last block was skipped as silence (stopped, nothing ringing): the host may be told the output is silent.
    pub fn asleep(&self) -> bool {
        self.asleep
    }

    fn bend_cents(&self) -> f64 {
        self.wheel * 200.0 + self.modw * 35.0 * (self.now * 5.4 * std::f64::consts::TAU).sin()
    }
    fn light(&mut self, key: f64, on: bool) {
        let k = key.round().clamp(0.0, 127.0) as usize;
        if on { self.keys_now[k / 64] |= 1 << (k % 64); } else { self.keys_now[k / 64] &= !(1 << (k % 64)); }
    }
    /// A hand touched the tank: with the DAW stopped it plays by itself for a while.
    fn touched(&mut self) {
        if !self.playing { self.free_until = self.now + FREE_S; }
    }

    /// The window's picture of the engine now.
    pub fn view(&self, v: &mut View) {
        v.mids.clear();
        for e in self.tank.walls() {
            v.mids.push([e.mx as f32, e.my as f32]);
        }
        v.disk = if self.tank.settings().curved { crate::tank::HYP_RD as f32 } else { 0.0 };
        v.imp = self.tank.settings().imp;
        v.seams.clear();
        for q in self.tank.imp_seams() {
            v.seams.push([q.ax as f32, q.ay as f32, q.bx as f32, q.by as f32, q.to as f32, if q.flip { 1.0 } else { 0.0 }]);
        }
        v.walls.clear();
        for e in self.tank.walls() {
            v.walls.push([e.ax as f32, e.ay as f32, e.bx as f32, e.by as f32, e.flash as f32, if e.broken { 1.0 - e.reform as f32 } else { 0.0 }]);
        }
        let (fs, fd, ff) = self.tank.solid_faces();
        let (c, s) = (self.tank.rot().cos(), self.tank.rot().sin());
        v.faces.truncate(fs.len());
        while v.faces.len() < fs.len() {
            v.faces.push((Vec::new(), 0, 0.0));
        }
        // a curved solid's face, drawn bent (the web's drawSolidCanvas): each edge in 6 pieces, every point Klein -> ball
        let (curved, hk, rb) = (self.tank.settings().curved, crate::tank::hkr(), crate::tank::HYP_RD);
        let pieces = if curved { 6 } else { 1 };
        for (k, f) in fs.iter().enumerate() {
            let e = &mut v.faces[k];
            e.0.clear();
            for (i, a) in f.iter().enumerate() {
                let b = f[(i + 1) % f.len()];
                for j in 0..pieces {
                    let t = j as f64 / pieces as f64;
                    let mut p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
                    if curved {
                        let u = crate::tank::klein_to_ball([p[0] / hk, p[1] / hk, p[2] / hk]);
                        p = [u[0] * rb, u[1] * rb, u[2] * rb];
                    }
                    e.0.push([(p[0] * c - p[1] * s) as f32, (p[0] * s + p[1] * c) as f32, p[2] as f32]);
                }
            }
            e.1 = fd.get(k).copied().unwrap_or(0);
            e.2 = ff.get(k).copied().unwrap_or(0.0) as f32;
        }
        v.td = (self.scale().cents.len() as i32 * self.s.octs).max(1);
        v.balls.clear();
        for b in self.tank.balls() {
            if !b.warp {
                v.balls.push([b.x as f32, b.y as f32, b.z as f32]);
            }
        }
        v.drops.clear();
        for d in self.tank.goo().drops() {
            v.drops.push([d.x as f32, d.y as f32, d.z as f32]);
        }
        v.fill = self.tank.goo().fill() as f32;
        v.rot = self.tank.rot() as f32;
        v.root = self.root_now as f32;
        v.chord = self.plan.chord;
        v.next = self.plan.next;
        let sc = self.scale();
        let pc = |d: i32| ((self.root_now + sc.cents_for_degree(d) as f64 / 100.0).round() as i64).rem_euclid(12) as i32;
        v.chord_pc = pc(self.plan.chord);
        v.next_pc = pc(self.plan.next);
        let third = ((sc.cents_for_degree(self.plan.chord + 2) - sc.cents_for_degree(self.plan.chord)) / 100.0).round() as i32;
        v.chord_minor = third == 3;
        v.bar = self.plan_bar;
        v.step = self.next_step;
        v.playing = self.playing;
        v.worms.clear();
        if let Some(w) = self.tank.worms() {
            for q in w.iter() {
                if q.rad > 1.0 {
                    v.worms.push([(q.x + CX) as f32, (q.y + CY) as f32, q.rad as f32, q.n[0] as f32, q.n[1] as f32, (q.z / crate::tank::BOXD + 0.5) as f32, q.n[2] as f32]);
                }
            }
        }
        v.seeds.clear();
        for s in self.seeds.iter() {
            v.seeds.push([s.0 as f32, s.1 as f32]);
        }
        v.burst = self.burst_at.map_or(0.0, |a| (((self.now - a) / BURST_S).clamp(0.0, 1.0)) as f32);
        v.seq_lit = self.seq_lit;
        v.level = self.level;
        v.spb = self.steps_per_bar.max(1);
        v.in_bar = (self.next_step - self.anchor_step).rem_euclid(v.spb);
        v.meter = [self.meter.num, self.meter.den];
        v.bpm = self.bpm as f32;
        v.asleep = self.asleep;
        v.keys = self.keys_now;
        v.free = self.free_was;
        v.src = self.src.now.map(|x| x as f32);
    }

    /// A hand strums across the walls: each wall it crosses rings now, firm (a hand's note), from its side of the stage.
    pub fn strum(&mut self, x0: f64, y0: f64, x1: f64, y1: f64) -> usize {
        self.touched();
        let mut out = [(0usize, 0.0f64); 16];
        let n = self.tank.strum(x0, y0, x1, y1, &mut out);
        let now = self.now;
        for (k, &(i, cents)) in out[..n].iter().enumerate() {
            let w = self.tank.walls()[i];
            let pan = (((w.ax + w.bx) / 2.0 - CX) / R).clamp(-1.0, 1.0);
            // a strum's notes follow each other by 12 ms, like a finger crossing strings
            self.wall_hit = Some(i);
            self.play_lead(cents, 96.0, 0.6, None, true, now + k as f64 * 0.012, pan);
            if self.hand.len() < 32 {
                let key = (self.root_now + cents / 100.0).round().clamp(0.0, 127.0) as u8;
                self.hand.push((key, now));
            }
        }
        n
    }
    /// HOLD TO LOOP: a seed at this spot, on the half beat of the bar it is now (the oldest goes past SEED_MAX).
    /// A seed already there (within 24 px) is taken away instead. True: planted.
    pub fn seed(&mut self, x: f64, y: f64) -> bool {
        if let Some(i) = self.seeds.iter().position(|s| (s.0 - x).hypot(s.1 - y) < 24.0) {
            self.seeds.remove(i);
            return false;
        }
        if !self.tank.inside(x, y) {
            return false;
        }
        let bpb = self.steps_per_bar as f64 / 4.0;
        let beat = if self.playing { self.beat0 + (self.now - self.t_block) * self.bpm / 60.0 } else { 0.0 };
        let ph = ((beat * 2.0).round() / 2.0).rem_euclid(bpb);
        if self.seeds.len() >= SEED_MAX {
            self.seeds.remove(0);
        }
        self.seeds.push((x, y, ph));
        true
    }
    pub fn clear_seeds(&mut self) {
        self.seeds.clear();
    }
    /// A hand flicks the shape round (radians a tick).
    pub fn flick(&mut self, w: f64) {
        self.touched();
        self.tank.flick(w);
    }
    /// A hand drops a ball into the tank (the window's tap), in the tank's own pixels.
    pub fn tap(&mut self, x: f64, y: f64) -> bool {
        self.touched();
        self.tank.drop_ball(x, y)
    }
    pub fn clear_tank(&mut self) {
        self.tank.clear();
        self.seeds.clear();
    }
}

fn kit_lmh(kit: usize) -> (Piece, Piece, Piece) {
    let lmh = band::tables::KIT_LMH[kit % NKITS];
    let p = |i: u8| Piece::from_gm(band::tables::DV_NOTE[i as usize]).unwrap_or(Piece::K);
    (p(lmh[0]), p(lmh[1]), p(lmh[2]))
}

#[cfg(test)]
mod tests;
