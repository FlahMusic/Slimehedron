//! Studio's controls as host parameters: one row each, read and written straight from `studio::Settings`.
//! IDs are fixed forever (a saved song and its automation refer to them): add rows at the end, never renumber.

use slimehedron_core::band::{self, tables::KIT_NAME};
use slimehedron_core::music::scales::SCALES;
use slimehedron_core::studio::seq::{Dir, Rows};
use slimehedron_core::studio::{meter, midiout, range, ring, touched, Settings, BASS, CHORDS, DRUMS, MEL};
use slimehedron_core::web::BqType;

#[derive(Clone, Copy)]
pub enum Kind {
    Float,
    Int,
    Bool,
    Enum(&'static [&'static str]),
}

pub struct P {
    pub id: u32,
    pub name: &'static str,
    pub module: &'static str,
    pub min: f64,
    pub max: f64,
    pub def: f64,
    pub kind: Kind,
    pub get: fn(&Settings) -> f64,
    pub set: fn(&mut Settings, f64),
    /// a MODS bit this control owns (a hand moving it stops the slime wobbling it)
    pub mods: u32,
}

/// MIDI out's tuning (rounded, MPE, MTS-ESP)
pub const ID_MIDI_TUNE: u32 = 82;
/// one mix, or each part on an output of its own (ADR 0024)
pub const OUTS: &[&str] = &["one mix", "separate parts"];
/// how fast the reese beats: shown and typed in Hz
pub const ID_BEAT: u32 = 89;
/// the ends of the effects' ranges (`range::hz`): shown and typed in Hz
pub const RANGE_IDS: std::ops::RangeInclusive<u32> = 90..=95;
pub const MADE: &[&str] = &["one wave", "eight tones"];
pub const BASSES: &[&str] = &["round", "reese"];
pub const WAVES: &[&str] = &["sine", "triangle", "sawtooth", "square", "random"];
pub const FILTS: &[&str] = &["lowpass", "highpass", "bandpass", "notch"];
pub const ROWS: &[&str] = &["A", "A then B", "A and B in turn"];
pub const DIRS: &[&str] = &["forward", "reverse", "bounce", "random"];
pub const RATES: &[&str] = &["16ths", "8ths", "quarters"];
pub const DIVS: &[&str] = &["1/4", "1/8", "1/16", "1/32"];
pub const BARS: &[&str] = &["1 bar", "2 bars", "4 bars"];
pub const IMP_NAMES: &[&str] = &["none", "Mobius strip", "Klein bottle", "torus", "Penrose stairs"];
pub const SPEEDS: &[&str] = &["normal", "double time", "half time"];
pub const SPACES: &[&str] = &["auto", "normal", "portal", "curved"];
pub const SOLID_NAMES: &[&str] = &["flat shape", "tetrahedron", "cube", "octahedron", "dodecahedron", "icosahedron", "orb"];

pub fn scale_names() -> &'static [&'static str] {
    static N: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    N.get_or_init(|| SCALES.iter().map(|s| s.name).collect())
}
pub fn chart_names() -> &'static [&'static str] {
    static N: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    N.get_or_init(|| {
        let mut v = vec!["auto"];
        v.extend(band::CHART.iter().map(|c| c.name));
        v
    })
}
const NOTE: [&str; 12] = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

fn b(x: f64) -> bool {
    x >= 0.5
}
fn f(x: bool) -> f64 {
    if x {
        1.0
    } else {
        0.0
    }
}

macro_rules! p {
    ($id:expr, $name:expr, $module:expr, $min:expr, $max:expr, $def:expr, $kind:expr, $mods:expr, |$s:ident| $get:expr, |$t:ident, $v:ident| $set:expr) => {
        P { id: $id, name: $name, module: $module, min: $min, max: $max, def: $def, kind: $kind, mods: $mods,
            get: |$s: &Settings| $get, set: |$t: &mut Settings, $v: f64| $set }
    };
}

pub fn table() -> &'static [P] {
    static T: std::sync::OnceLock<Vec<P>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        vec![
            // ---- the song
            p!(1, "key", "song", 48.0, 71.0, 60.0, Kind::Int, 0, |s| s.root, |s, v| s.root = v.round()),
            p!(2, "scale", "song", 0.0, (SCALES.len() - 1) as f64, 1.0, Kind::Enum(scale_names()), 0, |s| s.scale as f64, |s, v| s.scale = v.round() as usize),
            p!(3, "octaves", "song", 1.0, 4.0, 2.0, Kind::Int, 0, |s| s.octs as f64, |s, v| s.octs = v.round() as i32),
            p!(4, "chord length", "song", 0.0, 2.0, 1.0, Kind::Enum(BARS), 0, |s| match s.chord_bars { 1 => 0.0, 4 => 2.0, _ => 1.0 },
               |s, v| s.chord_bars = [1, 2, 4][v.round().clamp(0.0, 2.0) as usize]),
            p!(5, "chords", "song", 0.0, band::NCHART as f64, 0.0, Kind::Enum(chart_names()), 0, |s| (s.chart + 1) as f64, |s, v| s.chart = v.round() as i32 - 1),
            p!(6, "slime", "song", 0.0, 1.0, 1.0, Kind::Bool, 0, |s| f(s.slime), |s, v| s.slime = b(v)),
            p!(7, "auto notes", "song", 0.0, 1.0, 1.0, Kind::Bool, 0, |s| f(s.auto_notes), |s, v| s.auto_notes = b(v)),
            // ---- the tank
            p!(10, "walls", "tank", 3.0, 12.0, 6.0, Kind::Int, 0, |s| s.walls as f64, |s, v| s.walls = v.round() as usize),
            p!(8, "space", "tank", 0.0, 3.0, 0.0, Kind::Enum(SPACES), 0, |s| s.space as f64, |s, v| s.space = v.round() as u8),
            p!(80, "impossible", "tank", 0.0, 4.0, 0.0, Kind::Enum(IMP_NAMES), 0, |s| s.imp as f64, |s, v| s.imp = v.round() as u8),
            p!(84, "your drawing", "tank", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.draw_on), |s, v| s.draw_on = b(v)),
            p!(85, "the drawing's own notes", "tank", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.draw_own), |s, v| s.draw_own = b(v)),
            p!(9, "solid", "tank", 0.0, 6.0, 0.0, Kind::Enum(SOLID_NAMES), 0, |s| s.solid as f64, |s, v| s.solid = v.round() as u8),
            p!(11, "spin", "tank", -100.0, 100.0, 0.0, Kind::Int, 0, |s| s.spin, |s, v| s.spin = v.round()),
            p!(12, "randomness", "tank", 0.0, 1.0, 0.12, Kind::Float, touched::CHAOS, |s| s.chaos, |s, v| s.chaos = v),
            p!(13, "swing", "tank", 0.0, 1.0, 0.15, Kind::Float, touched::SWING, |s| s.swing, |s, v| s.swing = v),
            p!(14, "on the beat", "tank", 0.0, 1.0, 1.0, Kind::Bool, 0, |s| f(s.quantize), |s, v| s.quantize = b(v)),
            p!(15, "grid", "tank", 0.0, 3.0, 2.0, Kind::Enum(DIVS), 0, |s| match s.div { d if d >= 0.25 => 0.0, d if d >= 0.125 => 1.0, d if d >= 0.0625 => 2.0, _ => 3.0 },
               |s, v| s.div = [0.25, 0.125, 0.0625, 0.03125][v.round().clamp(0.0, 3.0) as usize]),
            p!(16, "random loudness", "tank", 0.0, 1.0, 1.0, Kind::Bool, 0, |s| f(s.vel_rand), |s, v| s.vel_rand = b(v)),
            p!(17, "loudness low", "tank", 1.0, 127.0, 12.0, Kind::Int, 0, |s| s.vel_min as f64, |s, v| s.vel_min = v.round() as u8),
            p!(18, "loudness high", "tank", 1.0, 127.0, 94.0, Kind::Int, 0, |s| s.vel_max as f64, |s, v| s.vel_max = v.round() as u8),
            p!(19, "loudness", "tank", 1.0, 127.0, 100.0, Kind::Int, 0, |s| s.vel_fix as f64, |s, v| s.vel_fix = v.round() as u8),
            // ---- the sound (the melody voice)
            p!(20, "wave", "sound", 0.0, 4.0, 1.0, Kind::Enum(WAVES), 0, |s| s.lead.wave as f64, |s, v| s.lead.wave = v.round() as u8),
            p!(21, "sub bass", "sound", 0.0, 1.0, 0.0, Kind::Float, touched::SUB, |s| s.lead.sub, |s, v| s.lead.sub = v),
            p!(22, "attack", "sound", 0.0, 1.5, 0.0, Kind::Float, touched::ATK, |s| s.lead.atk, |s, v| s.lead.atk = v),
            p!(23, "decay", "sound", 0.0, 1.5, 0.15, Kind::Float, touched::DEC, |s| s.lead.dec, |s, v| s.lead.dec = v),
            p!(24, "sustain", "sound", 0.0, 1.0, 0.18, Kind::Float, touched::SUS, |s| s.lead.sus, |s, v| s.lead.sus = v),
            p!(25, "release", "sound", 0.0, 2.0, 0.28, Kind::Float, touched::REL, |s| s.lead.rel, |s, v| s.lead.rel = v),
            p!(26, "filter", "sound", 0.0, 1.0, 1.0, Kind::Bool, 0, |s| f(s.lead.filt_on), |s, v| s.lead.filt_on = b(v)),
            p!(27, "filter type", "sound", 0.0, 3.0, 0.0, Kind::Enum(FILTS), 0, |s| match s.lead.filt { BqType::Highpass => 1.0, BqType::Bandpass => 2.0, BqType::Notch => 3.0, _ => 0.0 },
               |s, v| s.lead.filt = [BqType::Lowpass, BqType::Highpass, BqType::Bandpass, BqType::Notch][v.round().clamp(0.0, 3.0) as usize]),
            p!(28, "cutoff", "sound", 0.0, 1.0, 0.78, Kind::Float, touched::CUT, |s| s.lead.cut, |s, v| s.lead.cut = v),
            p!(29, "resonance", "sound", 0.0, 1.0, 0.0, Kind::Float, 0, |s| s.lead.res, |s, v| s.lead.res = v),
            p!(30, "env to cutoff", "sound", 0.0, 1.0, 0.3, Kind::Float, touched::FENV, |s| s.lead.fenv, |s, v| s.lead.fenv = v),
            p!(31, "melody echo", "sound", 0.0, 1.0, 1.0, Kind::Bool, 0, |s| f(s.lead.fx_on), |s, v| s.lead.fx_on = b(v)),
            // ---- the band
            p!(40, "drums", "band", 0.0, 1.0, 1.0, Kind::Bool, 0, |s| f(s.drums_on), |s, v| s.drums_on = b(v)),
            p!(41, "band", "band", 0.0, 1.0, 1.0, Kind::Bool, 0, |s| f(s.band_on), |s, v| s.band_on = b(v)),
            p!(42, "rhythm", "band", 0.0, (KIT_NAME.len() - 1) as f64, 0.0, Kind::Enum(&KIT_NAME), 0, |s| s.kit as f64, |s, v| s.kit = v.round() as usize),
            p!(43, "human feel", "band", 0.0, 1.0, 1.0, Kind::Bool, 0, |s| f(s.human), |s, v| s.human = b(v)),
            p!(44, "my drum grid", "band", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.grid.on), |s, v| s.grid.on = b(v)),
            p!(45, "bass and chords", "band", 0.0, 1.0, 0.5, Kind::Float, 0, |s| s.bp_mix, |s, v| s.bp_mix = v),
            p!(49, "triplets", "band", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.triplet), |s, v| s.triplet = b(v)),
            p!(39, "speed", "band", 0.0, 2.0, 0.0, Kind::Enum(SPEEDS), 0, |s| s.feel as f64, |s, v| s.feel = v.round() as u8),
            p!(81, "meter", "band", 0.0, (meter::NAMES.len() - 1) as f64, 0.0, Kind::Enum(&meter::NAMES), 0, |s| s.meter as f64, |s, v| s.meter = v.round() as u8),
            p!(46, "feel", "band", 0.0, 6.0, 0.0, Kind::Enum(&band::GROOVE_NAMES), 0, |s| s.groove as f64, |s, v| s.groove = v.round() as u8),
            p!(47, "simple to busy", "band", 0.0, 1.0, 0.5, Kind::Float, 0, |s| s.pad_x, |s, v| s.pad_x = v),
            p!(48, "soft to loud", "band", 0.0, 1.0, 0.5, Kind::Float, 0, |s| s.pad_y, |s, v| s.pad_y = v),
            // ---- the mix
            p!(50, "volume", "mix", 0.0, 1.0, 0.55, Kind::Float, 0, |s| s.vol / 0.85, |s, v| s.vol = v * 0.85),
            p!(51, "echo", "mix", 0.0, 1.0, 0.0, Kind::Float, 0, |s| (s.dly / 0.5).sqrt(), |s, v| s.dly = v * v * 0.5),
            p!(52, "warmth", "mix", 0.0, 1.0, 0.3, Kind::Float, 0, |s| s.warm, |s, v| s.warm = v),
            p!(53, "mix melody", "mix", 0.0, 1.0, 0.34, Kind::Float, 0, |s| s.w_m, |s, v| s.w_m = v),
            p!(54, "mix drums", "mix", 0.0, 1.0, 0.33, Kind::Float, 0, |s| s.w_d, |s, v| s.w_d = v),
            p!(55, "mix band", "mix", 0.0, 1.0, 0.33, Kind::Float, 0, |s| s.w_k, |s, v| s.w_k = v),
            p!(56, "melody level", "mixer", 0.0, 1.0, 1.0, Kind::Float, 0, |s| s.mix[MEL].v, |s, v| s.mix[MEL].v = v),
            p!(57, "melody mute", "mixer", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.mix[MEL].m), |s, v| s.mix[MEL].m = b(v)),
            p!(58, "melody solo", "mixer", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.mix[MEL].s), |s, v| s.mix[MEL].s = b(v)),
            p!(59, "drums level", "mixer", 0.0, 1.0, 1.0, Kind::Float, 0, |s| s.mix[DRUMS].v, |s, v| s.mix[DRUMS].v = v),
            p!(60, "drums mute", "mixer", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.mix[DRUMS].m), |s, v| s.mix[DRUMS].m = b(v)),
            p!(61, "drums solo", "mixer", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.mix[DRUMS].s), |s, v| s.mix[DRUMS].s = b(v)),
            p!(62, "bass level", "mixer", 0.0, 1.0, 1.0, Kind::Float, 0, |s| s.mix[BASS].v, |s, v| s.mix[BASS].v = v),
            p!(63, "bass mute", "mixer", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.mix[BASS].m), |s, v| s.mix[BASS].m = b(v)),
            p!(64, "bass solo", "mixer", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.mix[BASS].s), |s, v| s.mix[BASS].s = b(v)),
            p!(65, "chords level", "mixer", 0.0, 1.0, 1.0, Kind::Float, 0, |s| s.mix[CHORDS].v, |s, v| s.mix[CHORDS].v = v),
            p!(66, "chords mute", "mixer", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.mix[CHORDS].m), |s, v| s.mix[CHORDS].m = b(v)),
            p!(67, "chords solo", "mixer", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.mix[CHORDS].s), |s, v| s.mix[CHORDS].s = b(v)),
            // ---- the sequencer
            p!(70, "sequencer", "sequencer", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.seq.on), |s, v| { let on = b(v); if on != s.seq.on { s.seq.reset(); } s.seq.on = on }),
            p!(71, "rows", "sequencer", 0.0, 2.0, 0.0, Kind::Enum(ROWS), 0, |s| match s.seq.rows { Rows::A => 0.0, Rows::AB => 1.0, Rows::Alt => 2.0 },
               |s, v| s.seq.rows = [Rows::A, Rows::AB, Rows::Alt][v.round().clamp(0.0, 2.0) as usize]),
            p!(72, "direction", "sequencer", 0.0, 3.0, 0.0, Kind::Enum(DIRS), 0, |s| match s.seq.dir { Dir::Fwd => 0.0, Dir::Rev => 1.0, Dir::Bounce => 2.0, Dir::Random => 3.0 },
               |s, v| s.seq.dir = [Dir::Fwd, Dir::Rev, Dir::Bounce, Dir::Random][v.round().clamp(0.0, 3.0) as usize]),
            p!(73, "step length", "sequencer", 0.0, 2.0, 1.0, Kind::Enum(RATES), 0, |s| match s.seq.rate { 1 => 0.0, 4 => 2.0, _ => 1.0 },
               |s, v| s.seq.rate = [1, 2, 4][v.round().clamp(0.0, 2.0) as usize]),
            p!(74, "plays drums", "sequencer", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.seq.drums), |s, v| s.seq.drums = b(v)),
            p!(75, "arpeggio", "sequencer", 0.0, 1.0, 0.0, Kind::Bool, 0, |s| f(s.seq.arp), |s, v| s.seq.arp = b(v)),
            p!(76, "chance", "sequencer", 0.0, 1.0, 0.0, Kind::Float, 0, |s| s.seq.mac.chance, |s, v| s.seq.mac.chance = v),
            p!(77, "humanize", "sequencer", 0.0, 1.0, 0.0, Kind::Float, 0, |s| s.seq.mac.human, |s, v| s.seq.mac.human = v),
            p!(78, "wander", "sequencer", 0.0, 1.0, 0.0, Kind::Float, 0, |s| s.seq.mac.wander, |s, v| s.seq.mac.wander = v),
            p!(79, "repeat", "sequencer", 0.0, 1.0, 0.0, Kind::Float, 0, |s| s.seq.mac.repeat, |s, v| s.seq.mac.repeat = v),
            // ---- MIDI out
            p!(ID_MIDI_TUNE, "MIDI tuning", "midi", 0.0, 2.0, 0.0, Kind::Enum(&midiout::MODES), 0, |s| s.midi_tune as f64, |s, v| s.midi_tune = v.round() as u8),
            p!(83, "MPE bend range", "midi", 1.0, 96.0, 48.0, Kind::Int, 0, |s| s.mpe_range as f64, |s, v| s.mpe_range = v.round() as u8),
            // ---- the rings
            p!(87, "wobble speed", "rings", 0.0, (ring::WOBBLES.len() - 1) as f64, 2.0, Kind::Enum(&ring::WOBBLES), 0, |s| s.wobble as f64, |s, v| s.wobble = v.round() as u8),
            // ---- the bass
            p!(88, "bass sound", "sound", 0.0, 1.0, 0.0, Kind::Enum(BASSES), 0, |s| f(s.reese), |s, v| s.reese = b(v)),
            p!(ID_BEAT, "beat speed", "sound", 0.0, 1.0, 0.5, Kind::Float, 0, |s| s.beat, |s, v| s.beat = v),
            // ---- the melody as eight tones
            p!(96, "melody made of", "sound", 0.0, 1.0, 0.0, Kind::Enum(MADE), 0, |s| f(s.lead.tones), |s, v| s.lead.tones = b(v)),
            p!(97, "how many tones", "sound", 0.0, 1.0, 0.5, Kind::Float, 0, |s| s.lead.shine, |s, v| s.lead.shine = v),
            p!(98, "shimmer", "sound", 0.0, 1.0, 0.5, Kind::Float, 0, |s| s.lead.shimmer, |s, v| s.lead.shimmer = v),
            // ---- where each effect works: its low and its high end
            p!(90, "echo from", "effect ranges", 0.0, 1.0, 0.0, Kind::Float, 0, |s| s.fx_lo[0], |s, v| s.fx_lo[0] = v),
            p!(91, "echo up to", "effect ranges", 0.0, 1.0, 1.0, Kind::Float, 0, |s| s.fx_hi[0], |s, v| s.fx_hi[0] = v),
            p!(92, "room from", "effect ranges", 0.0, 1.0, 0.0, Kind::Float, 0, |s| s.fx_lo[1], |s, v| s.fx_lo[1] = v),
            p!(93, "room up to", "effect ranges", 0.0, 1.0, 1.0, Kind::Float, 0, |s| s.fx_hi[1], |s, v| s.fx_hi[1] = v),
            p!(94, "warmth from", "effect ranges", 0.0, 1.0, 0.0, Kind::Float, 0, |s| s.fx_lo[2], |s, v| s.fx_lo[2] = v),
            p!(95, "warmth up to", "effect ranges", 0.0, 1.0, 1.0, Kind::Float, 0, |s| s.fx_hi[2], |s, v| s.fx_hi[2] = v),
            // ---- the outputs
            p!(86, "outputs", "outputs", 0.0, 1.0, 0.0, Kind::Enum(OUTS), 0, |s| f(s.split), |s, v| s.split = b(v)),
        ]
    })
}

/// the knobs a ring can sit on (`ring::Knob`'s order), by their parameter's id
pub const RING_KNOBS: [u32; ring::NKNOB] = [21, 22, 23, 24, 25, 28, 29, 30, 50, 51, 52, ID_BEAT];

pub fn by_id(id: u32) -> Option<(usize, &'static P)> {
    table().iter().enumerate().find(|(_, p)| p.id == id)
}

/// the words a host shows for a value
pub fn text(p: &P, v: f64) -> String {
    match p.kind {
        Kind::Bool => (if v >= 0.5 { "on" } else { "off" }).to_string(),
        Kind::Enum(names) => names.get(v.round().max(0.0) as usize).copied().unwrap_or("?").to_string(),
        Kind::Int => {
            if p.id == 1 {
                let k = v.round() as i64;
                format!("{}{}", NOTE[k.rem_euclid(12) as usize], k / 12 - 1)
            } else {
                format!("{}", v.round() as i64)
            }
        }
        Kind::Float if p.id == ID_BEAT => format!("{:.2} Hz", ring::beat_hz(v)),
        Kind::Float if RANGE_IDS.contains(&p.id) => { let h = range::hz(v); if h < 1000.0 { format!("{h:.0} Hz") } else { format!("{:.1} kHz", h / 1000.0) } }
        Kind::Float => format!("{:.0}%", 100.0 * (v - p.min) / (p.max - p.min).max(1e-9)),
    }
}

/// the value a host's typed words mean
pub fn parse(p: &P, t: &str) -> Option<f64> {
    let t = t.trim();
    match p.kind {
        Kind::Bool => match t {
            "on" | "1" | "yes" => Some(1.0),
            "off" | "0" | "no" => Some(0.0),
            _ => None,
        },
        Kind::Enum(names) => names.iter().position(|n| n.eq_ignore_ascii_case(t)).map(|i| i as f64).or_else(|| t.parse().ok()),
        Kind::Int => t.parse().ok(),
        Kind::Float if p.id == ID_BEAT => t.to_lowercase().trim_end_matches("hz").trim().parse::<f64>().ok().filter(|h| *h > 0.0).map(|h| ((h / 0.1).log10() / 2.0).clamp(0.0, 1.0)),
        Kind::Float if RANGE_IDS.contains(&p.id) => {
            let t = t.to_lowercase();
            let t = t.trim().trim_end_matches("hz").trim_end();
            let (t, k) = match t.strip_suffix('k') { Some(x) => (x, 1000.0), None => (t, 1.0) };
            t.trim().parse::<f64>().ok().filter(|h| *h > 0.0).map(|h| range::place(h * k))
        }
        Kind::Float => t.trim_end_matches('%').trim().parse::<f64>().ok().map(|x| p.min + x / 100.0 * (p.max - p.min)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_beat_is_said_and_typed_in_hz() {
        let p = by_id(ID_BEAT).unwrap().1;
        assert_eq!((text(p, 0.0), text(p, 0.5), text(p, 1.0)), ("0.10 Hz".into(), "1.00 Hz".into(), "10.00 Hz".into()));
        for (t, hz) in [("2.5 Hz", 2.5), ("0.4", 0.4), ("50hz", 10.0)] { assert!((ring::beat_hz(parse(p, t).unwrap()) - hz).abs() < 1e-9, "{t}"); }
        assert!(parse(p, "-1").is_none() && parse(p, "x").is_none());
    }
    #[test]
    fn an_effects_range_is_said_and_typed_in_hz() {
        let p = by_id(90).unwrap().1;
        assert_eq!((text(p, 0.0), text(p, 0.5), text(p, 1.0)), ("20 Hz".into(), "632 Hz".into(), "20.0 kHz".into()));
        for (t, hz) in [("250 Hz", 250.0), ("1.5k", 1500.0), ("3 kHz", 3000.0), ("90000", 20000.0), ("80", 80.0)] { assert!((range::hz(parse(p, t).unwrap()) / hz - 1.0).abs() < 1e-9, "{t}"); }
        assert!(parse(p, "0").is_none() && parse(p, "hz").is_none());
    }
    #[test]
    fn every_param_round_trips_and_ids_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for p in table() {
            assert!(seen.insert(p.id), "id {} twice", p.id);
            let mut s = Settings::default();
            // the default is the engine's default
            assert!(((p.get)(&s) - p.def).abs() < 1e-6, "{}: engine default {} vs param default {}", p.name, (p.get)(&s), p.def);
            for v in [p.min, p.max, (p.min + p.max) / 2.0] {
                let v = match p.kind { Kind::Float => v, _ => v.round() };
                (p.set)(&mut s, v);
                assert!(((p.get)(&s) - v).abs() < 1e-6, "{} set {} got {}", p.name, v, (p.get)(&s));
            }
        }
    }
}
