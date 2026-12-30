//! WebAudio, as arithmetic.
//!
//! The site builds every sound out of WebAudio nodes: oscillators, biquads, gains with scheduled automation, noise
//! buffers, panners. Porting a sound means writing the same graph again here, line for line, so it sounds the same.
//! These are those nodes, following the Web Audio API spec's maths (W3C Web Audio API 1.0: AudioParam automation,
//! BiquadFilterNode's coefficient formulas, StereoPannerNode's equal-power law, OscillatorNode's band-limited shapes),
//! not a general graph: each sound owns its few nodes and runs them sample by sample.
//!
//! Time is in seconds on the engine's own clock (the DAW's song position while it plays). Nothing allocates after
//! construction: a `Param` holds at most `MAXEV` events.

pub mod fx;

use crate::rng::Rng;
use std::f64::consts::PI;

// ---- AudioParam -------------------------------------------------------------------------------------------------

pub const MAXEV: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Set,
    Lin,
    Exp,
    /// setTargetAtTime: `v` the target, `x` the time constant
    Target,
    /// setValueCurveAtTime with the site's only curve (attackCurve: a raised cosine, 24 points): `v` the peak, `x` the duration
    CosCurve,
}

#[derive(Debug, Clone, Copy)]
struct Ev {
    k: Kind,
    t: f64,
    v: f64,
    x: f64,
}

/// One AudioParam: a value and its scheduled automation. `at(t)` reads it at a time that only moves forward.
#[derive(Debug, Clone)]
pub struct Param {
    ev: [Ev; MAXEV],
    n: usize,
    init: f64,
}

impl Param {
    pub fn new(v: f64) -> Param {
        Param { ev: [Ev { k: Kind::Set, t: 0.0, v: 0.0, x: 0.0 }; MAXEV], n: 0, init: v }
    }
    fn push(&mut self, e: Ev) {
        // events stay sorted by time (the spec's order; equal times keep insertion order)
        if self.n >= MAXEV {
            return;
        }
        let mut i = self.n;
        while i > 0 && self.ev[i - 1].t > e.t {
            self.ev[i] = self.ev[i - 1];
            i -= 1;
        }
        self.ev[i] = e;
        self.n += 1;
    }
    /// `param.value = v` (no automation)
    pub fn value(&mut self, v: f64) {
        self.init = v;
        self.n = 0;
    }
    pub fn set(&mut self, v: f64, t: f64) -> &mut Self {
        self.push(Ev { k: Kind::Set, t, v, x: 0.0 });
        self
    }
    pub fn lin(&mut self, v: f64, t: f64) -> &mut Self {
        self.push(Ev { k: Kind::Lin, t, v, x: 0.0 });
        self
    }
    pub fn exp(&mut self, v: f64, t: f64) -> &mut Self {
        self.push(Ev { k: Kind::Exp, t, v, x: 0.0 });
        self
    }
    pub fn target(&mut self, v: f64, t: f64, tau: f64) -> &mut Self {
        self.push(Ev { k: Kind::Target, t, v, x: tau.max(1e-6) });
        self
    }
    /// setValueCurveAtTime(attackCurve(peak), t, dur): 24 points of 0.5-0.5cos(pi i/23), times the peak
    pub fn cos_curve(&mut self, peak: f64, t: f64, dur: f64) -> &mut Self {
        self.push(Ev { k: Kind::CosCurve, t, v: peak, x: dur.max(1e-6) });
        self
    }
    /// cancelScheduledValues(t) and forget the past: the value at `t` becomes the starting value and every event goes.
    /// For a param re-automated again and again (the kick's duck), so its events never pile up.
    pub fn restart_at(&mut self, t: f64) {
        self.init = self.at(t);
        self.n = 0;
    }
    /// cancelScheduledValues(t): drop every event at or after t
    pub fn cancel(&mut self, t: f64) {
        let mut m = 0;
        for i in 0..self.n {
            if self.ev[i].t < t {
                self.ev[m] = self.ev[i];
                m += 1;
            }
        }
        self.n = m;
    }
    /// The time the last event is over (a ramp's end, a curve's end; a target never ends: its start)
    pub fn last_time(&self) -> f64 {
        let mut t: f64 = 0.0;
        for e in &self.ev[..self.n] {
            t = t.max(if e.k == Kind::CosCurve { e.t + e.x } else { e.t });
        }
        t
    }

    /// The value at time `now` (spec section 1.6.3, "computation of value").
    pub fn at(&self, now: f64) -> f64 {
        let mut v = self.init; // the value before this event
        let mut t0 = 0.0; // and when it was reached
        let mut i = 0;
        while i < self.n {
            let e = self.ev[i];
            match e.k {
                Kind::Set => {
                    if now < e.t {
                        return v;
                    }
                    v = e.v;
                    t0 = e.t;
                }
                Kind::Lin => {
                    if now < e.t {
                        if e.t <= t0 {
                            return e.v;
                        }
                        return v + (e.v - v) * (now - t0) / (e.t - t0);
                    }
                    v = e.v;
                    t0 = e.t;
                }
                Kind::Exp => {
                    if now < e.t {
                        if e.t <= t0 {
                            return e.v;
                        }
                        // a ramp between values of different sign, or from 0, holds (the spec's rule)
                        if v == 0.0 || (v > 0.0) != (e.v > 0.0) {
                            return v;
                        }
                        return v * (e.v / v).powf((now - t0) / (e.t - t0));
                    }
                    v = e.v;
                    t0 = e.t;
                }
                Kind::Target => {
                    if now < e.t {
                        return v;
                    }
                    // it runs until the next event that is not a ramp starts; a ramp after it starts from where it got to
                    let end = if i + 1 < self.n { self.ev[i + 1].t } else { f64::INFINITY };
                    let next_is_ramp = i + 1 < self.n && matches!(self.ev[i + 1].k, Kind::Lin | Kind::Exp);
                    if now < end && !next_is_ramp {
                        return e.v + (v - e.v) * (-(now - e.t) / e.x).exp();
                    }
                    if next_is_ramp {
                        // the ramp's start: the target curve at the target's own start (Chromium's behaviour)
                        t0 = e.t;
                    } else {
                        v = e.v + (v - e.v) * (-(end - e.t) / e.x).exp();
                        t0 = end;
                    }
                }
                Kind::CosCurve => {
                    if now < e.t {
                        return v;
                    }
                    let end = e.t + e.x;
                    if now < end {
                        // the curve's 24 points, linearly interpolated
                        let p = (now - e.t) / e.x * 23.0;
                        let k = p.floor().min(22.0);
                        let fr = p - k;
                        let c = |j: f64| 0.5 - 0.5 * (PI * j / 23.0).cos();
                        return e.v * (c(k) + (c(k + 1.0) - c(k)) * fr);
                    }
                    v = e.v;
                    t0 = end;
                }
            }
            i += 1;
        }
        v
    }
}

// ---- OscillatorNode ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wave {
    Sine,
    Triangle,
    Sawtooth,
    Square,
    /// the pad's PeriodicWave: a strong fundamental and 7 quiet partials (padWave)
    Pad,
}

impl Wave {
    pub fn from_id(s: &str) -> Wave {
        match s {
            "triangle" => Wave::Triangle,
            "sawtooth" | "saw" => Wave::Sawtooth,
            "square" => Wave::Square,
            _ => Wave::Sine,
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Wave::Sine => "sine",
            Wave::Triangle => "triangle",
            Wave::Sawtooth => "sawtooth",
            Wave::Square => "square",
            Wave::Pad => "pad",
        }
    }
}

fn blep(t: f64, dt: f64) -> f64 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}
fn blamp(t: f64, dt: f64) -> f64 {
    if t < dt {
        let x = t / dt - 1.0;
        -x * x * x / 3.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt + 1.0;
        x * x * x / 3.0
    } else {
        0.0
    }
}

const PAD_AMPS: [f64; 8] = [1.0, 0.34, 0.18, 0.10, 0.055, 0.03, 0.018, 0.01];

/// A band-limited oscillator. WebAudio's shapes are wavetables built from their Fourier series, so they never alias;
/// these are the same shapes with polyBLEP / polyBLAMP on their corners, which is how native synths get there.
/// Starts at phase 0 like an OscillatorNode (a sine starts at 0 and rises).
#[derive(Debug, Clone)]
pub struct Osc {
    pub wave: Wave,
    pub freq: Param,
    /// cents, constant for a note (the site never automates detune)
    pub detune: f64,
    /// Hz on top of the pitch, the same for a low note and a high one (a partner that beats)
    pub add: f64,
    ph: f64,
    sr: f64,
    pad_norm: f64,
}

impl Osc {
    pub fn new(sr: f64, wave: Wave, hz: f64) -> Osc {
        let s: f64 = PAD_AMPS.iter().sum();
        Osc { wave, freq: Param::new(hz), detune: 0.0, add: 0.0, ph: 0.0, sr, pad_norm: 1.0 / s }
    }
    /// its pitch now, with the detune and the Hz on top
    #[inline]
    pub fn hz(&self, now: f64) -> f64 { self.freq.at(now) * if self.detune != 0.0 { (self.detune / 1200.0).exp2() } else { 1.0 } + self.add }
    #[inline]
    pub fn tick(&mut self, now: f64) -> f64 {
        let f = self.hz(now);
        let dt = (f / self.sr).clamp(0.0, 0.5);
        let t = self.ph;
        let y = match self.wave {
            Wave::Sine => (2.0 * PI * t).sin(),
            Wave::Sawtooth => {
                // WebAudio's saw starts at 0 and rises: phase offset by half a cycle
                let tt = (t + 0.5).fract();
                2.0 * tt - 1.0 - blep(tt, dt)
            }
            Wave::Square => {
                let s = if t < 0.5 { 1.0 } else { -1.0 };
                s + blep(t, dt) - blep((t + 0.5).fract(), dt)
            }
            Wave::Triangle => {
                // starts at 0 rising, peaks at t=0.25: a naive triangle with polyBLAMP at its two corners
                let tt = (t + 0.25).fract();
                let s = 1.0 - 4.0 * (tt - 0.5).abs();
                let k = 4.0 * dt;
                s + k * blamp(tt, dt) - k * blamp((tt + 0.5).fract(), dt)
            }
            Wave::Pad => {
                let mut s = 0.0;
                for (i, a) in PAD_AMPS.iter().enumerate() {
                    let h = (i + 1) as f64;
                    if h * dt < 0.5 {
                        s += a * (2.0 * PI * t * h).sin();
                    }
                }
                s * self.pad_norm
            }
        };
        self.ph += dt;
        if self.ph >= 1.0 {
            self.ph -= 1.0;
        }
        y
    }
}

// ---- BiquadFilterNode -------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BqType {
    Lowpass,
    Highpass,
    Bandpass,
    Notch,
    Allpass,
    Peaking,
    Lowshelf,
    Highshelf,
}

impl BqType {
    pub fn from_id(s: &str) -> BqType {
        match s {
            "highpass" => BqType::Highpass,
            "bandpass" => BqType::Bandpass,
            "notch" => BqType::Notch,
            "allpass" => BqType::Allpass,
            "peaking" => BqType::Peaking,
            "lowshelf" => BqType::Lowshelf,
            "highshelf" => BqType::Highshelf,
            _ => BqType::Lowpass,
        }
    }
}

/// The spec's coefficients (Audio EQ Cookbook with WebAudio's conventions: lowpass and highpass take Q in dB, the
/// shelves use S = 1, gain in dB). `freq` may be automated; coefficients are recomputed when it moves.
#[derive(Debug, Clone)]
pub struct Biq {
    pub kind: BqType,
    pub freq: Param,
    pub q: f64,
    pub gain: f64,
    /// what the frequency is multiplied by (a knob moving while a note rings)
    pub shift: f64,
    sr: f64,
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
    last_f: f64,
    every: u32,
}

impl Biq {
    pub fn new(sr: f64, kind: BqType, hz: f64, q: f64) -> Biq {
        let mut b = Biq {
            kind,
            freq: Param::new(hz),
            q,
            gain: 0.0,
            shift: 1.0,
            sr,
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
            last_f: -1.0,
            every: 0,
        };
        b.coef(hz);
        b
    }
    pub fn with_gain(mut self, db: f64) -> Biq {
        self.gain = db;
        self.last_f = -1.0;
        let f = self.freq.at(0.0);
        self.coef(f);
        self
    }
    pub fn reset(&mut self) {
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.y1 = 0.0;
        self.y2 = 0.0;
    }
    pub fn set_q(&mut self, q: f64) {
        self.q = q;
        self.last_f = -1.0;
    }
    pub fn set_gain(&mut self, db: f64) {
        self.gain = db;
        self.last_f = -1.0;
    }
    fn coef(&mut self, f: f64) {
        let nyq = self.sr * 0.5;
        let f = f.clamp(0.0, nyq);
        self.last_f = f;
        let w0 = 2.0 * PI * f / self.sr;
        let (s, c) = (w0.sin(), w0.cos());
        let a = 10f64.powf(self.gain / 40.0);
        let q = self.q;
        let (b0, b1, b2, a0, a1, a2);
        // the spec's special cases at 0 and Nyquist (a filter that passes or stops everything)
        if f <= 0.0 || f >= nyq {
            let pass = match self.kind {
                BqType::Lowpass => f >= nyq,
                BqType::Highpass => f <= 0.0,
                BqType::Lowshelf => {
                    let g = if f >= nyq { a * a } else { 1.0 };
                    self.set_coef(g, 0.0, 0.0, 1.0, 0.0, 0.0);
                    return;
                }
                BqType::Highshelf => {
                    let g = if f <= 0.0 { a * a } else { 1.0 };
                    self.set_coef(g, 0.0, 0.0, 1.0, 0.0, 0.0);
                    return;
                }
                BqType::Bandpass => false,
                _ => true,
            };
            let g = if pass { 1.0 } else { 0.0 };
            self.set_coef(g, 0.0, 0.0, 1.0, 0.0, 0.0);
            return;
        }
        match self.kind {
            BqType::Lowpass => {
                let al = s / (2.0 * 10f64.powf(q / 20.0));
                b0 = (1.0 - c) / 2.0;
                b1 = 1.0 - c;
                b2 = (1.0 - c) / 2.0;
                a0 = 1.0 + al;
                a1 = -2.0 * c;
                a2 = 1.0 - al;
            }
            BqType::Highpass => {
                let al = s / (2.0 * 10f64.powf(q / 20.0));
                b0 = (1.0 + c) / 2.0;
                b1 = -(1.0 + c);
                b2 = (1.0 + c) / 2.0;
                a0 = 1.0 + al;
                a1 = -2.0 * c;
                a2 = 1.0 - al;
            }
            BqType::Bandpass => {
                let al = s / (2.0 * q.max(1e-4));
                b0 = al;
                b1 = 0.0;
                b2 = -al;
                a0 = 1.0 + al;
                a1 = -2.0 * c;
                a2 = 1.0 - al;
            }
            BqType::Notch => {
                let al = s / (2.0 * q.max(1e-4));
                b0 = 1.0;
                b1 = -2.0 * c;
                b2 = 1.0;
                a0 = 1.0 + al;
                a1 = -2.0 * c;
                a2 = 1.0 - al;
            }
            BqType::Allpass => {
                let al = s / (2.0 * q.max(1e-4));
                b0 = 1.0 - al;
                b1 = -2.0 * c;
                b2 = 1.0 + al;
                a0 = 1.0 + al;
                a1 = -2.0 * c;
                a2 = 1.0 - al;
            }
            BqType::Peaking => {
                let al = s / (2.0 * q.max(1e-4));
                b0 = 1.0 + al * a;
                b1 = -2.0 * c;
                b2 = 1.0 - al * a;
                a0 = 1.0 + al / a;
                a1 = -2.0 * c;
                a2 = 1.0 - al / a;
            }
            BqType::Lowshelf => {
                let al = s / 2.0 * ((a + 1.0 / a) * (1.0 / 1.0 - 1.0) + 2.0).sqrt();
                let sa = 2.0 * a.sqrt() * al;
                b0 = a * ((a + 1.0) - (a - 1.0) * c + sa);
                b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * c);
                b2 = a * ((a + 1.0) - (a - 1.0) * c - sa);
                a0 = (a + 1.0) + (a - 1.0) * c + sa;
                a1 = -2.0 * ((a - 1.0) + (a + 1.0) * c);
                a2 = (a + 1.0) + (a - 1.0) * c - sa;
            }
            BqType::Highshelf => {
                let al = s / 2.0 * ((a + 1.0 / a) * (1.0 / 1.0 - 1.0) + 2.0).sqrt();
                let sa = 2.0 * a.sqrt() * al;
                b0 = a * ((a + 1.0) + (a - 1.0) * c + sa);
                b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * c);
                b2 = a * ((a + 1.0) + (a - 1.0) * c - sa);
                a0 = (a + 1.0) - (a - 1.0) * c + sa;
                a1 = 2.0 * ((a - 1.0) - (a + 1.0) * c);
                a2 = (a + 1.0) - (a - 1.0) * c - sa;
            }
        }
        self.set_coef(b0 / a0, b1 / a0, b2 / a0, 1.0, a1 / a0, a2 / a0);
    }
    fn set_coef(&mut self, b0: f64, b1: f64, b2: f64, _a0: f64, a1: f64, a2: f64) {
        self.b0 = b0;
        self.b1 = b1;
        self.b2 = b2;
        self.a1 = a1;
        self.a2 = a2;
    }
    #[inline]
    pub fn tick(&mut self, x: f64, now: f64) -> f64 {
        // an automated frequency is re-read every 8 samples (Chromium re-reads it every render quantum of 128)
        if self.every == 0 {
            let f = self.freq.at(now) * self.shift;
            if (f - self.last_f).abs() > 1e-9 {
                self.coef(f);
            }
            self.every = 8;
        }
        self.every -= 1;
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        // denormals: a filter ringing down to nothing must not eat the CPU
        self.y1 = if y.abs() < 1e-25 { 0.0 } else { y };
        self.y1
    }
}

// ---- noise, panning, levels -------------------------------------------------------------------------------------

/// The site's noise buffers (Math.random()*2-1), made once from a seed. `len` seconds long.
#[derive(Debug, Clone, Default)]
pub struct NoiseBuf {
    pub d: Vec<f32>,
}

impl NoiseBuf {
    pub fn new(sr: f64, secs: f64, seed: u64) -> NoiseBuf {
        let mut r = Rng::new(seed);
        let n = (sr * secs) as usize;
        NoiseBuf { d: (0..n).map(|_| r.next_f32() * 2.0 - 1.0).collect() }
    }
    #[inline]
    pub fn at(&self, i: usize) -> f64 {
        self.d[i % self.d.len()] as f64
    }
}

/// StereoPannerNode for a mono input: equal power, pan -1..1 -> (left, right) gains
#[inline]
pub fn pan_gains(p: f64) -> (f64, f64) {
    let x = (p.clamp(-1.0, 1.0) + 1.0) * 0.5;
    ((x * PI * 0.5).cos(), (x * PI * 0.5).sin())
}

#[inline]
pub fn db_gain(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn param_ramps_like_the_spec() {
        let mut p = Param::new(0.0);
        p.set(0.0, 1.0).lin(1.0, 2.0);
        assert_eq!(p.at(0.5), 0.0);
        assert!((p.at(1.5) - 0.5).abs() < 1e-12);
        assert_eq!(p.at(3.0), 1.0);
        let mut e = Param::new(0.0);
        e.set(1.0, 0.0).exp(0.001, 1.0);
        assert!((e.at(0.5) - 1.0 * (0.001f64).powf(0.5)).abs() < 1e-12);
        let mut t = Param::new(0.0);
        t.set(1.0, 0.0).target(0.0, 1.0, 0.5);
        assert!((t.at(1.5) - (-1.0f64).exp()).abs() < 1e-12);
        let mut c = Param::new(0.0);
        c.cos_curve(2.0, 0.0, 1.0).lin(1.0, 2.0);
        assert!((c.at(0.5) - 1.0).abs() < 0.01, "{}", c.at(0.5));
        assert!((c.at(1.5) - 1.5).abs() < 1e-9);
        // an exponential ramp from zero holds (the spec)
        let mut z = Param::new(0.0);
        z.exp(1.0, 1.0);
        assert_eq!(z.at(0.5), 0.0);
    }

    #[test]
    fn lowpass_q_is_in_decibels() {
        // WebAudio: a lowpass with Q 0 dB has a gain of 1 (0 dB) at its cutoff, not the -3 dB of a Butterworth
        let sr = 48000.0;
        let mut b = Biq::new(sr, BqType::Lowpass, 1000.0, 0.0);
        let mut o = Osc::new(sr, Wave::Sine, 1000.0);
        let mut pk: f64 = 0.0;
        for i in 0..48000 {
            let t = i as f64 / sr;
            let y = b.tick(o.tick(t), t);
            if i > 24000 {
                pk = pk.max(y.abs());
            }
        }
        assert!((pk - 1.0).abs() < 0.02, "gain at the cutoff {}", pk);
    }

    #[test]
    fn oscillators_play_their_pitch_and_stay_in_range() {
        let sr = 48000.0;
        for w in [Wave::Sine, Wave::Triangle, Wave::Sawtooth, Wave::Square, Wave::Pad] {
            let mut o = Osc::new(sr, w, 440.0);
            let mut prev = 0.0;
            let mut up = 0;
            for i in 0..48000 {
                let y = o.tick(i as f64 / sr);
                assert!(y.is_finite() && y.abs() < 1.3, "{:?} {}", w, y);
                if prev < 0.0 && y >= 0.0 {
                    up += 1;
                }
                prev = y;
            }
            assert!((up as i32 - 440).abs() <= 1, "{:?} ran at {}", w, up);
        }
    }
}
