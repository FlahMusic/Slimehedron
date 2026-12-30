//! The instruments, each the site's WebAudio graph again (index.html): the melody's `playSynth`, the keyboard's
//! `pluck`, the bass's `bassNote` and the drummer's `dHit`, piece by piece. Times are seconds on the engine clock.
//! A voice is set up once when its note is scheduled (it may start in a later block) and then run sample by sample.

use crate::rng::Rng;
use crate::tank::drawn::{Drawing, BASE, RING_SR};
use super::tones::Tones;
use std::sync::Arc;
use crate::web::{pan_gains, BqType, Biq, NoiseBuf, Osc, Param, Wave};

/// What a melody note needs from studio's sound settings (the site's S.wave, S.sub, S.filt ...).
#[derive(Debug, Clone, Copy)]
pub struct LeadSound {
    /// 0 sine 1 triangle 2 sawtooth 3 square 4 random (a fresh one of the four each note)
    pub wave: u8,
    pub sub: f64,
    pub filt: BqType,
    pub filt_on: bool,
    pub res: f64,
    pub cut: f64,
    pub fenv: f64,
    pub atk: f64,
    pub dec: f64,
    pub sus: f64,
    pub rel: f64,
    pub vel_rand: bool,
    pub vel_min: f64,
    pub vel_max: f64,
    pub vel_fix: f64,
    pub fx_on: bool,
    /// eight tones instead of the wave (`tones.rs`): how many of them are heard, and how far each wobbles
    pub tones: bool,
    pub shine: f64,
    pub shimmer: f64,
}

impl Default for LeadSound {
    /// the site's defaults (S in index.html)
    fn default() -> Self {
        LeadSound { wave: 1, sub: 0.0, filt: BqType::Lowpass, filt_on: true, res: 0.0, cut: 0.78, fenv: 0.0, atk: 0.005, dec: 0.25,
            sus: 0.0, rel: 0.6, vel_rand: true, vel_min: 12.0, vel_max: 94.0, vel_fix: 100.0, fx_on: true, tones: false, shine: 0.5, shimmer: 0.5 }
    }
}

pub fn cut_hz(x: f64) -> f64 {
    60.0 * (14000.0f64 / 60.0).powf(x)
}

// ---- the melody: playSynth ----------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Lead {
    pub on: bool,
    t: f64,
    tr: f64,
    end: f64,
    // the tick: band-passed noise
    tick: bool,
    nz_pos: usize,
    nz_end: f64,
    nz_bp: Biq,
    nz_g: Param,
    // the ring
    o: Osc,
    sub: Option<Osc>,
    sub_g: f64,
    f: Biq,
    filt_on: bool,
    g: Param,
    pan: Option<(f64, f64)>,
    fx: bool,
    /// eight tones, and the right side's own filter (the left's is `f`)
    many: Option<Tones>,
    f2: Biq,
    sr: f64,
    /// a drawn tank's own ring instead of the oscillator: the drawing, the wall, where it is and how fast it reads
    skin: Option<(Arc<Drawing>, usize)>,
    skin_at: f64,
    skin_by: f64,
    /// a held key (MIDI in, the window's keyboard): the note stays until the key is let go (-1: not a key's)
    pub key: i16,
    /// the key is up but the sustain pedal holds it
    pub pedal: bool,
    /// cents the pitch wheel and the mod wheel's vibrato ask for, and where the pitch is (it glides there)
    pub bend: f64,
    bend_now: f64,
    detune: f64,
    att_end: f64,
    rl: f64,
    /// the cutoff knob as this note started, and how far a ring has moved its filter since (a ratio; 1 none)
    cut0: f64,
    ride_to: f64,
    ride: f64,
}

/// how long a key can be held (a host that loses the note-off does not leave a note on for ever)
pub const KEY_MAX_S: f64 = 60.0;

impl Lead {
    pub fn start_time(&self) -> f64 {
        self.t
    }
    pub fn idle(sr: f64) -> Lead {
        Lead { on: false, t: 0.0, tr: 0.0, end: 0.0, tick: false, nz_pos: 0, nz_end: 0.0, nz_bp: Biq::new(sr, BqType::Bandpass, 1000.0, 1.1),
            nz_g: Param::new(0.0), o: Osc::new(sr, Wave::Triangle, 440.0), sub: None, sub_g: 0.0,
            f: Biq::new(sr, BqType::Lowpass, 1000.0, 0.0), filt_on: true, g: Param::new(0.0), pan: None, fx: false, many: None, f2: Biq::new(sr, BqType::Lowpass, 1000.0, 0.0), sr, skin: None, skin_at: 0.0, skin_by: 0.0,
            key: -1, pedal: false, bend: 0.0, bend_now: 0.0, detune: 0.0, att_end: 0.0, rl: 0.1,
            cut0: 0.0, ride_to: 1.0, ride: 1.0 }
    }
    /// playSynth(freq, vel, imp, hold, firm, at, pan). `ff`: the slime's fill (modLevel), `busy`: voices sounding.
    pub fn start(&mut self, sr: f64, s: &LeadSound, freq: f64, vel: f64, imp: f64, hold: Option<f64>, firm: bool, at: f64, pan: f64,
                 ff: f64, busy: usize, rng: &mut Rng, noise_len: usize, skin: Option<(Arc<Drawing>, usize)>) {
        let mut r = || rng.next_f32() as f64;
        let freq = if freq.is_finite() && freq > 0.0 { freq } else { 440.0 };
        let vel = if vel.is_finite() { vel } else { 90.0 };
        let t = at;
        let v = vel / 127.0;
        let dud = !firm && r() < 0.05;
        let ej = if firm { 1.0 } else { 0.85 + r() * 0.3 };
        let gap = if firm { 0.002 } else { 0.003 + r() * 0.005 };
        let tr = t + gap;
        let shorten = 1.15 - imp * 0.4;
        let a = ((s.atk + ff * 0.09) * ej).max(0.004);
        let d = ((s.dec + ff * 0.15) * ej * shorten).max(0.001);
        let su = (s.sus + ff * 0.1).clamp(0.0001, 1.0);
        let rl = ((s.rel + ff * 0.5) * ej * shorten).max(if skin.is_some() { 0.7 } else { 0.02 }); // (a drawn skin rings on)
        // the tick (skipped when busy)
        self.tick = busy <= 24;
        if self.tick {
            self.nz_bp = Biq::new(sr, BqType::Bandpass, (freq * 5.0).min(9000.0), 1.1);
            let lvl = v * (0.05 + imp * 0.16) * (0.9 + r() * 0.2) * (1.0 - 0.8 * ff);
            self.nz_g = Param::new(1.0);
            self.nz_g.set(0.0, t).lin(lvl, t + 0.0015).exp(0.0001, t + 0.006 + imp * 0.009);
            self.nz_pos = ((r() * 0.4) * sr) as usize % noise_len.max(1);
            self.nz_end = t + 0.05;
        }
        // the ring
        let wave = match if s.wave == 4 { (r() * 4.0) as u8 } else { s.wave } {
            0 => Wave::Sine,
            2 => Wave::Sawtooth,
            3 => Wave::Square,
            _ => Wave::Triangle,
        };
        self.o = Osc::new(sr, wave, freq);
        self.detune = r() * 8.0 - 4.0;
        self.o.detune = self.detune;
        (self.key, self.pedal, self.bend, self.bend_now) = (-1, false, 0.0, 0.0);
        self.o.freq.set(freq * 1.02, tr).exp(freq, tr + 0.04);
        self.skin_at = 0.0;
        self.skin_by = freq / BASE * RING_SR / sr * 2f64.powf(self.o.detune / 1200.0);
        self.skin = skin.filter(|(d, i)| *i < d.rings.len());
        self.sub = if s.sub > 0.0 { Some(Osc::new(sr, Wave::Triangle, freq / 2.0)) } else { None };
        self.sub_g = s.sub * 1.3;
        let vref = (if s.vel_rand { (s.vel_min + s.vel_max) / 2.0 } else { s.vel_fix }) / 127.0;
        let vb = 2f64.powf(2.4 * (v.clamp(0.0, 1.0) - vref)).clamp(0.25, 2.0);
        let base = cut_hz(s.cut) * vb;
        let top = cut_hz((s.cut + s.fenv).min(1.0)) * vb;
        self.f = Biq::new(sr, s.filt, base, (s.res * 12.0).min(12.0));
        self.f.freq.set(if s.fenv > 0.0 { top } else { base }, tr);
        if s.fenv > 0.0 {
            self.f.freq.lin(base, tr + a + d);
        }
        self.filt_on = s.filt_on;
        self.many = if s.tones && self.skin.is_none() {
            let mut t = Tones::default();
            t.start(s.shine, s.shimmer);
            self.f2 = self.f.clone();
            Some(t)
        } else { None };
        self.sr = sr;
        (self.cut0, self.ride_to, self.ride) = (s.cut, 1.0, 1.0);
        let peak = v * 0.42 * if dud { 0.16 } else { 1.0 } * (1.0 - imp * 0.18) * (1.0 - 0.5 * ff);
        self.g = Param::new(1.0);
        self.g.cos_curve(peak, tr, a).lin(peak * su, tr + a + d);
        let hold = hold.filter(|h| h.is_finite()).unwrap_or(0.05).max(0.05);
        let rel_start = tr + a + d + hold;
        self.g.set(peak * su, rel_start).exp(0.0001, rel_start + rl);
        self.pan = if pan.is_finite() && pan != 0.0 {
            let lf = ((freq - 110.0) / 150.0).clamp(0.0, 1.0);
            let (l, rr) = pan_gains(pan.clamp(-1.0, 1.0) * 0.4 * lf);
            Some((l * std::f64::consts::SQRT_2, rr * std::f64::consts::SQRT_2))
        } else {
            None
        };
        self.fx = s.fx_on;
        self.t = t;
        self.tr = tr;
        self.att_end = tr + a;
        self.rl = rl;
        self.end = rel_start + rl + 0.03;
        self.on = true;
    }
    /// A ring moved a knob while this note rings: the cutoff, the resonance, the note under it (None: no ring there).
    pub fn ride(&mut self, cut: Option<f64>, res: Option<f64>, sub: Option<f64>) {
        if let Some(c) = cut { self.ride_to = cut_hz(c) / cut_hz(self.cut0); }
        if let Some(q) = res { self.f.set_q((q * 12.0).min(12.0)); self.f2.set_q((q * 12.0).min(12.0)); }
        if let Some(v) = sub { self.sub_g = v * 1.3; }
    }
    /// This note is a held key's: `let_go` ends it.
    pub fn hold_key(&mut self, key: u8, bend: f64) {
        self.key = key as i16;
        self.bend = bend;
        self.bend_now = bend;
        // struck with the wheel already held: bent from its first sample
        self.o.detune = self.detune + bend;
        if let Some(s) = self.sub.as_mut() { s.detune = bend; }
    }
    /// How soon this voice may be taken for a new note: the oldest first, but a key still held down last of all.
    pub fn claim(&self) -> f64 {
        if self.key >= 0 && !self.pedal { self.t + 1e9 } else { self.t }
    }
    /// The key came up at `t`: the note fades from where it is, in its own release (after its attack, however short the tap).
    pub fn let_go(&mut self, t: f64) {
        self.key = -1;
        self.pedal = false;
        let t = t.max(self.att_end + 0.03);
        if !self.on || t >= self.end - self.rl {
            return;
        }
        let v = self.g.at(t).max(1e-4);
        self.g.cancel(t);
        self.g.lin(v, t).exp(0.0001, t + self.rl);
        self.end = t + self.rl + 0.03;
    }
    pub fn sounding(&self, now: f64) -> bool {
        self.on && now < self.end
    }
    /// one sample: (left, right, echo send)
    #[inline]
    pub fn tick(&mut self, now: f64, noise: &NoiseBuf) -> (f64, f64, f64) {
        if !self.on || now < self.t {
            return (0.0, 0.0, 0.0);
        }
        if now >= self.end {
            self.on = false;
            return (0.0, 0.0, 0.0);
        }
        let mut tick = 0.0;
        if self.tick && now < self.nz_end {
            let x = noise.at(self.nz_pos);
            self.nz_pos += 1;
            tick = self.nz_bp.tick(x, now) * self.nz_g.at(now);
        }
        let (mut ring, mut side) = (0.0, 0.0);
        if self.bend != self.bend_now {
            self.bend_now += (self.bend - self.bend_now) * 0.002;
            if (self.bend - self.bend_now).abs() < 0.01 { self.bend_now = self.bend; }
            self.o.detune = self.detune + self.bend_now;
            if let Some(s) = self.sub.as_mut() { s.detune = self.bend_now; }
        }
        if now >= self.tr {
            // (eight tones: their middle goes where the wave goes, how far left and right differ through a filter of its own)
            let mut apart = 0.0;
            let mut m = match (&self.skin, self.many.as_mut()) {
                (_, Some(t)) => {
                    let (l, r) = t.tick(self.o.hz(now) / self.sr, now, self.sr);
                    apart = (l - r) / 2.0;
                    (l + r) / 2.0
                }
                (Some((d, i)), _) => {
                    let (b, k) = (&d.rings[*i], self.skin_at as usize);
                    let f = self.skin_at - k as f64;
                    self.skin_at += if self.bend_now == 0.0 { self.skin_by } else { self.skin_by * (self.bend_now / 1200.0).exp2() };
                    if k + 1 < b.len() { b[k] as f64 * (1.0 - f) + b[k + 1] as f64 * f } else { 0.0 }
                }
                _ => self.o.tick(now),
            };
            if let Some(s) = self.sub.as_mut() {
                m += s.tick(now) * self.sub_g;
            }
            if self.ride != self.ride_to {
                self.ride += (self.ride_to - self.ride) * 0.01;
                if (self.ride / self.ride_to - 1.0).abs() < 1e-4 { self.ride = self.ride_to; }
                self.f.shift = self.ride;
                self.f2.shift = self.ride;
            }
            let y = if self.filt_on { self.f.tick(m, now) } else { m };
            let g = self.g.at(now);
            ring = y * g;
            if self.many.is_some() { side = if self.filt_on { self.f2.tick(apart, now) } else { apart } * g; }
        }
        let (l, r) = match self.pan {
            Some((pl, pr)) => ((ring + side) * pl, (ring - side) * pr),
            None => (ring + side, ring - side),
        };
        (l + tick, r + tick, if self.fx { ring } else { 0.0 })
    }
}

// ---- the keyboard: pluck ------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Pluck {
    pub on: bool,
    t: f64,
    end: f64,
    o: Osc,
    o2: Osc,
    lp: Biq,
    g: Param,
}

impl Pluck {
    pub fn start_time(&self) -> f64 {
        self.t
    }
    pub fn idle(sr: f64) -> Pluck {
        Pluck { on: false, t: 0.0, end: 0.0, o: Osc::new(sr, Wave::Triangle, 440.0), o2: Osc::new(sr, Wave::Square, 440.0),
            lp: Biq::new(sr, BqType::Lowpass, 1000.0, 1.1), g: Param::new(0.0) }
    }
    /// pluck(cents, t, vel, short): f0 already from the key
    pub fn start(&mut self, sr: f64, f0: f64, t: f64, vel: f64, short: bool) {
        self.o = Osc::new(sr, Wave::Triangle, f0);
        self.o2 = Osc::new(sr, Wave::Square, f0);
        self.o2.detune = 6.0;
        let open = (f0 * 8.0 * (0.55 + 0.75 * vel)).clamp(1400.0, 11000.0);
        self.lp = Biq::new(sr, BqType::Lowpass, open, 1.1);
        self.lp.freq.set(open, t).exp((f0 * 1.6).max(420.0), t + if short { 0.14 } else { 0.28 });
        let pk = 0.075 * vel;
        let dec = if short { 0.13 } else { 0.26 };
        self.g = Param::new(1.0);
        self.g.set(0.0, t).lin(pk, t + 0.006).exp(0.0008, t + dec);
        self.t = t;
        self.end = t + dec + 0.05;
        self.on = true;
    }
    #[inline]
    pub fn tick(&mut self, now: f64) -> f64 {
        if !self.on || now < self.t {
            return 0.0;
        }
        if now >= self.end {
            self.on = false;
            return 0.0;
        }
        let m = self.o.tick(now) + self.o2.tick(now);
        self.lp.tick(m, now) * self.g.at(now)
    }
}

// ---- the bass: bassNote -------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct Bass {
    pub on: bool,
    t: f64,
    end: f64,
    o: Osc,
    sub: Option<Osc>,
    lp: Biq,
    g: Param,
    har: Osc,
    hp: Biq,
    hl: Biq,
    hg: Param,
    /// the reese: a second saw beside the first, a fixed number of Hz apart
    mate: Option<Osc>,
}

pub const BASS_TRIM: f64 = 0.42;
pub const BASS_PRESENCE: f64 = 1.3;
/// the reese's saws and the steady note under them: as loud as the round bass (tests/reese.rs)
const REESE_SAW: f64 = 0.62;
const REESE_LOW: f64 = 0.4;

impl Bass {
    pub fn start_time(&self) -> f64 {
        self.t
    }
    pub fn idle(sr: f64) -> Bass {
        Bass { on: false, t: 0.0, end: 0.0, o: Osc::new(sr, Wave::Sine, 100.0), sub: None, lp: Biq::new(sr, BqType::Lowpass, 420.0, 0.5),
            g: Param::new(0.0), har: Osc::new(sr, Wave::Sawtooth, 100.0), hp: Biq::new(sr, BqType::Highpass, 180.0, 0.6),
            hl: Biq::new(sr, BqType::Lowpass, 900.0, 0.5), hg: Param::new(0.0), mate: None }
    }
    /// THE REESE: two saws, the first in tune and its partner a fixed number of Hz above, so they beat at that speed on every note (cents
    /// would beat twice as fast an octave up; one each side of the note would beat against the steady low note at half the speed). Both start their cycle with the note: each one opens the same way. Call after `start`.
    pub fn reese(&mut self, sr: f64, beat: f64) {
        self.mate = Some(self.har.clone());
        self.beat(beat);
        self.hp = Biq::new(sr, BqType::Highpass, 30.0, 0.0);
        self.hl = Biq::new(sr, BqType::Lowpass, 1100.0, 1.5);
    }
    /// the beat's speed, while the note rings: the cycles go on from where they are
    pub fn beat(&mut self, hz: f64) {
        if let Some(m) = self.mate.as_mut() {
            m.add = hz;
        }
    }
    /// bassNote's sound: f the note, v its level (0.17 * BASS_TRIM * hum * the bass/pad mix), dur seconds, `last` the
    /// previous note's frequency for the glide
    pub fn start(&mut self, sr: f64, f: f64, v: f64, t: f64, dur: f64, last: Option<f64>) {
        let d = dur.max(0.05);
        let rel = (d * 0.45).min(0.14);
        let hold = d - rel * 0.6;
        let env = |peak: f64| {
            let mut e = Param::new(1.0);
            e.set(0.0001, t).exp(peak, t + 0.015).set(peak, t + hold).exp(0.0008 * peak / v.max(1e-9), t + d);
            e
        };
        let glide = |o: &mut Osc, ff: f64| {
            match last {
                Some(lf) if (lf - f).abs() < f * 0.6 => {
                    o.freq.set(lf * ff / f, t).exp(ff, t + 0.05);
                }
                _ => {
                    o.freq.set(ff, t);
                }
            }
        };
        self.g = env(v);
        self.lp = Biq::new(sr, BqType::Lowpass, 420.0, 0.5);
        self.o = Osc::new(sr, Wave::Sine, f);
        glide(&mut self.o, f);
        self.sub = if f / 2.0 >= 45.0 {
            let mut s = Osc::new(sr, Wave::Sine, f / 2.0);
            glide(&mut s, f / 2.0);
            Some(s)
        } else {
            None
        };
        self.hg = env(v * BASS_PRESENCE);
        self.hp = Biq::new(sr, BqType::Highpass, 180.0, 0.6);
        self.hl = Biq::new(sr, BqType::Lowpass, 900.0, 0.5);
        self.har = Osc::new(sr, Wave::Sawtooth, f);
        glide(&mut self.har, f);
        self.mate = None;
        self.t = t;
        self.end = t + d + 0.06;
        self.on = true;
    }
    #[inline]
    pub fn tick(&mut self, now: f64) -> f64 {
        if !self.on || now < self.t {
            return 0.0;
        }
        if now >= self.end {
            self.on = false;
            return 0.0;
        }
        let mut body = self.o.tick(now);
        if let Some(s) = self.sub.as_mut() {
            body += s.tick(now) * 0.28;
        }
        let mut saw = self.har.tick(now);
        if let Some(m) = self.mate.as_mut() {
            // (the second a little under the first, so the beat's quiet moment is a dip and not a hole; a steady low note under both)
            saw = (saw + m.tick(now) * 0.85) * REESE_SAW;
            body *= REESE_LOW;
        }
        let a = self.lp.tick(body, now) * self.g.at(now);
        let h = self.hl.tick(self.hp.tick(saw, now), now) * self.hg.at(now);
        a + h
    }
}

// ---- the drums: dHit ----------------------------------------------------------------------------------------------

/// The site's kit tones (KITTONE): st 0 909, 1 acoustic, 2 brush, 3 808, 4 chip, 5 stick
#[derive(Debug, Clone, Copy)]
pub struct KitTone {
    pub st: u8,
    pub kf: f64,
    pub ke: f64,
    pub kd: f64,
    pub kv: f64,
    pub kc: f64,
    pub sf: f64,
    pub sd: f64,
    pub sb: f64,
    pub sn: f64,
    pub hf: f64,
    pub hd: f64,
    pub hm: f64,
    pub cy: f64,
    pub tm: f64,
}
const fn kt(st: u8, kf: f64, ke: f64, kd: f64, kv: f64, kc: f64, sf: f64, sd: f64, sb: f64, sn: f64, hf: f64, hd: f64, hm: f64, cy: f64, tm: f64) -> KitTone {
    KitTone { st, kf, ke, kd, kv, kc, sf, sd, sb, sn, hf, hd, hm, cy, tm }
}
pub const ST_909: u8 = 0;
pub const ST_ACOUSTIC: u8 = 1;
pub const ST_BRUSH: u8 = 2;
pub const ST_808: u8 = 3;
pub const ST_CHIP: u8 = 4;
pub const ST_STICK: u8 = 5;
/// in the band's kit order: pop rock disco bossa jazz samba conga march chip beep industrial
pub const KITTONE: [KitTone; 11] = [
    kt(ST_909, 150.0, 48.0, 0.34, 1.0, 0.9, 1900.0, 0.12, 185.0, 0.7, 8000.0, 0.03, 0.5, 1.0, 1.0),
    kt(ST_ACOUSTIC, 120.0, 44.0, 0.5, 1.05, 0.7, 1500.0, 0.19, 170.0, 0.85, 6500.0, 0.05, 0.35, 0.96, 0.9),
    kt(ST_909, 125.0, 42.0, 0.3, 1.08, 1.0, 2100.0, 0.09, 195.0, 0.6, 9200.0, 0.07, 0.7, 1.05, 1.05),
    kt(ST_BRUSH, 170.0, 56.0, 0.24, 0.82, 0.4, 2400.0, 0.09, 205.0, 0.9, 8600.0, 0.03, 0.4, 0.95, 1.08),
    kt(ST_STICK, 135.0, 50.0, 0.28, 0.7, 0.3, 1500.0, 0.12, 170.0, 0.62, 7800.0, 0.045, 0.3, 0.88, 1.12),
    kt(ST_909, 160.0, 50.0, 0.22, 0.85, 0.6, 2200.0, 0.07, 200.0, 0.7, 9200.0, 0.03, 0.5, 1.02, 1.1),
    kt(ST_909, 150.0, 45.0, 0.3, 0.85, 0.5, 1800.0, 0.09, 190.0, 0.7, 7500.0, 0.03, 0.4, 1.0, 1.1),
    kt(ST_ACOUSTIC, 140.0, 55.0, 0.2, 0.95, 0.8, 2600.0, 0.07, 210.0, 0.85, 7000.0, 0.02, 0.3, 1.0, 1.0),
    kt(ST_CHIP, 210.0, 75.0, 0.14, 0.72, 0.5, 2700.0, 0.05, 240.0, 0.5, 9500.0, 0.02, 0.2, 1.2, 1.25),
    kt(ST_CHIP, 185.0, 62.0, 0.18, 0.78, 0.4, 2300.0, 0.06, 215.0, 0.5, 9000.0, 0.024, 0.3, 1.15, 1.2),
    kt(ST_808, 90.0, 34.0, 0.6, 1.15, 1.2, 3000.0, 0.06, 220.0, 0.55, 11000.0, 0.025, 0.9, 1.15, 0.85),
];

/// A drum piece by its site name. GM notes in: 36 K, 38 s, 42 h, 46 o, 37 r, 75 cl, 62 c, 63 C, 51 y, 49 x, 50 ht, 45 lt
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    K,
    S,
    H,
    O,
    R,
    Cl,
    LoConga,
    HiConga,
    Y,
    X,
    Ht,
    Lt,
}
impl Piece {
    pub fn from_gm(n: u8) -> Option<Piece> {
        Some(match n {
            35 | 36 => Piece::K,
            38 | 40 => Piece::S,
            42 | 44 => Piece::H,
            46 => Piece::O,
            37 => Piece::R,
            75 => Piece::Cl,
            62 | 64 => Piece::LoConga,
            63 => Piece::HiConga,
            51 | 53 | 59 => Piece::Y,
            49 | 57 => Piece::X,
            48 | 50 => Piece::Ht,
            41 | 43 | 45 | 47 => Piece::Lt,
            _ => return None,
        })
    }
    pub fn gm(self) -> u8 {
        match self {
            Piece::K => 36,
            Piece::S => 38,
            Piece::H => 42,
            Piece::O => 46,
            Piece::R => 37,
            Piece::Cl => 75,
            Piece::LoConga => 62,
            Piece::HiConga => 63,
            Piece::Y => 51,
            Piece::X => 49,
            Piece::Ht => 50,
            Piece::Lt => 45,
        }
    }
    /// the site's PIECE_DB key
    pub fn key(self) -> &'static str {
        match self {
            Piece::K => "K",
            Piece::S => "s",
            Piece::H => "h",
            Piece::O => "o",
            Piece::R => "r",
            Piece::Cl => "cl",
            Piece::LoConga => "c",
            Piece::HiConga => "C",
            Piece::Y => "y",
            Piece::X => "x",
            Piece::Ht => "ht",
            Piece::Lt => "lt",
        }
    }
}

/// PIECE_DB: each piece's level under the melody, per kit (band order)
pub fn piece_db(kit: usize, p: Piece) -> f64 {
    use Piece::*;
    match (kit, p) {
        (8, K) => -18.5,
        (9, K) => -15.0,
        (9, HiConga) => -6.5,
        (0, K) => -13.5,
        (0, Ht) => -6.5,
        (1, K) => -13.0,
        (1, Ht) => -4.0,
        (2, K) => -14.5,
        (2, Ht) => -7.5,
        (3, K) => -10.5,
        (3, Cl) => -5.0,
        (5, K) => -13.0,
        (5, LoConga) => -13.0,
        (5, HiConga) => -11.0,
        (6, K) => -14.0,
        (6, LoConga) => -14.0,
        (6, HiConga) => -9.5,
        (7, K) => -15.5,
        (7, Ht) => -12.0,
        (7, Lt) => -11.0,
        (7, S) => -5.0,
        (10, K) => -13.0,
        (4, K) => -15.5,
        (4, S) => -1.0,
        (4, O) => -6.0,
        _ => 0.0,
    }
}
/// KIT_DB: each kit's fader after the drum glue
pub const KIT_DB: [f64; 11] = [-15.0, -20.0, -16.6, -16.2, -6.6, -13.1, -12.9, -10.4, -9.1, -12.4, -21.3];

#[derive(Debug, Clone, Copy, PartialEq)]
enum Src {
    Off,
    Osc,
    Noise,
    /// six squares at the metal ratios (or `ratios` given): one partial set
    Metal,
}

const METAL: [f64; 6] = [1.0, 1.34, 1.61, 1.87, 2.03, 2.45];

#[derive(Debug, Clone)]
struct Layer {
    src: Src,
    o: [Osc; 6],
    nos: usize,
    npos: usize,
    f: [Option<Biq>; 2],
    g: Param,
    /// a fixed gain after the envelope (the hat's metal mix, ng)
    k: f64,
    t0: f64,
    t1: f64,
}

impl Layer {
    fn off(sr: f64) -> Layer {
        let o = Osc::new(sr, Wave::Sine, 100.0);
        Layer { src: Src::Off, o: [o.clone(), o.clone(), o.clone(), o.clone(), o.clone(), o], nos: 0, npos: 0, f: [None, None],
            g: Param::new(1.0), k: 1.0, t0: 0.0, t1: 0.0 }
    }
}

/// One drum hit: up to 5 layers into an output gain (the hat's envelope, a choke) and a pan.
#[derive(Debug, Clone)]
pub struct Drum {
    pub on: bool,
    pub piece: Option<Piece>,
    l: [Layer; 5],
    n: usize,
    out: Param,
    pl: f64,
    pr: f64,
    pub t: f64,
    pub end: f64,
    sr: f64,
}

impl Drum {
    pub fn idle(sr: f64) -> Drum {
        Drum { on: false, piece: None, l: [Layer::off(sr), Layer::off(sr), Layer::off(sr), Layer::off(sr), Layer::off(sr)], n: 0,
            out: Param::new(1.0), pl: 1.0, pr: 1.0, t: 0.0, end: 0.0, sr }
    }
    fn osc(&mut self, wave: Wave, t0: f64, t1: f64) -> &mut Layer {
        let sr = self.sr;
        let l = &mut self.l[self.n];
        self.n += 1;
        l.src = Src::Osc;
        l.o[0] = Osc::new(sr, wave, 440.0);
        l.nos = 1;
        l.f = [None, None];
        l.g = Param::new(1.0);
        l.k = 1.0;
        l.t0 = t0;
        l.t1 = t1;
        l
    }
    fn noise(&mut self, t0: f64, t1: f64, pos: usize) -> &mut Layer {
        let l = &mut self.l[self.n];
        self.n += 1;
        l.src = Src::Noise;
        l.npos = pos;
        l.nos = 0;
        l.f = [None, None];
        l.g = Param::new(1.0);
        l.k = 1.0;
        l.t0 = t0;
        l.t1 = t1;
        l
    }
    fn metal(&mut self, f0: f64, t0: f64, t1: f64) -> &mut Layer {
        let sr = self.sr;
        let l = &mut self.l[self.n];
        self.n += 1;
        l.src = Src::Metal;
        for (i, r) in METAL.iter().enumerate() {
            l.o[i] = Osc::new(sr, Wave::Square, f0 * r);
        }
        l.nos = 6;
        l.f = [None, None];
        l.g = Param::new(1.0);
        l.k = 1.0;
        l.t0 = t0;
        l.t1 = t1;
        l
    }

    /// dHit(v, t, a): `a` already has the piece's PIECE_DB. `kit` in band order, `root` the key (MIDI) for the ride.
    pub fn start(&mut self, p: Piece, t: f64, a: f64, kit: usize, root: f64, rng: &mut Rng, nlen: usize) {
        let sr = self.sr;
        let a = a.min(1.9);
        let tn = &KITTONE[kit % 11];
        let mut r = || rng.next_f32() as f64;
        // nOff: start anywhere in the first 1.6 s of the 2 s noise buffer
        let noff = |x: f64| ((x * 1.6) * sr) as usize % nlen.max(1);
        self.n = 0;
        self.out = Param::new(1.0);
        self.piece = Some(p);
        let mut pan = 0.0;
        let mut end = t;
        match p {
            Piece::K => {
                let dive = if tn.st == ST_808 { tn.kd * 0.6 } else { (tn.kd * 0.35).min(0.12) };
                let l = self.osc(Wave::Sine, t, t + tn.kd + 0.02);
                l.o[0].freq.set(tn.kf, t).exp(tn.ke, t + dive);
                l.g.set(0.85 * a * tn.kv, t).exp(0.001, t + tn.kd);
                end = t + tn.kd + 0.02;
                if tn.kc > 0.05 {
                    let pos = noff(r());
                    let l = self.noise(t, t + 0.03, pos);
                    l.f[0] = Some(Biq::new(sr, BqType::Lowpass, if tn.st == ST_ACOUSTIC { 3200.0 } else { 5500.0 }, 1.0));
                    l.g.set(0.5 * a * tn.kc, t).exp(0.001, t + 0.012);
                }
            }
            Piece::HiConga | Piece::LoConga => {
                let f0 = if p == Piece::HiConga { 300.0 } else { 210.0 };
                let l = self.osc(Wave::Triangle, t, t + 0.22);
                l.o[0].freq.set(f0 * 1.18, t).exp(f0 * 0.68, t + 0.10);
                l.g.set(0.55 * a, t).exp(0.001, t + 0.17);
                pan = (if p == Piece::HiConga { -0.34 } else { 0.30 }) + (r() * 0.12 - 0.06);
                let pos = noff(r());
                let l = self.noise(t, t + 0.05, pos);
                l.f[0] = Some(Biq::new(sr, BqType::Bandpass, f0 * 3.0, 1.0));
                l.g.set(0.16 * a, t).exp(0.001, t + 0.03);
                end = t + 0.22;
            }
            Piece::S => {
                let brush = tn.st == ST_BRUSH;
                let pos = noff(r());
                let l = self.noise(t, t + tn.sd + 0.03, pos);
                l.f[0] = Some(Biq::new(sr, if brush { BqType::Highpass } else { BqType::Bandpass }, tn.sf, if brush { 0.7 } else { 1.1 }));
                l.g.set(0.4 * a * tn.sn, t).exp(0.001, t + tn.sd);
                let l = self.osc(Wave::Triangle, t, t + tn.sd * 0.8 + 0.02);
                l.o[0].freq.set(tn.sb, t).exp(tn.sb * 0.6, t + tn.sd * 0.7);
                l.g.set(0.26 * a * (1.0 - tn.sn * 0.6), t).exp(0.001, t + tn.sd * 0.8);
                pan = -0.10 + (r() * 0.10 - 0.05);
                if tn.st == ST_STICK {
                    let pos = noff(r());
                    let l = self.noise(t, t + 0.02, pos);
                    l.f[0] = Some(Biq::new(sr, BqType::Bandpass, 3200.0, 1.4));
                    l.g.set(0.32 * a, t).exp(0.001, t + 0.007);
                }
                end = t + tn.sd + 0.03;
            }
            Piece::R => {
                let pos = noff(r());
                pan = 0.26 + (r() * 0.14 - 0.07);
                let l = self.noise(t, t + 0.05, pos);
                l.f[0] = Some(Biq::new(sr, BqType::Bandpass, 2100.0, 2.4));
                l.g.set(0.3 * a, t).exp(0.001, t + 0.028);
                let l = self.osc(Wave::Triangle, t, t + 0.05);
                l.o[0].freq.set(420.0, t).exp(210.0, t + 0.02);
                l.g.set(0.16 * a, t).exp(0.001, t + 0.03);
                end = t + 0.05;
            }
            Piece::O => {
                pan = 0.24 + (r() * 0.1 - 0.05);
                let dur = 0.34 + tn.hd * 2.0;
                let lvl = 0.05 * a * (0.5 + tn.hm);
                let l = self.metal(tn.hf * 0.5, t, t + dur + 0.03);
                l.f[0] = Some(Biq::new(sr, BqType::Bandpass, tn.hf * 0.85, 0.7));
                l.f[1] = Some(Biq::new(sr, BqType::Highpass, tn.hf * 0.92, 1.0));
                l.g.set(lvl, t).exp(0.0006, t + dur);
                let hd = dur + 0.05;
                let pos = ((r() * 1.6).min((1.95 - hd).max(0.0)) * sr) as usize % nlen.max(1);
                let l = self.noise(t, t + hd + 0.02, pos);
                l.f[0] = Some(Biq::new(sr, BqType::Highpass, tn.hf, 1.0));
                l.g.set(0.05 * a, t).exp(0.0006, t + hd);
                end = t + dur + 0.07;
            }
            Piece::Y => {
                pan = -0.28;
                let mut f0 = 440.0 * 2f64.powf(((root.round() as i64).rem_euclid(12) as f64 - 9.0) / 12.0);
                while f0 < 880.0 {
                    f0 *= 2.0;
                }
                while f0 >= 1760.0 {
                    f0 /= 2.0;
                }
                for (rr, lv, tau, acc) in [(1.0, 0.034, 0.085, false), (2.0, 0.011, 0.045, true), (3.0, 0.005, 0.028, true)] {
                    let big = lv * a * if acc { a.min(1.4) } else { 1.0 };
                    let l = self.osc(Wave::Sine, t, t + tau * 7.0);
                    l.o[0].freq.value(f0 * rr);
                    l.g.set(0.0001, t).lin(big, t + 0.002).target(0.00001, t + 0.002, tau);
                    end = end.max(t + tau * 7.0);
                }
                let pos = ((r() * 1.6).min(1.95 - 0.008) * sr) as usize % nlen.max(1);
                let l = self.noise(t, t + 0.028, pos);
                l.f[0] = Some(Biq::new(sr, BqType::Highpass, 1800.0, 1.0));
                l.f[1] = Some(Biq::new(sr, BqType::Lowpass, 4200.0, 1.0));
                l.g.set(0.014 * a, t).exp(0.0006, t + 0.008);
            }
            Piece::X => {
                pan = 0.34;
                let cy = tn.cy;
                let l = self.metal(390.0 * cy, t, t + 1.7 + 0.03);
                l.f[0] = Some(Biq::new(sr, BqType::Bandpass, 6200.0 * cy, 0.7));
                l.f[1] = Some(Biq::new(sr, BqType::Highpass, 3600.0 * cy, 1.0));
                l.g.set(0.06 * a, t).exp(0.0006, t + 1.7);
                let pos = ((r() * 1.6).min((1.95 - 1.9f64).max(0.0)) * sr) as usize % nlen.max(1);
                let l = self.noise(t, t + 1.92, pos);
                l.f[0] = Some(Biq::new(sr, BqType::Highpass, 3800.0 * cy, 1.0));
                l.f[1] = Some(Biq::new(sr, BqType::Lowpass, 12500.0, 1.0));
                l.g.set(0.13 * a, t).exp(0.0006, t + 1.9);
                end = t + 1.93;
            }
            Piece::Lt | Piece::Ht => {
                let f = (if p == Piece::Lt { 98.0 } else { 156.0 }) * tn.tm;
                let dur = if p == Piece::Lt { 0.5 } else { 0.38 };
                pan = if p == Piece::Lt { -0.32 } else { 0.16 };
                let l = self.osc(Wave::Sine, t, t + dur + 0.02);
                l.o[0].freq.set(f * 1.45, t).exp(f, t + 0.07);
                l.g.set(0.5 * a, t).exp(0.001, t + dur);
                let l = self.osc(Wave::Sine, t, t + dur * 0.3 + 0.02);
                l.o[0].freq.set(f * 1.59 * 1.3, t).exp(f * 1.59, t + 0.06);
                l.g.set(0.16 * a, t).exp(0.001, t + dur * 0.3);
                let pos = noff(r());
                let l = self.noise(t, t + 0.04, pos);
                l.f[0] = Some(Biq::new(sr, BqType::Bandpass, 1100.0, 0.8));
                l.g.set(0.18 * a, t).exp(0.001, t + 0.025);
                end = t + dur + 0.02;
            }
            Piece::Cl => {
                pan = 0.12;
                let l = self.osc(Wave::Sine, t, t + 0.08);
                l.o[0].freq.value(2500.0);
                l.g.set(0.0001, t).lin(0.17 * a, t + 0.0008).exp(0.0008, t + 0.06);
                let pos = noff(r());
                let l = self.noise(t, t + 0.02, pos);
                l.f[0] = Some(Biq::new(sr, BqType::Bandpass, 3200.0, 2.0));
                l.g.set(0.1 * a, t).exp(0.001, t + 0.008);
                end = t + 0.08;
            }
            Piece::H => {
                pan = 0.22 + (r() * 0.24 - 0.12);
                self.out.set(0.16 * a, t).exp(0.001, t + tn.hd);
                if tn.hm > 0.05 {
                    let l = self.metal(tn.hf * 0.5, t, t + tn.hd + 0.02);
                    l.f[0] = Some(Biq::new(sr, BqType::Bandpass, tn.hf * 0.85, 0.9));
                    l.f[1] = Some(Biq::new(sr, BqType::Highpass, tn.hf, 1.0));
                    l.k = tn.hm * 0.5;
                }
                let pos = noff(r());
                let l = self.noise(t, t + tn.hd + 0.02, pos);
                l.f[0] = Some(Biq::new(sr, BqType::Highpass, tn.hf, 1.0));
                l.k = 1.0 - tn.hm * 0.4;
                end = t + tn.hd + 0.02;
            }
        }
        let (pl, pr) = if pan != 0.0 { pan_gains(pan) } else { (1.0, 1.0) };
        self.pl = pl;
        self.pr = pr;
        self.t = t;
        self.end = end;
        self.on = true;
    }

    /// hatChoke: a new hit on the hi-hat closes this open hat
    pub fn choke(&mut self, t: f64) {
        if self.on && self.piece == Some(Piece::O) && self.end > t {
            self.out.cancel(t);
            self.out.set(1.0, t).target(0.0001, t, 0.012);
        }
    }

    #[inline]
    pub fn tick(&mut self, now: f64, noise: &NoiseBuf) -> (f64, f64) {
        if !self.on || now < self.t {
            return (0.0, 0.0);
        }
        if now >= self.end {
            self.on = false;
            return (0.0, 0.0);
        }
        let mut sum = 0.0;
        for l in self.l[..self.n].iter_mut() {
            if now < l.t0 || now >= l.t1 {
                continue;
            }
            let x = match l.src {
                Src::Off => 0.0,
                Src::Osc => l.o[0].tick(now),
                Src::Noise => {
                    let v = noise.at(l.npos);
                    l.npos += 1;
                    v
                }
                Src::Metal => {
                    let mut s = 0.0;
                    for o in l.o[..l.nos].iter_mut() {
                        s += o.tick(now);
                    }
                    s
                }
            };
            let mut y = x;
            for f in l.f.iter_mut().flatten() {
                y = f.tick(y, now);
            }
            sum += y * l.g.at(now) * l.k;
        }
        let o = sum * self.out.at(now);
        (o * self.pl, o * self.pr)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_drum(p: Piece, kit: usize) -> Vec<f64> {
        let sr = 48000.0;
        let nb = NoiseBuf::new(sr, 2.0, 7);
        let mut rng = Rng::new(3);
        let mut d = Drum::idle(sr);
        d.start(p, 0.01, 1.0, kit, 60.0, &mut rng, nb.d.len());
        (0..(sr as usize)).map(|i| {
            let (l, r) = d.tick(i as f64 / sr, &nb);
            l + r
        }).collect()
    }

    #[test]
    fn every_piece_sounds_and_dies() {
        for p in [Piece::K, Piece::S, Piece::H, Piece::O, Piece::R, Piece::Cl, Piece::LoConga, Piece::HiConga, Piece::Y, Piece::X, Piece::Ht, Piece::Lt] {
            for kit in 0..11 {
                let y = render_drum(p, kit);
                let pk = y.iter().fold(0f64, |m, v| m.max(v.abs()));
                assert!(pk > 0.005 && pk < 3.0, "{:?} kit {} peak {}", p, kit, pk);
                assert!(y.iter().all(|v| v.is_finite()));
                assert!(y[(0.01 * 48000.0) as usize - 2].abs() < 1e-12, "{:?} sounds before its time", p);
                let tail = y[47000..].iter().fold(0f64, |m, v| m.max(v.abs()));
                if p != Piece::X {
                    assert!(tail < 1e-3, "{:?} kit {} still ringing {}", p, kit, tail);
                }
            }
        }
    }

    #[test]
    fn the_kick_dives_from_kf_to_ke() {
        // pop: 150 Hz to 48 Hz over 0.12 s: count zero crossings early and late
        let y = render_drum(Piece::K, 0);
        let zc = |a: usize, b: usize| y[a..b].windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f64 / ((b - a) as f64 / 48000.0);
        let early = zc(1440, 1440 + 960); // 30-50 ms: past the beater click
        let late = zc(48000 / 4, 48000 / 4 + 4800);
        assert!(early > 85.0 && late < 60.0, "early {} late {}", early, late);
    }

    #[test]
    fn lead_rings_at_its_pitch_and_releases() {
        let sr = 48000.0;
        let nb = NoiseBuf::new(sr, 1.0, 1);
        let mut rng = Rng::new(9);
        let mut v = Lead::idle(sr);
        v.start(sr, &LeadSound::default(), 440.0, 100.0, 0.5, None, true, 0.0, 0.0, 0.0, 1, &mut rng, nb.d.len(), None);
        let y: Vec<f64> = (0..48000).map(|i| v.tick(i as f64 / sr, &nb).0).collect();
        let pk = y.iter().fold(0f64, |m, v| m.max(v.abs()));
        assert!(pk > 0.1, "{}", pk);
        let zc = y[2400..9600].windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f64 / 0.15;
        assert!((zc - 440.0).abs() < 15.0, "{}", zc);
        assert!(!v.on || y[47999].abs() < 1e-3);
    }
}
