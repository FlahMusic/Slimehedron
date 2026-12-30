//! A melody made of eight sines (spec 2026-12-30, idea 6): the odd tones on the left, the even ones on the right, and each one gets louder
//! and softer at its own speed, so a held note never stands still. The first tone, the note itself, is on both sides: with it on one
//! side the whole sound leaned over (noizyboi found that first). As loud as the triangle, whatever the knobs.
pub const N: usize = 8;
/// each tone's own speed, Hz: no two are a simple fraction of each other
pub const SPEED: [f64; N] = [0.47, 1.13, 0.71, 1.57, 0.89, 2.03, 1.31, 2.39];
const TAU: f64 = std::f64::consts::TAU;
/// how often the wobbles are worked out; between, each tone's loudness glides
const STEP: u32 = 32;

#[derive(Debug, Clone, Default)]
pub struct Tones {
    ph: [f64; N],
    a: [f64; N],
    da: [f64; N],
    /// the loudness of each with no wobble, and its pitch over the note's
    top: [f64; N],
    m: [f64; N],
    wob: f64,
    n: u32,
}
/// sin(2 pi p), p 0..1, to 4e-6: no branches, so the eight are worked out together
#[inline]
fn sin1(p: f64) -> f64 {
    let z = 2.0 * p - 1.0;
    let u = (0.5 - (z.abs() - 0.5).abs()) * std::f64::consts::PI;
    let q = u * u;
    -(u * (1.0 + q * (-1.0 / 6.0 + q * (1.0 / 120.0 + q * (-1.0 / 5040.0 + q / 362880.0))))).copysign(z)
}
impl Tones {
    /// `shine` 0..1: the note alone, to all eight; `wob` 0..1: how far they wobble
    pub fn start(&mut self, shine: f64, wob: f64) {
        let mut sq = 0.0;
        for k in 0..N {
            // the tones come in one after another; the higher, the softer
            let come = (1.0 + N as f64 * shine - k as f64).clamp(0.0, 1.0);
            self.top[k] = come * ((k + 1) as f64).powf(-1.6 + 1.1 * shine);
            sq += self.top[k].powi(2);
            // (they set off at different places: no spike at the start)
            self.ph[k] = (0.618034 * (k * (k + 1)) as f64).fract();
        }
        // the triangle's loudness: a third, squared. (one tone's own is a half of its height, squared)
        let g = (2.0 / 3.0 / sq).sqrt();
        for t in self.top.iter_mut() { *t *= g; }
        self.wob = wob;
        self.n = 0;
        self.a = [-1.0; N];
    }
    /// one sample: left, right. `dt`: the note's pitch in turns a sample
    #[inline]
    pub fn tick(&mut self, dt: f64, now: f64, sr: f64) -> (f64, f64) {
        if self.n == 0 {
            // the wobbles run on the clock, not from the note: each note of a tune catches them somewhere else
            let t = now + STEP as f64 / sr;
            for k in 0..N {
                let w = (TAU * (SPEED[k] * t + 0.7549 * k as f64)).sin();
                let to = self.top[k] * (1.0 - self.wob * if k == 0 { 0.3 } else { 0.9 } * (0.5 - 0.5 * w)) * ((0.45 - dt * (k + 1) as f64) * 12.0).clamp(0.0, 1.0);
                if self.a[k] < 0.0 { self.a[k] = to; }
                self.da[k] = (to - self.a[k]) / STEP as f64;
                self.m[k] = (k + 1) as f64 * (1.0 + self.wob * if k == 0 { 0.0 } else { 0.0012 } * (TAU * (SPEED[k] * 0.6 * t + 0.31 * k as f64)).sin());
            }
            self.n = STEP;
        }
        self.n -= 1;
        let mut y = [0.0; N];
        for k in 0..N {
            y[k] = sin1(self.ph[k]) * self.a[k];
            self.a[k] += self.da[k];
            let p = self.ph[k] + (dt * self.m[k]).min(0.5);
            self.ph[k] = p - (p >= 1.0) as u8 as f64;
        }
        let s = std::f64::consts::SQRT_2;
        (y[0] + s * (y[2] + y[4] + y[6]), y[0] + s * (y[1] + y[3] + y[5] + y[7]))
    }
}
