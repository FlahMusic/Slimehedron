//! THE DRAWN TANK (ADR 0021, 0023): the tank is what a person drew. The window works the drawing out with the site's own
//! `doodle.js` (its outline, and how that shape shakes as a drum skin) and hands the answer over as one line of text; the
//! song keeps the same line, so a project plays its drawing with no window open. Here: that line read and checked, the
//! sound of each wall ([`ring`], the site's), and the walls the notes bounce on (the site's doodStep, doodHold).

use super::{BR, CX, CY, MAX_WALLS, R};
use crate::music::scales::Scale;

/// The note `ring` is made at, and its sample rate.
pub const BASE: f64 = 261.6256;
pub const RING_SR: f64 = 44100.0;
/// The distance grid's side: the slime reads it a thousand times a tick.
const SN: usize = 73;

#[derive(Debug)]
pub struct Drawing {
    /// The line it came as.
    pub text: String,
    /// The walls' corners, tank px, wound so that a wall's inside is on its left (-dy, dx).
    pub px: Vec<(f64, f64)>,
    /// Each wall's place from the longest (0, the lowest note) to the shortest.
    pub rank: Vec<usize>,
    /// The roomiest place inside.
    pub core: (f64, f64),
    /// The longest wall: what a key played by hand rings.
    pub belly: usize,
    pub area: f64,
    /// The drawing's own notes. Leaked: a scale is `&'static` all through the engine, and a drawing's is ~100 bytes.
    pub scale: &'static Scale,
    /// What each wall sounds like, at [`BASE`].
    pub rings: Vec<Vec<f32>>,
    sd: Vec<f64>,
}
impl PartialEq for Drawing {
    fn eq(&self, o: &Drawing) -> bool { self.text == o.text }
}

fn seg_dist(x: f64, y: f64, a: (f64, f64), b: (f64, f64)) -> f64 {
    let (ex, ey) = (b.0 - a.0, b.1 - a.1);
    let l = (ex * ex + ey * ey).max(1e-12);
    let t = (((x - a.0) * ex + (y - a.1) * ey) / l).clamp(0.0, 1.0);
    (x - a.0 - t * ex).hypot(y - a.1 - t * ey)
}
pub fn inside(x: f64, y: f64, v: &[(f64, f64)]) -> bool {
    let mut c = false;
    let mut j = v.len() - 1;
    for i in 0..v.len() {
        let (a, b) = (v[i], v[j]);
        if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 { c = !c; }
        j = i;
    }
    c
}
fn nums(t: &str, sep: char, max: usize) -> Option<Vec<f64>> {
    let v: Option<Vec<f64>> = t.split(sep).take(max + 1).map(|q| q.parse::<f64>().ok().filter(|x| x.is_finite())).collect();
    v.filter(|v| !v.is_empty() && v.len() <= max)
}

/// The site's `ring`: every mode as loud as it moves at that wall, dying away, 1.5 s.
fn ring(ratio: &[f64], amp: &[f64]) -> Vec<f32> {
    let sr = RING_SR;
    let n = (sr * 1.5).round() as usize;
    let mut o = vec![0.0f64; n];
    for (&r, &a) in ratio.iter().zip(amp) {
        let w = std::f64::consts::TAU * BASE * r / sr;
        if a.abs() < 0.012 || w > 1.4 { continue; }
        let t = 1.25 / r.powf(1.15);
        let k = (-6.9078 / (t * sr)).exp();
        let (c, k2) = (2.0 * k * w.cos(), k * k);
        let (mut y1, mut y2) = (-w.sin() * a / k, -(2.0 * w).sin() * a / k2);
        for q in o.iter_mut() {
            let y0 = c * y1 - k2 * y2;
            *q += y0;
            y2 = y1;
            y1 = y0;
        }
    }
    let f = (sr * 0.02).round() as usize;
    for i in 0..f { o[n - 1 - i] *= i as f64 / f as f64; }
    let q = (sr * 0.15).round() as usize;
    let e: f64 = o[..q].iter().map(|x| x * x).sum();
    let p = o.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let s = (0.577 / (e / q as f64).sqrt().max(1e-9)).min(2.0 / p.max(1e-9)); // as loud as the triangle wave it stands in for
    o.iter().map(|x| (x * s) as f32).collect()
}

impl Drawing {
    /// `poly/ratios/walls' modes/scale/ink`: `x,y,x,y..` in -1..1, `r,r..`, `a,a..;a,a..` (one list a wall), cents, and the
    /// crayon lines (whole numbers, only the window reads them). None for anything that is not a drawing.
    pub fn parse(text: &str) -> Option<Drawing> {
        if text.len() > 24_000 || !text.bytes().all(|b| b.is_ascii_digit() || b"-.,;/".contains(&b)) { return None; }
        let part: Vec<&str> = text.split('/').collect();
        let [poly, ratio, amps, scale, ink] = part[..] else { return None };
        let p = nums(poly, ',', 60)?;
        if p.len() % 2 != 0 || !(3..=30).contains(&(p.len() / 2)) || p.iter().any(|v| v.abs() > 1.02) { return None; }
        let px: Vec<(f64, f64)> = p.chunks(2).map(|q| (CX + q[0] * R, CY + q[1] * R)).collect();
        let n = px.len();
        let len = |i: usize| (px[(i + 1) % n].0 - px[i].0).hypot(px[(i + 1) % n].1 - px[i].1);
        if (0..n).any(|i| len(i) < 0.5) { return None; }
        let area = (0..n).map(|i| px[i].0 * px[(i + 1) % n].1 - px[(i + 1) % n].0 * px[i].1).sum::<f64>() / 2.0;
        if area < 400.0 { return None; } // (wound the other way it is negative)
        let ratio = nums(ratio, ',', 16)?;
        if (ratio[0] - 1.0).abs() > 1e-6 || ratio.windows(2).any(|w| w[1] < w[0]) || ratio[ratio.len() - 1] > 60.0 { return None; }
        let amps: Option<Vec<Vec<f64>>> = amps.split(';').take(31).map(|w| nums(w, ',', 16).filter(|v| v.len() == ratio.len() && v.iter().all(|a| a.abs() <= 1.5))).collect();
        let amps = amps.filter(|a| a.len() == n)?;
        let sc = nums(scale, ',', 12)?;
        if sc.len() < 3 || sc[0] != 0.0 || sc[sc.len() - 1] >= 1200.0 || sc.windows(2).any(|w| w[1] - w[0] < 20.0) { return None; }
        let strokes: Option<Vec<usize>> = ink.split(';').take(25).map(|s| nums(s, ',', 321).filter(|v| v.len() >= 3 && v.len() % 2 == 1 && v.iter().all(|x| x.fract() == 0.0 && x.abs() <= 1001.0) && (0.0..6.0).contains(&v[0])).map(|v| v.len())).collect();
        strokes.filter(|s| s.len() <= 24 && s.iter().sum::<usize>() < 1500)?;
        let mut by: Vec<usize> = (0..n).collect();
        by.sort_by(|&a, &b| len(b).total_cmp(&len(a)));
        let mut rank = vec![0; n];
        for (k, &i) in by.iter().enumerate() { rank[i] = k; }
        let mut d = Drawing { text: text.to_string(), belly: by[0], rank, area, core: (CX, CY), sd: vec![0.0; SN * SN],
            rings: amps.iter().map(|a| ring(&ratio, a)).collect(),
            scale: Box::leak(Box::new(Scale { id: "doodle", name: "your drawing", cents: Box::leak(sc.iter().map(|&c| c as f32).collect::<Vec<_>>().into_boxed_slice()) })), px };
        let mut best = f64::NEG_INFINITY;
        for j in 0..SN { for i in 0..SN {
            let at = |k: usize| (k as f64 / (SN - 1) as f64 * 2.0 - 1.0) * R;
            let (x, y) = (CX + at(i), CY + at(j));
            let v = d.depth(x, y);
            d.sd[j * SN + i] = v;
            if v > best { best = v; d.core = (x, y); }
        } }
        if best < BR + 2.0 { return None; } // no room for a note
        Some(d)
    }
    /// How far inside a point is (below 0: outside).
    fn depth(&self, x: f64, y: f64) -> f64 {
        let n = self.px.len();
        let d = (0..n).map(|i| seg_dist(x, y, self.px[i], self.px[(i + 1) % n])).fold(f64::INFINITY, f64::min);
        if inside(x, y, &self.px) { d } else { -d }
    }
    /// The same, read off the grid. A drawing touches the grid's own edge: past it, how far past counts too.
    fn at(&self, x: f64, y: f64) -> f64 {
        let past = ((x - CX).abs() - R).max((y - CY).abs() - R).max(0.0);
        let s = (SN - 1) as f64 / (2.0 * R);
        let u = ((x - CX) * s + (SN - 1) as f64 / 2.0).clamp(0.0, SN as f64 - 1.001);
        let v = ((y - CY) * s + (SN - 1) as f64 / 2.0).clamp(0.0, SN as f64 - 1.001);
        let (i, j) = (u as usize, v as usize);
        let (a, b, g) = (u - i as f64, v - j as f64, &self.sd);
        (g[j * SN + i] * (1.0 - a) + g[j * SN + i + 1] * a) * (1.0 - b) + (g[(j + 1) * SN + i] * (1.0 - a) + g[(j + 1) * SN + i + 1] * a) * b - past
    }
    /// The way deeper in.
    fn inward(&self, x: f64, y: f64) -> (f64, f64) {
        let h = 4.0;
        let (gx, gy) = (self.at(x + h, y) - self.at(x - h, y), self.at(x, y + h) - self.at(x, y - h));
        let l = gx.hypot(gy);
        if l > 1e-6 { return (gx / l, gy / l); }
        let (dx, dy) = (self.core.0 - x, self.core.1 - y);
        let m = dx.hypot(dy);
        if m > 1e-6 { (dx / m, dy / m) } else { (0.0, 1.0) }
    }
    /// A drop of slime kept in: (x, y, vx, vy) of a drop of radius r.
    pub fn hold(&self, x: &mut f64, y: &mut f64, vx: &mut f64, vy: &mut f64, r: f64) {
        let d = self.at(*x, *y);
        if d >= r { return; }
        let (nx, ny) = self.inward(*x, *y);
        *x += (r - d) * nx;
        *y += (r - d) * ny;
        let vn = *vx * nx + *vy * ny;
        if vn < 0.0 { *vx -= 1.7 * vn * nx; *vy -= 1.7 * vn * ny; }
    }
    /// The nearest place a ball fits.
    pub fn fit(&self, mut x: f64, mut y: f64) -> (f64, f64) {
        for _ in 0..30 {
            let d = self.depth(x, y);
            if d >= BR + 1.0 { return (x, y); }
            let (nx, ny) = self.inward(x, y);
            let m = (BR + 2.0 - d).max(2.0);
            x += nx * m;
            y += ny * m;
        }
        self.core
    }
    /// The wall a ball at (x, y) touches, and the way off it: (wall, nx, ny, the point on the wall).
    pub fn touch(&self, x: f64, y: f64) -> Option<(usize, f64, f64, f64, f64)> {
        let into = inside(x, y, &self.px);
        let (mut bd, mut hit) = (if into { BR } else { f64::INFINITY }, None);
        let n = self.px.len();
        for i in 0..n {
            let (a, b) = (self.px[i], self.px[(i + 1) % n]);
            let (ex, ey) = (b.0 - a.0, b.1 - a.1);
            let t = (((x - a.0) * ex + (y - a.1) * ey) / (ex * ex + ey * ey).max(1e-9)).clamp(0.0, 1.0);
            let (cx, cy) = (a.0 + t * ex, a.1 + t * ey);
            let d = (x - cx).hypot(y - cy);
            if d < bd {
                bd = d;
                let l = ex.hypot(ey).max(1e-9);
                // off a corner that pokes in: away from the corner
                let (nx, ny) = if into && d > 1e-6 { ((x - cx) / d, (y - cy) / d) } else { (-ey / l, ex / l) };
                hit = Some((i, nx, ny, cx, cy));
            }
        }
        debug_assert!(n <= MAX_WALLS);
        hit
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Clock, Tank, TankSettings, DRAWN, FIXED};
    use super::*;
    use std::sync::Arc;

    /// The drawings the site worked out (`_dev/drawn-golden.js`): (name, line, a few samples of each wall's ring).
    fn golden() -> Vec<(String, String, Vec<Vec<f64>>)> {
        include_str!("drawn_golden.txt").split("\n\n").filter(|b| !b.trim().is_empty()).map(|b| {
            let mut l = b.trim().lines();
            (l.next().unwrap().into(), l.next().unwrap().into(), l.map(|r| r.split(' ').map(|v| v.parse().unwrap()).collect()).collect())
        }).collect()
    }

    #[test]
    fn a_wall_rings_as_on_the_site() {
        for (name, text, rings) in golden() {
            let d = Drawing::parse(&text).unwrap();
            assert_eq!(d.rings.len(), rings.len());
            let mut worst = 0.0f64;
            for (r, g) in d.rings.iter().zip(&rings) {
                for (k, v) in [100, 1000, 5000, 20000, 60000].iter().zip(g) { worst = worst.max((r[*k] as f64 - v).abs()); }
            }
            assert!(worst < 0.01, "{name}: {worst}"); // (the line is rounded to 4 places)
            assert!(d.rings.windows(2).any(|w| w[0][1000] != w[1][1000]), "{name}: every wall sounds the same");
        }
    }

    #[test]
    fn a_drawing_holds_its_notes_and_its_slime() {
        for (name, text, _) in golden() {
            let d = Arc::new(Drawing::parse(&text).unwrap());
            let mut t = Tank::new(TankSettings { octs: 2, ..TankSettings::default() }, 7);
            t.set_drawing(Some(d.clone()));
            t.set_settings(TankSettings { imp: DRAWN, octs: 2, ..TankSettings::default() });
            t.start(0.0);
            let mut struck = vec![0; d.px.len()];
            let (mut hits, mut out, mut spilt, mut seen) = (0, 0, 0, 0);
            for i in 0..(60 * 60 * 3) {
                let now = i as f64 * FIXED;
                for h in t.tick(&Clock { now_ms: now, bpm: 100.0, playing: true }).to_vec() { hits += 1; struck[h.wall.unwrap()] += 1; }
                if i % 144 == 143 { t.on_bar(); }
                for b in t.balls() { seen += 1; if !inside(b.x, b.y, &d.px) { out += 1; } }
                if i % 60 == 0 { for p in t.goo().drops() { if p.pooled && d.depth(p.x, p.y) < -3.0 { spilt += 1; } } }
            }
            let bars = 75.0;
            assert_eq!(out, 0, "{name}: {out} of {seen} ball ticks outside");
            assert!(spilt < 40, "{name}: {spilt} drops outside");
            assert!((2.0..16.0).contains(&(hits as f64 / bars)), "{name}: {} notes a bar", hits as f64 / bars);
            assert!(struck.iter().filter(|&&n| n > 0).count() * 3 >= struck.len() * 2, "{name}: walls struck {struck:?}");
            assert!(t.goo().fill() > 0.5, "{name}: fill {}", t.goo().fill());
            // long walls low, short walls high
            let w = t.walls();
            let (lo, hi) = (d.rank.iter().position(|&r| r == 0).unwrap(), d.rank.iter().position(|&r| r + 1 == d.px.len()).unwrap());
            assert!(w[lo].cents < w[hi].cents);
        }
    }

    #[test]
    fn only_a_drawing_is_a_drawing() {
        let (_, good, _) = golden().remove(0);
        assert!(Drawing::parse(&good).is_some());
        let part: Vec<&str> = good.split('/').collect();
        let with = |i: usize, v: &str| { let mut p = part.clone(); p[i] = v; Drawing::parse(&p.join("/")).is_some() };
        for bad in ["", "nan", "0,0,1", "0,0,9,0,9,9", "0,0,0.001,0,0,0.001", "0,0,0,1,1,1,1,0", "1e9,0,0,1,1,1"] { assert!(!with(0, bad), "poly {bad}"); }
        for bad in ["", "2,3", "1,0.5", "1,99"] { assert!(!with(1, bad), "ratio {bad}"); }
        assert!(!with(2, "1,1"));
        for bad in ["100,200,300", "0,100", "0,300,200", "0,700,1300"] { assert!(!with(3, bad), "scale {bad}"); }
        for bad in ["", "9,1,1", "0,1", "0,1,2.5", "0,1,5000"] { assert!(!with(4, bad), "ink {bad}"); }
        assert!(Drawing::parse(&format!("{good}/1")).is_none());
        assert!(Drawing::parse(&"1".repeat(30_000)).is_none());
    }
}
