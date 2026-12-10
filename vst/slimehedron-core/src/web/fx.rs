//! The bus nodes: DynamicsCompressorNode (Chromium's own algorithm, makeup gain and look-ahead included), a
//! WaveShaperNode with 4x oversampling, ConvolverNode (normalised the way the spec says, zero latency), DelayNode.

use std::f64::consts::PI;

// ---- DynamicsCompressorNode -------------------------------------------------------------------------------------
// A port of Blink's DynamicsCompressor (third_party/blink/renderer/platform/audio/dynamics_compressor.cc, BSD): the
// knee curve, the adaptive release polynomial, the 6 ms look-ahead and the perceptual makeup gain
// (pow(1 / Saturate(1), 0.6)). The site's levels were measured through this, so the plugin runs the same.

const PRE_DELAY: f64 = 0.006;
const RZ: [f32; 4] = [0.09, 0.16, 0.42, 0.98];
const SAT_RELEASE: f32 = 0.0025;

fn lin2db(x: f32) -> f32 {
    if x <= 0.0 {
        -1000.0
    } else {
        20.0 * x.log10()
    }
}
fn db2lin(x: f32) -> f32 {
    10f32.powf(x / 20.0)
}

#[derive(Debug, Clone)]
pub struct Compressor {
    pub threshold: f32,
    pub knee: f32,
    pub ratio: f32,
    pub attack: f32,
    pub release: f32,
    sr: f32,
    // static curve
    c_thr: f32,
    c_knee: f32,
    c_ratio: f32,
    lin_thr: f32,
    slope: f32,
    knee_thr: f32,
    db_knee_thr: f32,
    db_yknee_thr: f32,
    k: f32,
    // state
    det: f32,
    gain: f32,
    max_att: f32,
    buf: [Vec<f32>; 2],
    rd: usize,
    wr: usize,
    frame: u32,
    env_rate: f32,
    scaled_desired: f32,
    post: f32,
}

impl Compressor {
    pub fn new(sr: f64, threshold: f32, knee: f32, ratio: f32, attack: f32, release: f32) -> Compressor {
        let n = 1024;
        let pd = ((PRE_DELAY * sr) as usize).min(n - 1);
        let mut c = Compressor {
            threshold,
            knee,
            ratio,
            attack,
            release,
            sr: sr as f32,
            c_thr: f32::NAN,
            c_knee: f32::NAN,
            c_ratio: f32::NAN,
            lin_thr: 0.0,
            slope: 0.0,
            knee_thr: 0.0,
            db_knee_thr: 0.0,
            db_yknee_thr: 0.0,
            k: 0.0,
            det: 0.0,
            gain: 1.0,
            max_att: -1.0,
            buf: [vec![0.0; n], vec![0.0; n]],
            rd: 0,
            wr: pd,
            frame: 0,
            env_rate: 0.0,
            scaled_desired: 1.0,
            post: 1.0,
        };
        c.update_curve();
        c
    }
    fn knee_curve(&self, x: f32, k: f32) -> f32 {
        if x < self.lin_thr {
            return x;
        }
        self.lin_thr + (1.0 - (-(k as f64) * (x - self.lin_thr) as f64).exp() as f32) / k
    }
    fn saturate(&self, x: f32, k: f32) -> f32 {
        if x < self.knee_thr {
            return self.knee_curve(x, k);
        }
        let dbx = lin2db(x);
        db2lin(self.db_yknee_thr + self.slope * (dbx - self.db_knee_thr))
    }
    fn k_at_slope(&self, desired: f32) -> f32 {
        let dbx = self.c_thr + self.c_knee;
        let x = db2lin(dbx);
        let (mut x2, mut dbx2) = (1.0f32, 0.0f32);
        if !(x < self.lin_thr) {
            x2 = x * 1.001;
            dbx2 = lin2db(x2);
        }
        let (mut mink, mut maxk, mut k) = (0.1f32, 10000.0f32, 5.0f32);
        let mut slope = 1.0f32;
        for _ in 0..15 {
            if !(x < self.lin_thr) {
                let dby = lin2db(self.knee_curve(x, k));
                let dby2 = lin2db(self.knee_curve(x2, k));
                slope = (dby2 - dby) / (dbx2 - dbx);
            }
            if slope < desired {
                maxk = k;
            } else {
                mink = k;
            }
            k = (mink * maxk).sqrt();
        }
        k
    }
    fn update_curve(&mut self) {
        if self.threshold == self.c_thr && self.knee == self.c_knee && self.ratio == self.c_ratio {
            return;
        }
        self.c_thr = self.threshold;
        self.lin_thr = db2lin(self.threshold);
        self.c_knee = self.knee;
        self.c_ratio = self.ratio;
        self.slope = 1.0 / self.ratio;
        let k = self.k_at_slope(1.0 / self.ratio);
        self.db_knee_thr = self.threshold + self.knee;
        self.knee_thr = db2lin(self.db_knee_thr);
        self.db_yknee_thr = lin2db(self.knee_curve(self.knee_thr, k));
        self.k = k;
        self.post = (1.0 / self.saturate(1.0, k)).powf(0.6);
    }
    fn division(&mut self) {
        // the per-32-frame part of Process(): the envelope rate toward the detector's desired gain
        self.update_curve();
        let rel_frames = self.sr * self.release;
        let (a, b, c, d, e) = (
            rel_frames * (0.9999999999999998 * RZ[0] + 1.8432219684323923e-16 * RZ[1] - 1.9373394351676423e-16 * RZ[2] + 8.824516011816245e-18 * RZ[3]),
            rel_frames * (-1.5788320352845888 * RZ[0] + 2.3305837032074286 * RZ[1] - 0.9141194204840429 * RZ[2] + 0.1623677525612032 * RZ[3]),
            rel_frames * (0.5334142869106424 * RZ[0] - 1.272736789213631 * RZ[1] + 0.9258856042207512 * RZ[2] - 0.18656310191776226 * RZ[3]),
            rel_frames * (0.08783463138207234 * RZ[0] - 0.1694162967925622 * RZ[1] + 0.08588057951595272 * RZ[2] - 0.00429891410546283 * RZ[3]),
            rel_frames * (-0.042416883008123074 * RZ[0] + 0.1115693827987602 * RZ[1] - 0.09764676325265872 * RZ[2] + 0.028494263462021576 * RZ[3]),
        );
        if !self.det.is_finite() {
            self.det = 1.0;
        }
        let desired = self.det;
        let sd = (desired.clamp(-1.0, 1.0)).asin() / (PI as f32 * 0.5);
        self.scaled_desired = sd;
        let releasing = sd > self.gain;
        let mut diff = if sd == 0.0 {
            if releasing {
                -1.0
            } else {
                1.0
            }
        } else {
            lin2db(self.gain / sd)
        };
        if releasing {
            self.max_att = -1.0;
            if !diff.is_finite() {
                diff = -1.0;
            }
            let x = 0.25 * (diff.clamp(-12.0, 0.0) + 12.0);
            let (x2, x3) = (x * x, x * x * x);
            let x4 = x2 * x2;
            let frames = a + b * x + c * x2 + d * x3 + e * x4;
            self.env_rate = db2lin(5.0 / frames);
        } else {
            if !diff.is_finite() {
                diff = 1.0;
            }
            if self.max_att == -1.0 || self.max_att < diff {
                self.max_att = diff;
            }
            let eff = self.max_att.max(0.5);
            let att_frames = self.attack.max(0.001) * self.sr;
            self.env_rate = 1.0 - (0.25 / eff).powf(1.0 / att_frames);
        }
    }
    /// One stereo frame through the compressor.
    #[inline]
    /// samples of look-ahead (the signal comes out this late)
    pub fn latency(&self) -> usize {
        (self.wr + self.buf[0].len() - self.rd) % self.buf[0].len()
    }
    pub fn tick(&mut self, l: f32, r: f32) -> (f32, f32) {
        if self.frame == 0 {
            self.division();
        }
        self.frame = (self.frame + 1) & 31;
        let n = self.buf[0].len();
        self.buf[0][self.wr] = l;
        self.buf[1][self.wr] = r;
        let inp = l.abs().max(r.abs());
        let shaped = self.saturate(inp, self.k);
        let att = if inp <= 0.0001 { 1.0 } else { shaped / inp };
        let dba = (-lin2db(att)).max(2.0);
        let sat_rate = db2lin(dba / (SAT_RELEASE * self.sr)) - 1.0;
        let rate = if att > self.det { sat_rate } else { 1.0 };
        self.det += (att - self.det) * rate;
        self.det = self.det.min(1.0);
        if !self.det.is_finite() {
            self.det = 1.0;
        }
        if self.env_rate < 1.0 {
            self.gain += (self.scaled_desired - self.gain) * self.env_rate;
        } else {
            self.gain = (self.gain * self.env_rate).min(1.0);
        }
        if self.gain.abs() < 1e-30 {
            self.gain = 0.0;
        }
        let g = self.post * (PI as f32 * 0.5 * self.gain).sin();
        let out = (self.buf[0][self.rd] * g, self.buf[1][self.rd] * g);
        self.rd = (self.rd + 1) % n;
        self.wr = (self.wr + 1) % n;
        out
    }
}

// ---- the inner loops, built twice: plain, and for AVX2 + FMA when the CPU has it (picked once, at run time) ----------

#[inline(always)]
fn dot_any(a: &[f32], b: &[f32]) -> f32 {
    let n = a.len().min(b.len());
    let (a, b) = (&a[..n], &b[..n]);
    let mut acc = [0f32; 16];
    let mut ca = a.chunks_exact(16);
    let mut cb = b.chunks_exact(16);
    for (x, y) in (&mut ca).zip(&mut cb) {
        for k in 0..16 {
            acc[k] += x[k] * y[k];
        }
    }
    let mut s = 0.0;
    for (x, y) in ca.remainder().iter().zip(cb.remainder()) {
        s += x * y;
    }
    let mut h = [0f32; 8];
    for k in 0..8 {
        h[k] = acc[k] + acc[k + 8];
    }
    s + ((h[0] + h[4]) + (h[1] + h[5])) + ((h[2] + h[6]) + (h[3] + h[7]))
}

/// acc += x * h, complex, element by element (the convolver's spectra, split into real and imaginary parts)
#[inline(always)]
fn cmac_any(ar: &mut [f32], ai: &mut [f32], xr: &[f32], xi: &[f32], hr: &[f32], hi: &[f32]) {
    let n = ar.len().min(ai.len()).min(xr.len()).min(xi.len()).min(hr.len()).min(hi.len());
    let (ar, ai, xr, xi, hr, hi) = (&mut ar[..n], &mut ai[..n], &xr[..n], &xi[..n], &hr[..n], &hi[..n]);
    for i in 0..n {
        ar[i] += xr[i] * hr[i] - xi[i] * hi[i];
        ai[i] += xr[i] * hi[i] + xi[i] * hr[i];
    }
}

// The core forbids `unsafe`, so there is no hand-picked AVX path: these loops are written so the compiler makes SSE2
// vector code of them on every x86-64 (and SIMD128 on WASM).
#[inline]
fn dot(a: &[f32], b: &[f32]) -> f32 {
    dot_any(a, b)
}

#[inline]
fn cmac(ar: &mut [f32], ai: &mut [f32], xr: &[f32], xi: &[f32], hr: &[f32], hi: &[f32]) {
    cmac_any(ar, ai, xr, xi, hr, hi)
}

// ---- WaveShaperNode, oversample '4x' ----------------------------------------------------------------------------

const OS: usize = 4;
const TAPS: usize = 48; // per phase: a 192-tap windowed sinc at 4x

/// A curve (WebAudio's mapping: x in -1..1 across the table, linear between points, held past the ends) run at 4x the
/// sample rate, so the harmonics a shaper makes do not fold back down as noise (Chromium oversamples the same way).
/// The histories are kept twice over (a "doubled ring"), so every filter reads one straight run of memory.
#[derive(Debug, Clone)]
pub struct Shaper {
    curve: Vec<f32>,
    #[cfg_attr(not(test), allow(dead_code))]
    h: Vec<f32>,         // the low-pass, TAPS*OS long, gain OS for the interpolator
    hp: Vec<Vec<f32>>,   // per phase, oldest-first: hp[p][j] = h[(TAPS-1-j)*OS + p]
    hrev: Vec<f32>,      // the low-pass reversed (oldest-first), for the decimator
    up: Vec<f32>,        // input history, 2*TAPS (doubled ring)
    upi: usize,
    down: Vec<f32>,      // oversampled history, 2*TAPS*OS (doubled ring)
    downi: usize,
}

impl Shaper {
    pub fn new(curve: Vec<f32>) -> Shaper {
        let n = TAPS * OS;
        let fc = 0.5 / OS as f64 * 0.9; // just under the original Nyquist
        let mut h = vec![0f32; n];
        let mid = (n - 1) as f64 / 2.0;
        let mut sum = 0.0;
        for (i, hv) in h.iter_mut().enumerate() {
            let x = i as f64 - mid;
            let s = if x == 0.0 { 2.0 * fc } else { (2.0 * PI * fc * x).sin() / (PI * x) };
            // Blackman-Harris window
            let w = 0.35875 - 0.48829 * (2.0 * PI * i as f64 / (n - 1) as f64).cos() + 0.14128 * (4.0 * PI * i as f64 / (n - 1) as f64).cos()
                - 0.01168 * (6.0 * PI * i as f64 / (n - 1) as f64).cos();
            *hv = (s * w) as f32;
            sum += s * w;
        }
        for hv in h.iter_mut() {
            *hv /= sum as f32;
        }
        let hp = (0..OS).map(|p| (0..TAPS).map(|j| h[(TAPS - 1 - j) * OS + p]).collect()).collect();
        let hrev = h.iter().rev().copied().collect();
        Shaper { curve, h, hp, hrev, up: vec![0.0; 2 * TAPS], upi: 0, down: vec![0.0; 2 * TAPS * OS], downi: 0 }
    }
    /// The site's tape curve: tanh(k x)/k over 1024 points
    pub fn tanh_curve(k: f64) -> Vec<f32> {
        let n = 1024;
        (0..n).map(|i| {
            let x = i as f64 / (n - 1) as f64 * 2.0 - 1.0;
            ((k * x).tanh() / k) as f32
        }).collect()
    }
    /// The output ceiling: a hard clamp at +-ceil over 2048 points
    pub fn clamp_curve(ceil: f64) -> Vec<f32> {
        let n = 2048;
        (0..n).map(|i| {
            let x = i as f64 / (n - 1) as f64 * 2.0 - 1.0;
            x.clamp(-ceil, ceil) as f32
        }).collect()
    }
    #[inline]
    fn shape(&self, x: f32) -> f32 {
        let n = self.curve.len();
        let v = (n - 1) as f32 * 0.5 * (x + 1.0);
        if v <= 0.0 {
            return self.curve[0];
        }
        if v >= (n - 1) as f32 {
            return self.curve[n - 1];
        }
        let k = v as usize;
        let f = v - k as f32;
        self.curve[k] + (self.curve[k + 1] - self.curve[k]) * f
    }
    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        // upsample: zero-stuffed input through the low-pass, one polyphase branch per output
        self.up[self.upi] = x;
        self.up[self.upi + TAPS] = x;
        self.upi = (self.upi + 1) % TAPS;
        let nd = TAPS * OS;
        for p in 0..OS {
            let acc = dot(&self.up[self.upi..self.upi + TAPS], &self.hp[p]);
            let s = self.shape(acc * OS as f32);
            self.down[self.downi] = s;
            self.down[self.downi + nd] = s;
            self.downi = (self.downi + 1) % nd;
        }
        // downsample: the low-pass at the high rate, read once per original sample
        dot(&self.down[self.downi..self.downi + nd], &self.hrev)
    }
    #[cfg(test)]
    fn tick_slow(&mut self, x: f32, up: &mut Vec<f32>, down: &mut Vec<f32>) -> f32 {
        // the plain textbook loops, to check the fast one against
        up.insert(0, x);
        up.truncate(TAPS);
        for p in 0..OS {
            let mut acc = 0.0f32;
            for t in 0..TAPS {
                acc += up.get(t).copied().unwrap_or(0.0) * self.h[t * OS + p];
            }
            down.insert(0, self.shape(acc * OS as f32));
        }
        down.truncate(TAPS * OS);
        let mut y = 0.0;
        for (t, hv) in self.h.iter().enumerate() {
            y += down.get(t).copied().unwrap_or(0.0) * hv;
        }
        y
    }
    /// samples this adds: the two filters' group delay ((n-1)/2 at the high rate each), in original samples
    pub fn latency(&self) -> f64 {
        (TAPS * OS - 1) as f64 / OS as f64
    }
}

// ---- ConvolverNode ----------------------------------------------------------------------------------------------

/// Radix-2 complex FFT, in place
fn fft(re: &mut [f64], im: &mut [f64], inv: bool, tw: &[(f64, f64)]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let step = n / len;
        for s in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (wr, mut wi) = tw[k * step];
                if inv {
                    wi = -wi;
                }
                let (ar, ai) = (re[s + k + len / 2], im[s + k + len / 2]);
                let (tr, ti) = (ar * wr - ai * wi, ar * wi + ai * wr);
                re[s + k + len / 2] = re[s + k] - tr;
                im[s + k + len / 2] = im[s + k] - ti;
                re[s + k] += tr;
                im[s + k] += ti;
            }
        }
        len <<= 1;
    }
    if inv {
        let f = 1.0 / n as f64;
        for i in 0..n {
            re[i] *= f;
            im[i] *= f;
        }
    }
}

const B: usize = 512;
const NB: usize = B + 1; // the bins a real signal of 2B samples needs (the rest are their mirror images)

/// A stereo IR, each side its own convolution (a 2-channel input and 2-channel IR: left with left, right with right,
/// as the spec says), uniformly partitioned in the frequency domain. The room's first 16 ms are silent (pre-delay), so
/// the block's latency is taken out of the IR's head: the output is not late.
///
/// Speed: both sides go through ONE complex FFT (left as the real part, right as the imaginary part), the spectra are
/// multiplied over the B+1 bins a real signal has (not 2B), in f32, with AVX2 when the CPU has it.
#[derive(Debug, Clone)]
pub struct Convolver {
    np: usize,
    // per channel: np partitions of NB bins, one flat run each for the real and the imaginary parts
    hr: [Vec<f32>; 2],
    hi: [Vec<f32>; 2],
    xr: [Vec<f32>; 2], // the input spectra, a ring of np slots
    xi: [Vec<f32>; 2],
    head: usize,
    inb: [Vec<f64>; 2],     // the block being filled
    prev: [Vec<f64>; 2],    // the last block (overlap-save)
    outb: [Vec<f64>; 2],    // the output block being read out
    pos: usize,
    tw: Vec<(f64, f64)>,
    scale: f64,
    wr: Vec<f64>,
    wi: Vec<f64>,
    ar: [Vec<f32>; 2],
    ai: [Vec<f32>; 2],
}

impl Convolver {
    /// `ir` is two channels; the first `B` samples of each must be silent (they are dropped to take the latency out)
    pub fn new(ir: [&[f32]; 2], sr: f64) -> Convolver {
        let n2 = 2 * B;
        let tw: Vec<(f64, f64)> = (0..n2 / 2).map(|k| {
            let a = -2.0 * PI * k as f64 / n2 as f64;
            (a.cos(), a.sin())
        }).collect();
        // the spec's normalisation (Chromium Reverb::CalculateNormalizationScale)
        let len = ir[0].len().max(1);
        let mut pw = 0.0;
        for c in ir.iter() {
            for &x in c.iter() {
                pw += (x as f64) * (x as f64);
            }
        }
        let power = (pw / (2.0 * len as f64)).sqrt().max(0.000125);
        let scale = 1.0 / power * 0.00125 * (44100.0 / sr);
        let np = ir.iter().map(|c| (c.len().saturating_sub(B) + B - 1) / B).max().unwrap_or(0).max(1);
        let mut hr = [vec![0f32; np * NB], vec![0f32; np * NB]];
        let mut hi = [vec![0f32; np * NB], vec![0f32; np * NB]];
        let mut re = vec![0.0; n2];
        let mut im = vec![0.0; n2];
        for ch in 0..2 {
            let h = &ir[ch][B.min(ir[ch].len())..];
            for p in 0..np {
                re.fill(0.0);
                im.fill(0.0);
                for i in 0..B {
                    if let Some(&v) = h.get(p * B + i) {
                        re[i] = v as f64 * scale;
                    }
                }
                fft(&mut re, &mut im, false, &tw);
                for k in 0..NB {
                    hr[ch][p * NB + k] = re[k] as f32;
                    hi[ch][p * NB + k] = im[k] as f32;
                }
            }
        }
        Convolver {
            np,
            hr,
            hi,
            xr: [vec![0f32; np * NB], vec![0f32; np * NB]],
            xi: [vec![0f32; np * NB], vec![0f32; np * NB]],
            head: 0,
            inb: [vec![0.0; B], vec![0.0; B]],
            prev: [vec![0.0; B], vec![0.0; B]],
            outb: [vec![0.0; B], vec![0.0; B]],
            pos: 0,
            tw,
            scale,
            wr: vec![0.0; n2],
            wi: vec![0.0; n2],
            ar: [vec![0f32; NB], vec![0f32; NB]],
            ai: [vec![0f32; NB], vec![0f32; NB]],
        }
    }
    pub fn scale(&self) -> f64 {
        self.scale
    }
    fn block(&mut self) {
        let n2 = 2 * B;
        let np = self.np;
        self.head = (self.head + np - 1) % np;
        // both input spectra from one FFT: z = left + i right (overlap-save: the last block, then this one)
        for i in 0..B {
            self.wr[i] = self.prev[0][i];
            self.wr[B + i] = self.inb[0][i];
            self.wi[i] = self.prev[1][i];
            self.wi[B + i] = self.inb[1][i];
        }
        fft(&mut self.wr, &mut self.wi, false, &self.tw);
        let s = self.head * NB;
        for k in 0..NB {
            let m = (n2 - k) % n2;
            let (zr, zi, cr, ci) = (self.wr[k], self.wi[k], self.wr[m], -self.wi[m]);
            // L = (Z[k] + conj Z[-k]) / 2, R = (Z[k] - conj Z[-k]) / 2i
            self.xr[0][s + k] = (0.5 * (zr + cr)) as f32;
            self.xi[0][s + k] = (0.5 * (zi + ci)) as f32;
            self.xr[1][s + k] = (0.5 * (zi - ci)) as f32;
            self.xi[1][s + k] = (-0.5 * (zr - cr)) as f32;
        }
        for ch in 0..2 {
            self.ar[ch].fill(0.0);
            self.ai[ch].fill(0.0);
            for p in 0..np {
                let slot = ((self.head + p) % np) * NB;
                let (a, b) = (slot, p * NB);
                let (ar, ai) = (&mut self.ar[ch], &mut self.ai[ch]);
                cmac(ar, ai, &self.xr[ch][a..a + NB], &self.xi[ch][a..a + NB], &self.hr[ch][b..b + NB], &self.hi[ch][b..b + NB]);
            }
        }
        // back: Y = YL + i YR over all 2B bins (each side's upper half is the mirror of its lower), one inverse FFT
        for k in 0..n2 {
            let (j, conj) = if k < NB { (k, 1.0) } else { (n2 - k, -1.0) };
            let (lr, li) = (self.ar[0][j] as f64, self.ai[0][j] as f64 * conj);
            let (rr, ri) = (self.ar[1][j] as f64, self.ai[1][j] as f64 * conj);
            self.wr[k] = lr - ri;
            self.wi[k] = li + rr;
        }
        fft(&mut self.wr, &mut self.wi, true, &self.tw);
        for i in 0..B {
            self.outb[0][i] = self.wr[B + i];
            self.outb[1][i] = self.wi[B + i];
        }
        for ch in 0..2 {
            self.prev[ch].copy_from_slice(&self.inb[ch]);
        }
    }
    #[inline]
    pub fn tick(&mut self, l: f64, r: f64) -> (f64, f64) {
        let out = (self.outb[0][self.pos], self.outb[1][self.pos]);
        self.inb[0][self.pos] = l;
        self.inb[1][self.pos] = r;
        self.pos += 1;
        if self.pos == B {
            self.pos = 0;
            self.block();
        }
        out
    }
}

// ---- DelayNode --------------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct DelayLine {
    buf: Vec<f64>,
    w: usize,
    sr: f64,
}

impl DelayLine {
    pub fn new(sr: f64, max_secs: f64) -> DelayLine {
        DelayLine { buf: vec![0.0; (sr * max_secs) as usize + 4], w: 0, sr }
    }
    /// Read `secs` back (linear interpolation, as DelayNode), then write `x`.
    #[inline]
    pub fn tick(&mut self, x: f64, secs: f64) -> f64 {
        let n = self.buf.len();
        let d = (secs * self.sr).clamp(1.0, (n - 2) as f64);
        let rp = self.w as f64 - d + n as f64;
        let i = rp.floor() as usize;
        let f = rp - rp.floor();
        let a = self.buf[i % n];
        let b = self.buf[(i + 1) % n];
        let y = a + (b - a) * f;
        self.buf[self.w] = x;
        self.w = (self.w + 1) % n;
        y
    }
    /// read only (for a feedback loop: read first, write the loop's sum after)
    #[inline]
    pub fn read(&self, secs: f64) -> f64 {
        let n = self.buf.len();
        let d = (secs * self.sr).clamp(1.0, (n - 2) as f64);
        let rp = self.w as f64 - d + n as f64;
        let i = rp.floor() as usize;
        let f = rp - rp.floor();
        let a = self.buf[i % n];
        let b = self.buf[(i + 1) % n];
        a + (b - a) * f
    }
    #[inline]
    pub fn write(&mut self, x: f64) {
        let n = self.buf.len();
        self.buf[self.w] = if x.abs() < 1e-25 { 0.0 } else { x };
        self.w = (self.w + 1) % n;
    }
    pub fn clear(&mut self) {
        for v in self.buf.iter_mut() {
            *v = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compressor_makeup_and_squash() {
        // a quiet signal under the threshold comes out LOUDER (the makeup gain), a loud one is held down
        let sr = 48000.0;
        let mut c = Compressor::new(sr, -16.0, 8.0, 3.2, 0.004, 0.12);
        let mut pk_q: f32 = 0.0;
        for i in 0..48000 {
            let x = 0.05 * (2.0 * PI * 200.0 * i as f64 / sr).sin() as f32;
            let (l, _) = c.tick(x, x);
            if i > 24000 {
                pk_q = pk_q.max(l.abs());
            }
        }
        assert!(pk_q > 0.06, "makeup gain missing: {}", pk_q);
        let mut c2 = Compressor::new(sr, -16.0, 8.0, 3.2, 0.004, 0.12);
        let mut pk_l: f32 = 0.0;
        for i in 0..48000 {
            let x = 0.9 * (2.0 * PI * 200.0 * i as f64 / sr).sin() as f32;
            let (l, _) = c2.tick(x, x);
            if i > 24000 {
                pk_l = pk_l.max(l.abs());
            }
        }
        assert!(pk_l < 0.9 * c2.post, "no squash: {} post {}", pk_l, c2.post);
    }

    #[test]
    fn convolver_matches_direct_convolution() {
        let sr = 48000.0;
        let mut ir = vec![0f32; 3000];
        for (i, v) in ir.iter_mut().enumerate().skip(B + 3) {
            *v = ((i * 7919 % 101) as f32 / 101.0 - 0.5) * (-(i as f32) / 800.0).exp();
        }
        // the right side has its own IR and its own input: the two must not leak into each other (they share one FFT)
        let mut ir2 = vec![0f32; 2500];
        for (i, v) in ir2.iter_mut().enumerate().skip(B + 40) {
            *v = ((i * 104729 % 89) as f32 / 89.0 - 0.5) * (-(i as f32) / 500.0).exp();
        }
        let mut c = Convolver::new([&ir, &ir2], sr);
        let x: Vec<f64> = (0..4000).map(|i| if i % 997 == 0 { 1.0 } else { ((i * 31 % 17) as f64 - 8.0) / 50.0 }).collect();
        let x2: Vec<f64> = (0..4000).map(|i| if i % 613 == 0 { -0.7 } else { ((i * 13 % 23) as f64 - 11.0) / 40.0 }).collect();
        let (mut y, mut y2) = (vec![], vec![]);
        for (&v, &v2) in x.iter().zip(&x2) {
            let (a, b) = c.tick(v, v2);
            y.push(a);
            y2.push(b);
        }
        let direct = |x: &[f64], ir: &[f32], n: usize| {
            let mut d = 0.0;
            for k in 0..ir.len() {
                if n >= k {
                    d += x[n - k] * ir[k] as f64;
                }
            }
            d * c.scale()
        };
        // the spectra are f32: each output within a millionth of the signal's size (-120 dB) of the exact sum
        let size = |x: &[f64], ir: &[f32]| (1000..4000).map(|n| direct(x, ir, n).abs()).fold(0.0, f64::max);
        let (s1, s2) = (size(&x, &ir), size(&x2, &ir2));
        for n in [600usize, 1500, 2600, 3999] {
            let (d, d2) = (direct(&x, &ir, n), direct(&x2, &ir2, n));
            assert!((y[n] - d).abs() < 1e-6 * s1, "left n {} got {} want {}", n, y[n], d);
            assert!((y2[n] - d2).abs() < 1e-6 * s2, "right n {} got {} want {}", n, y2[n], d2);
        }
    }

    #[test]
    fn shaper_fast_matches_textbook() {
        let mut fast = Shaper::new(Shaper::tanh_curve(2.2));
        let mut slow = fast.clone();
        let (mut up, mut down) = (vec![], vec![]);
        for i in 0..3000 {
            let x = 1.3 * (2.0 * PI * 330.0 * i as f64 / 48000.0).sin() as f32 + if i % 500 == 0 { 0.8 } else { 0.0 };
            let (a, b) = (fast.tick(x), slow.tick_slow(x, &mut up, &mut down));
            assert!((a - b).abs() < 2e-6, "i {} fast {} slow {}", i, a, b);
        }
    }

    #[test]
    fn shaper_clamps_and_passes() {
        let mut s = Shaper::new(Shaper::clamp_curve(0.891));
        let mut pk: f32 = 0.0;
        for i in 0..4800 {
            let y = s.tick(1.5 * (2.0 * PI * 100.0 * i as f64 / 48000.0).sin() as f32);
            pk = pk.max(y.abs());
        }
        assert!(pk < 0.93 && pk > 0.85, "{}", pk);
    }
}
