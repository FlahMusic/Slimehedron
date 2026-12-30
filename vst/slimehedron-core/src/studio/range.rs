//! WHERE AN EFFECT WORKS (spec 2026-12-30, idea 5): a low end and a high end, and the echo, the room and the warmth each touch only what
//! is between their two. Wide open (the start) is no filter at all: the sound as it was, bit for bit.
use super::Stereo;
use crate::web::BqType;

/// echo, room, warmth
pub const NFX: usize = 3;
pub const NAMES: [&str; NFX] = ["echo", "room", "warmth"];
/// a handle's place, 0..1, in Hz: 20 to 20,000, every octave as wide as the next
pub fn hz(v: f64) -> f64 { 20.0 * 1000f64.powf(v.clamp(0.0, 1.0)) }
pub fn place(hz: f64) -> f64 { ((hz.max(1e-9) / 20.0).log10() / 3.0).clamp(0.0, 1.0) }
/// 36 dB an octave (Butterworth: flat inside), so an octave and a half outside is 54 dB down. The Qs are Web Audio's, in dB
const Q: [f64; 3] = [-5.7192, -3.0103, 5.7192];
const FADE_S: f64 = 0.02;
/// a handle's glide, and how often it moves the filters: every 8 samples, the filters' own step
const GLIDE_S: f64 = 0.05;

struct End { f: [Stereo; 3], k: f64, to: f64, at: f64, goal: f64, g: f64, n: u8, kind: BqType }
impl End {
    fn new(sr: f64, kind: BqType) -> End { End { f: Q.map(|q| Stereo::new(sr, kind, 1000.0, q, 0.0)), k: 0.0, to: 0.0, at: 0.0, goal: 0.0, g: 1.0 - (-8.0 / (GLIDE_S * sr)).exp(), n: 0, kind } }
    /// once a block: a handle glides, a filter comes and goes in a fade
    fn set(&mut self, v: f64) {
        self.to = if self.kind == BqType::Highpass { v > 0.0 } else { v < 1.0 } as u8 as f64;
        if self.to == 0.0 { return; }
        self.goal = v;
        if self.k == 0.0 { self.at = v; self.tune(); for s in self.f.iter_mut() { s.l.reset(); s.r.reset(); } }
    }
    fn tune(&mut self) { for s in self.f.iter_mut() { s.l.freq.value(hz(self.at)); s.r.freq.value(hz(self.at)); } }
    #[inline]
    fn tick(&mut self, l: f64, r: f64, step: f64, now: f64) -> (f64, f64) {
        if self.k == 0.0 && self.to == 0.0 { return (l, r); }
        self.k = if self.to > self.k { (self.k + step).min(1.0) } else { (self.k - step).max(self.to) };
        if self.at != self.goal {
            if self.n == 0 { self.at += (self.goal - self.at) * self.g; if (self.goal - self.at).abs() < 1e-5 { self.at = self.goal; } self.tune(); }
            self.n = (self.n + 1) % 8;
        }
        let (mut a, mut b) = (l, r);
        for s in self.f.iter_mut() { (a, b) = s.tick(a, b, now); }
        (l + (a - l) * self.k, r + (b - r) * self.k)
    }
}
pub struct Range { lo: End, hi: End, step: f64 }
impl Range {
    pub(super) fn new(sr: f64) -> Range { Range { lo: End::new(sr, BqType::Highpass), hi: End::new(sr, BqType::Lowpass), step: 1.0 / (FADE_S * sr) } }
    /// (two handles that crossed are the same bracket the other way round)
    pub(super) fn set(&mut self, a: f64, b: f64) { self.lo.set(a.min(b)); self.hi.set(a.max(b)); }
    /// false: wide open, and what goes in comes out
    pub(super) fn on(&self) -> bool { [&self.lo, &self.hi].iter().any(|e| e.k > 0.0 || e.to > 0.0) }
    #[inline]
    pub(super) fn tick(&mut self, l: f64, r: f64, now: f64) -> (f64, f64) {
        let (l, r) = self.lo.tick(l, r, self.step, now);
        self.hi.tick(l, r, self.step, now)
    }
}
