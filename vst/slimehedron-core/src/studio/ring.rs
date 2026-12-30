//! THE RINGS (spec 2026-12-30, idea 2): a source dragged onto a knob moves that knob by itself, from where the knob stands to where
//! its ring ends. Every source runs 0..1, so the ring drawn round the knob is exactly the reach of the sound.

/// What can move a knob. `wobble` a slow wave in time with the song, `slime` how full the tank is, `hits` a jump with every note that
/// falls away, `dice` a new place every beat.
pub const SRCS: [&str; 4] = ["wobble", "slime", "hits", "dice"];
pub const NSRC: usize = SRCS.len();

/// The knobs a ring can sit on, and how far each one turns (its range in the settings).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Knob { Sub, Attack, Decay, Sustain, Release, Cutoff, Resonance, Fenv, Volume, Echo, Warmth, Beat }
pub const NKNOB: usize = 12;
/// the reese's beat knob: a tenth of a Hz to 10, one in the middle
pub fn beat_hz(v: f64) -> f64 { 0.1 * 100f64.powf(v.clamp(0.0, 1.0)) }

/// How far each source moves each knob: -1..1 of the knob's whole turn, 0 for no ring.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rings { d: [[f32; NSRC]; NKNOB] }
impl Rings {
    pub fn set(&mut self, k: usize, src: usize, depth: f32) {
        if k < NKNOB && src < NSRC { self.d[k][src] = if depth.is_finite() { depth.clamp(-1.0, 1.0) } else { 0.0 }; }
    }
    pub fn get(&self, k: usize, src: usize) -> f32 { self.d[k][src] }
    pub fn on(&self, k: Knob) -> bool { self.d[k as usize].iter().any(|v| *v != 0.0) }
    pub fn any(&self) -> bool { self.d.iter().flatten().any(|v| *v != 0.0) }
    /// a knob at `v` (0..1 of its turn), moved: exactly `v` when nothing sits on it
    pub fn at(&self, k: Knob, v: f64, src: &[f64; NSRC]) -> f64 {
        if !self.on(k) { return v; }
        (v + self.d[k as usize].iter().zip(src).map(|(d, s)| *d as f64 * s).sum::<f64>()).clamp(0.0, 1.0)
    }
}

/// The wobble's lengths, in beats of a 4/4 bar.
pub const WOBBLES: [&str; 7] = ["4 bars", "2 bars", "1 bar", "1/2", "1/4", "1/8", "1/16"];
pub const WOBBLE_BEATS: [f64; 7] = [16.0, 8.0, 4.0, 2.0, 1.0, 0.5, 0.25];

/// The sources, moving. They have their own random numbers, so a song's notes are the same with rings and without.
#[derive(Debug, Clone)]
pub struct Sources { pub now: [f64; NSRC], hit: f64, dice: f64, beat: i64, rng: crate::rng::Rng }
impl Sources {
    pub fn new(seed: u64) -> Sources { Sources { now: [0.0; NSRC], hit: 0.0, dice: 0.5, beat: i64::MIN, rng: crate::rng::Rng::new(seed ^ 0xD1CE) } }
    /// a note of `vel` (0..127) sounds
    pub fn hit(&mut self, vel: f64) { self.hit = self.hit.max((vel / 127.0).clamp(0.0, 1.0)); }
    /// `dt` seconds on, at `beat`
    pub fn step(&mut self, beat: f64, dt: f64, wobble: usize, slime: f64) {
        let turn = beat / WOBBLE_BEATS[wobble.min(WOBBLE_BEATS.len() - 1)];
        self.now[0] = 0.5 - 0.5 * ((turn - turn.floor()) * std::f64::consts::TAU).cos();
        self.now[1] = slime.clamp(0.0, 1.0);
        // up in 5 ms, down in a quarter of a second: a jump with no click
        self.now[2] += (self.hit - self.now[2]) * (1.0 - (-dt / 0.005).exp());
        self.hit *= (-dt / 0.25).exp();
        if beat.floor() as i64 != self.beat {
            self.beat = beat.floor() as i64;
            self.dice = self.rng.next_f32() as f64;
        }
        self.now[3] += (self.dice - self.now[3]) * (1.0 - (-dt / 0.02).exp());
    }
}
