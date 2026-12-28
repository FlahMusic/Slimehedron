//! The tank, headless: walls, panes and balls, ported from the web app's `step()` (the 3D prism: a polygon pushed
//! back into a box, with a front and a back pane). Every wall is a note; a ball ringing a wall is a hit.
//!
//! One seam: [`Tank::new`] with settings and a random seed, then [`Tank::tick`] once per 60 Hz physics step with
//! the clock, which hands back that tick's hits. Nothing here draws, and nothing allocates once the tank exists.
//!
//! The web app's pixel units and constants are kept as they are (a 720 px tank, `R` 300, `BR` 9, `BOXD` = R * 1.2)
//! so the code ports line for line and the parity numbers mean the same thing on both sides.
//! Notes come from the auto-notes melody ([`melody`]): one roll a beat, a ball floated toward the wall it wants.
//! The goo ([`goo`]) fills the tank over about 64 bars, slows the balls wading through it and softens their notes.
//! Not in this step at all: burst/reform (a full tank stays full), other spaces, solids, hands.

use crate::music::chord::home_chord;
use crate::music::scales::{by_id, Scale};
use crate::Rng;
use goo::{Gap, Goo};
use melody::Melody;
use drawn::Drawing;
use sing::Sing;
use std::sync::Arc;

pub mod drawn;
pub mod goo;
pub mod melody;
pub mod sing;
pub mod solid;

#[cfg(test)]
mod tests;

/// The tank's canvas, in the web app's pixels.
pub const W: f64 = 720.0;
pub const H: f64 = 720.0;
pub const CX: f64 = W / 2.0;
pub const CY: f64 = H / 2.0;
/// Corner radius of the shape.
pub const R: f64 = 300.0;
/// Ball radius.
pub const BR: f64 = 9.0;
/// Depth of the box, front pane to back pane.
pub const BOXD: f64 = R * 1.2;
/// One physics tick, in ms (60 Hz).
pub const FIXED: f64 = 1000.0 / 60.0;
/// Most balls the auto-notes keep in the air (the web's `MAXBALLS`).
pub const MAXBALLS: usize = 12;
/// A hit this soon after a grid line counts as on it (ms).
pub const QLATE: f64 = 40.0;
/// The most a held note ever waits for the next grid line (ms).
pub const QWAIT: f64 = 45.0;
/// Most walls a shape has (the web's polygons run 3..12).
pub const MAX_WALLS: usize = 80;
const MAX_HITS: usize = 64;

#[derive(Debug, Clone, Copy)]
pub struct TankSettings {
    pub walls: usize,
    pub scale: &'static Scale,
    pub octs: i32,
    /// Grid step as a fraction of a whole note (1/16 = 0.0625: what the slime sets).
    pub div: f64,
    pub swing: f64,
    pub quantize: bool,
    /// The spin slider, -100..100. Studio turns `spin * 0.0003` radians a tick.
    pub spin: f64,
    /// How far a bounce knocks a ball off its angle.
    pub chaos: f64,
    pub vel_rand: bool,
    pub vel_fix: u8,
    pub vel_min: u8,
    pub vel_max: u8,
    /// The slime's auto-notes: the motif melody floats a new ball in, one roll a beat (the web's `autoMelodyNote`).
    pub auto_notes: bool,
    /// A solid instead of the polygon prism: 0 none, then SOLIDS[i - 1] (the orb has a face for every note)
    pub solid: u8,
    /// PORTAL SPACE: two wormholes glide round the walls (a flat shape only)
    pub portal: bool,
    /// CURVED SPACE: the hyperbolic plane in the Poincare disk; the walls are its straight lines (a flat shape only)
    pub curved: bool,
    /// an impossible shape instead (0 none, else IMPS[i - 1]): its own space, a flat chart with glued sides
    pub imp: u8,
}
/// `TankSettings::imp` for a drawing ([`Tank::set_drawing`]): it rides the impossible shapes' road, flat and its own space.
pub const DRAWN: u8 = 5;

/// The curved space's disk on screen (the web's HYP): its radius, and how far out the corners sit in it
pub const HYP_RD: f64 = R * 1.18;
const HYP_UV: f64 = 0.74;
/// A regular shape sized so its copies tile the curved plane (k of them meet at a corner): the corner's place 0..1
/// in the disk (the web's hypCorner)
fn hyp_corner(n: usize) -> f64 {
    let (mut best, mut bd) = (HYP_UV, 9.0);
    for k in 3..=24 {
        let c = 1.0 / (std::f64::consts::PI / n as f64).tan() / (std::f64::consts::PI / k as f64).tan();
        if c <= 1.0001 { continue; }
        let u = (c.acosh() / 2.0).tanh();
        let d = (u - HYP_UV).abs();
        if d < bd { bd = d; best = u; }
    }
    best
}
/// a screen point -> its point on the hyperboloid; the Minkowski product
fn hyp_p(x: f64, y: f64) -> [f64; 3] {
    let (ux, uy) = ((x - CX) / HYP_RD, (y - CY) / HYP_RD);
    let r2 = ux * ux + uy * uy;
    let d = 1.0 - r2;
    [(1.0 + r2) / d, 2.0 * ux / d, 2.0 * uy / d]
}
fn mdot(a: [f64; 3], b: [f64; 3]) -> f64 { -a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn mdot4(a: [f64; 4], b: [f64; 4]) -> f64 { -a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] }

/// A CURVED SOLID (the web's hypSolidSub) lives in hyperbolic 3-space, drawn as the Poincare ball (radius HYP_RD on
/// screen). In the Klein model of that space every face of the solid is a flat plane, so the solid's own planes still
/// define it: Klein coordinates are the solid's px / HKR, sized so its corners sit at Klein 0.954 (Poincare 0.74,
/// where a 2D curved shape's corners sit).
pub fn hkr() -> f64 { solid::SOLID_R / 0.954 }
fn face_dist(curved: bool, d: f64) -> f64 {
    if !curved { return d; }
    let q = (d / hkr()).min(0.95);
    q / (1.0 + (1.0 - q * q).sqrt()) * HYP_RD
}
/// A point in Klein coordinates -> the Poincare ball (both unit: the ball's rim is 1)
pub fn klein_to_ball(k: [f64; 3]) -> [f64; 3] {
    let r2 = k[0] * k[0] + k[1] * k[1] + k[2] * k[2];
    let f = 1.0 / (1.0 + (1.0 - r2).max(0.0).sqrt());
    [k[0] * f, k[1] * f, k[2] * f]
}

/// A curved wall from corner a to corner b (screen px), the shape's middle at c: the plane through the hyperboloid's
/// origin with its normal pointing in (the web's curveEdges), and the middle of its arc in the disk.
fn hyp_wall(ax: f64, ay: f64, bx: f64, by: f64, cx: f64, cy: f64) -> ([f64; 3], f64, f64) {
    let (pa, pb, pc) = (hyp_p(ax, ay), hyp_p(bx, by), hyp_p(cx, cy));
    let c0 = pa[1] * pb[2] - pa[2] * pb[1];
    let c1 = pa[2] * pb[0] - pa[0] * pb[2];
    let c2 = pa[0] * pb[1] - pa[1] * pb[0];
    let mut nv = [-c0, c1, c2];
    let l = mdot(nv, nv).max(1e-12).sqrt();
    nv = [nv[0] / l, nv[1] / l, nv[2] / l];
    if mdot(pc, nv) < 0.0 { nv = [-nv[0], -nv[1], -nv[2]]; }
    let (mut mx, mut my) = ((ax + bx) / 2.0, (ay + by) / 2.0);
    // its circle in the disk: centre (N1, N2) / N0; the arc's middle, on the shorter way round
    if nv[0].abs() > 1e-6 {
        let (ccx, ccy) = (CX + nv[1] / nv[0] * HYP_RD, CY + nv[2] / nv[0] * HYP_RD);
        let cr = ((nv[1] / nv[0]).powi(2) + (nv[2] / nv[0]).powi(2) - 1.0).max(0.0).sqrt() * HYP_RD;
        let a0 = (ay - ccy).atan2(ax - ccx);
        let mut d = (by - ccy).atan2(bx - ccx) - a0;
        while d > std::f64::consts::PI { d -= std::f64::consts::TAU; }
        while d < -std::f64::consts::PI { d += std::f64::consts::TAU; }
        let am = a0 + d / 2.0;
        mx = ccx + am.cos() * cr;
        my = ccy + am.sin() * cr;
    }
    (nv, mx, my)
}

/// A wormhole (portal space): it rests mid-wall and glides to a neighbouring wall every beat (the web's WORM.P). In a
/// solid it sits on a face and glides to a neighbouring face.
#[derive(Debug, Clone, Copy, Default)]
pub struct Worm {
    /// where, box-local px (the middle of the tank is 0, z across the box)
    pub x: f64, pub y: f64, pub z: f64,
    /// into the tank
    pub n: [f64; 3],
    t1: [f64; 3],
    t2: [f64; 3],
    pub rad: f64,
    want: f64,
    pub suck: f64,
    pub spit: f64,
    wall: i32,
    /// a solid's face it is on (-1: a wall)
    face: i32,
    cents: f64,
    from: usize,
    at: usize,
    dir: i32,
    za: f64,
    zb: f64,
}

/// The solids studio offers, by `TankSettings::solid` - 1.
pub const SOLIDS: [&str; 6] = ["tetra", "cube", "octa", "dodeca", "icosa", "orb"];

impl Default for TankSettings {
    /// Studio with the slime on, at the spec's start state.
    fn default() -> Self {
        TankSettings { walls: 6, scale: by_id("major").unwrap(), octs: 2, div: 0.0625, swing: 0.15, quantize: true,
            spin: 0.0, chaos: 0.12, vel_rand: true, vel_fix: 100, vel_min: 12, vel_max: 94, auto_notes: true, solid: 0, portal: false, curved: false, imp: 0 }
    }
}

/// The host's clock, as the tank sees it on one tick.
#[derive(Debug, Clone, Copy)]
pub struct Clock {
    /// The moment this tick stands for (the web's `_tickT`), ms.
    pub now_ms: f64,
    pub bpm: f64,
    pub playing: bool,
}

/// One note the tank made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit {
    /// Cents above the key's root.
    pub cents: f64,
    pub vel: u8,
    /// How hard it hit, 0..1 (the synth's `imp`).
    pub imp: f64,
    /// How gooed-up the ball was, 0..1. A gooed note is never held for the grid.
    pub goo: f64,
    /// A front/back pane chime (never feeds the chord follower).
    pub pane: bool,
    /// Which wall, for a wall hit.
    pub wall: Option<usize>,
    /// When the ball hit.
    pub at_ms: f64,
    /// When the note sounds: `at_ms`, or the next grid line if quantize held it.
    pub sound_ms: f64,
    /// How far the note sounds from the nearest grid line.
    pub grid_ms: f64,
    /// How far the ball's hit was from the nearest grid line (what beat lock steers).
    pub hit_grid_ms: f64,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Wall {
    pub ax: f64, pub ay: f64, pub bx: f64, pub by: f64,
    /// Unit normal, pointing into the tank.
    pub nx: f64, pub ny: f64,
    /// Scale degree across all octaves.
    pub deg: i32,
    pub cents: f64,
    pub flash: f64,
    /// An open gap: balls pour through, the note is silent.
    pub broken: bool,
    /// A gap healing back, 0..1. Above 0.55 it catches balls again.
    pub reform: f64,
    /// CURVED SPACE: the wall as a hyperbolic line (its Minkowski normal on the hyperboloid, pointing in) and the middle
    /// of its arc on screen (for drawing; a straight wall's own middle)
    pub hn: [f64; 3],
    pub mx: f64,
    pub my: f64,
    /// IMPOSSIBLE SHAPES: a floating bar (struck from either side); a Penrose step (sounds as a Shepard tone)
    pub two: bool,
    pub shep: bool,
}

/// An impossible shape's seam: a ball out through it comes in through its partner (`to`), mirrored when `flip`
#[derive(Debug, Clone, Copy, Default)]
pub struct Seam {
    pub ax: f64, pub ay: f64, pub bx: f64, pub by: f64,
    pub nx: f64, pub ny: f64,
    pub to: usize,
    pub flip: bool,
}
/// The impossible shapes, by `TankSettings::imp` - 1
pub const IMPS: [&str; 4] = ["mobius", "klein", "torus", "penrose"];
const PEN_IN: f64 = 0.5;
/// THE SHEPARD TONE (Shepard 1964): one pitch class in every octave at once under a fixed bell over the range; cents in,
/// (cents, weight 0..1) out, the loudest first (the web's shepPartials). At most 8.
pub fn shep_partials(c: f64, octs: i32, out: &mut [(f64, f64); 8]) -> usize {
    let span = 1200.0 * octs.max(1) as f64;
    let mid = span / 2.0;
    let sg = 0.36 * (span + 1200.0);
    let base = c.rem_euclid(1200.0);
    let mut n = 0;
    let mut p = base - 1200.0;
    while p <= span + 1200.0 && n < 8 {
        let w = (-((p - mid) / sg).powi(2)).exp();
        if w > 0.12 { out[n] = (p, w); n += 1; }
        p += 1200.0;
    }
    out[..n].sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let m = if n > 0 { out[0].1 } else { 1.0 };
    for q in out[..n].iter_mut() { q.1 /= m; }
    n
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Ball {
    pub x: f64, pub y: f64,
    /// Depth, 0 = front pane, 1 = back pane.
    pub z: f64,
    pub vx: f64, pub vy: f64, pub vz: f64,
    /// Beat lock's speed factor (0.8..1.22).
    pub tq: f64,
    /// The grid line beat lock is aiming at (0 = none).
    tg: f64,
    bl: u32,
    last_hit: f64,
    last_pane: f64,
    pane_n: u32,
    /// How thick a goo this ball tolerates (0 = it has not met the goo yet). Each ball draws its own.
    visc: f64,
    /// It has had its first tick inside a solid (a real 3D heading)
    s3: bool,
    /// in a wormhole: which hole it went into and comes out of, when, for how long, and the frame carried across
    pub warp: bool,
    wa: usize,
    wb: usize,
    wt0: f64,
    wdur: f64,
    wc: [f64; 3],
    wn: [f64; 3],
    wt1: [f64; 3],
    wt2: [f64; 3],
    wv: [f64; 3],
    wspd: f64,
    /// THE TANK SINGS: it just bounced (lean it), and the note it is about to ring: when (0 = unknown) and which
    ln: bool,
    st: f64,
    sc: f64,
}

pub struct Tank {
    /// A solid's face planes (unrotated), each face's degree, its outline (for drawing), and which face each slice wall is
    planes: Vec<solid::Plane>,
    face_deg: Vec<i32>,
    face_flash: Vec<f64>,
    faces: Vec<Vec<[f64; 3]>>,
    /// each face's middle and the faces it shares an edge with (where a wormhole glides next)
    face_cen: Vec<[f64; 3]>,
    face_nb: Vec<Vec<usize>>,
    wall_face: [i32; MAX_WALLS],
    s: TankSettings,
    rng: Rng,
    walls: [Wall; MAX_WALLS],
    verts: [(f64, f64); MAX_WALLS],
    n: usize,
    /// The shape's own turn (the web's `rot`) and how far it turned this tick (`_rotV`).
    rot: f64,
    rot_v: f64,
    balls: Vec<Ball>,
    hits: Vec<Hit>,
    bpm: f64,
    playing: bool,
    now: f64,
    /// The quantize grid (the web's `lastTick`, `tickCount`).
    last_tick: f64,
    tick_count: u64,
    /// Open walls, oldest first.
    broken_order: [usize; MAX_WALLS],
    broken_n: usize,
    wall_bars: u64,
    last_break: f64,
    home_root_deg: i32,
    /// The auto-notes singer and its beat clock (the web's `_melNext`, `_melStepN`).
    melody: Melody,
    mel_next: Option<f64>,
    mel_step_n: u64,
    /// The wall (as a degree across the octaves) the last floated note leaned toward. Tests read it.
    aim_deg: i32,
    goo: Goo,
    goo_deferred: bool,
    /// The view's slow lean (the web's `_phi`): the balls fall toward its "down" as the goo grows heavy.
    phi: f64,
    /// a hand's flick: spin momentum (radians a tick) that a little friction slows (the web's SPINU)
    spin_u: f64,
    /// an impossible shape's seams and its box
    seams: [Seam; 4],
    nseams: usize,
    imp_box: [f64; 4],
    /// portal space: on, the shape the holes were laid out for, the beat they last moved on, how open (0..1)
    worm_on: bool,
    worm_key: i64,
    worm_beat: i64,
    worm_open: f64,
    worm: [Worm; 2],
    /// the ball being stepped: its own old forecast is not another ball's note
    singer: usize,
    /// the ear that turns bounces into a line (sing.rs)
    sing: Sing,
    /// what a person drew: the tank when `imp` is [`DRAWN`]
    drawing: Option<Arc<Drawing>>,
    /// how many notes a bar a drawing is ringing (a thin one rings a ball over and over)
    rang: f64,
}

impl Tank {
    pub fn new(settings: TankSettings, seed: u64) -> Self {
        let mut t = Tank { planes: Vec::new(), face_deg: Vec::new(), face_flash: Vec::new(), faces: Vec::new(), face_cen: Vec::new(), face_nb: Vec::new(), wall_face: [-1; MAX_WALLS], s: settings, rng: Rng::new(seed), walls: [Wall::default(); MAX_WALLS], verts: [(0.0, 0.0); MAX_WALLS],
            n: 0, rot: 0.0, rot_v: 0.0, balls: Vec::with_capacity(MAXBALLS + 4), hits: Vec::with_capacity(MAX_HITS),
            bpm: 80.0, playing: true, now: 0.0, last_tick: 0.0, tick_count: 0, broken_order: [0; MAX_WALLS], broken_n: 0,
            wall_bars: 0, last_break: f64::NEG_INFINITY, home_root_deg: 0,
            melody: Melody::new(), mel_next: None, mel_step_n: 0, aim_deg: -1,
            goo: Goo::new(0.0, 0.0), goo_deferred: false, phi: 0.0, spin_u: 0.0,
            seams: [Seam::default(); 4], nseams: 0, imp_box: [0.0; 4],
            worm_on: false, worm_key: -1, worm_beat: 0, worm_open: 0.0, worm: [Worm::default(); 2], singer: usize::MAX, sing: Sing::new(), drawing: None, rang: 0.0 };
        t.set_root_deg(0);
        t.s.walls = t.s.walls.clamp(3, MAX_WALLS);
        t.make_solid();
        t.rebuild(false);
        t.goo = t.new_goo();
        t
    }

    /// Play from here: the grid starts on this moment (the web's `setPlaying(true)`).
    pub fn start(&mut self, now_ms: f64) { self.last_tick = now_ms; self.now = now_ms; self.mel_next = None; }

    pub fn walls(&self) -> &[Wall] { &self.walls[..self.n] }
    pub fn balls(&self) -> &[Ball] { &self.balls }
    pub fn settings(&self) -> &TankSettings { &self.s }
    /// The shape's own turn (radians), for drawing.
    pub fn rot(&self) -> f64 { self.rot }
    /// The band's chord root (a scale degree): the auto-notes melody leans on it (the web's curRootDeg), and the wall
    /// it sits on is the one that never opens.
    pub fn set_root_deg(&mut self, d: i32) { self.set_chord(d, d); }
    /// The drawing, when the tank is one.
    pub fn drawn(&self) -> Option<&Arc<Drawing>> { if self.s.imp == DRAWN { self.drawing.as_ref() } else { None } }
    /// A new drawing (the same one again changes nothing). The balls in the old one go: its walls are somewhere else.
    pub fn set_drawing(&mut self, d: Option<Arc<Drawing>>) {
        if match (&d, &self.drawing) { (Some(a), Some(b)) => Arc::ptr_eq(a, b), (None, None) => true, _ => false } { return; }
        self.drawing = d;
        if self.s.imp == DRAWN { self.balls.clear(); self.rebuild(false); self.goo = self.new_goo(); }
    }
    /// ...and the chord after the next bar line, for the notes that land past it.
    pub fn set_chord(&mut self, d: i32, next: i32) { self.home_root_deg = d; self.sing.set_chord(self.s.scale, d, next); }
    /// The ear, for tests.
    pub fn sing(&mut self) -> &mut Sing { &mut self.sing }
    /// New settings, live (studio's controls). A new shape, scale or range rebuilds the walls (the web's `rebuild()`);
    /// the balls keep flying.
    pub fn set_settings(&mut self, s: TankSettings) {
        let shape = s.walls.clamp(3, MAX_WALLS) != self.s.walls || !std::ptr::eq(s.scale, self.s.scale) || s.octs != self.s.octs || s.solid != self.s.solid || s.curved != self.s.curved || s.imp != self.s.imp;
        if !std::ptr::eq(s.scale, self.s.scale) { self.sing.retune(s.scale); }
        let walls_changed = s.walls.clamp(3, MAX_WALLS) != self.s.walls || s.solid != self.s.solid || s.curved != self.s.curved || s.imp != self.s.imp;
        self.s = s;
        self.s.walls = self.s.walls.clamp(3, MAX_WALLS);
        if shape {
            self.make_solid();
            self.rebuild(false);
        }
        if walls_changed { self.goo = self.new_goo(); }
    }
    /// The DAW jumped (a loop, a locate): start the grid here and forget the melody's beat clock.
    pub fn relocate(&mut self, now_ms: f64) { self.last_tick = now_ms; self.now = now_ms; self.mel_next = None; self.tick_count = 0; }
    /// THE BURST (the site's startBreak): every wall opens at once, the notes pour out. `reform` builds the next shape.
    pub fn burst(&mut self) {
        for e in self.walls[..self.n].iter_mut() {
            e.broken = true;
            e.reform = 0.0;
        }
        self.broken_n = 0;
        self.goo.burst(&mut self.rng); // the slime pours out with them, and the sound opens as it goes
    }
    /// How far a face at distance `d` from the middle really is (px): a curved face bows inward (Klein -> Poincare).
    fn face_dist(&self, d: f64) -> f64 { face_dist(self.s.curved, d) }
    /// An empty barrel of goo, sized for the shape as it stands.
    fn new_goo(&self) -> Goo {
        if self.s.imp > 0 {
            let b = self.imp_box;
            if let Some(d) = self.drawn() { return Goo::drawn(b, d.clone()); }
            return Goo::flat(b, if self.s.imp == 4 { (b[2] - b[0]) / 2.0 * PEN_IN } else { 0.0 });
        }
        if !self.planes.is_empty() {
            // its volume: a pyramid from the middle to each face
            let vol: f64 = self.planes.iter().zip(&self.faces).map(|(p, f)| {
                let mut a = [0.0; 3];
                for i in 1..f.len().saturating_sub(1) {
                    let (u, w) = ([0, 1, 2].map(|k| f[i][k] - f[0][k]), [0, 1, 2].map(|k| f[i + 1][k] - f[0][k]));
                    a[0] += u[1] * w[2] - u[2] * w[1];
                    a[1] += u[2] * w[0] - u[0] * w[2];
                    a[2] += u[0] * w[1] - u[1] * w[0];
                }
                (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() / 2.0 * p.d / 3.0
            }).sum();
            let d = self.planes.iter().map(|p| p.d).fold(f64::INFINITY, f64::min);
            let room = self.face_dist(d);
            return Goo::solid(vol * (room / d).powi(3), room);
        }
        // a regular polygon: its area, and the way from the middle to a wall's midpoint (a curved one's walls bow in)
        let n = self.n as f64;
        let mut area = 0.5 * n * R * R * (std::f64::consts::TAU / n).sin();
        let mut room = self.walls[..self.n].iter().map(|e| ((e.ax + e.bx) / 2.0 - CX).hypot((e.ay + e.by) / 2.0 - CY)).fold(f64::INFINITY, f64::min);
        if self.s.curved {
            room = self.walls[..self.n].iter().map(|e| (e.mx - CX).hypot(e.my - CY)).fold(f64::INFINITY, f64::min);
            area = n * room * room * (std::f64::consts::PI / n).tan();
        }
        Goo::new(area, room)
    }
    /// The faces the goo is held by as they stand now: a solid's, or a curved shape's bowed walls and its two panes.
    fn goo_planes(&mut self) {
        if self.s.imp > 0 { return; }
        if !self.planes.is_empty() {
            let (c, s, curved) = (self.rot.cos(), self.rot.sin(), self.s.curved);
            let k = self.planes.iter().map(|p| ([p.n[0] * c - p.n[1] * s, p.n[0] * s + p.n[1] * c, p.n[2]], face_dist(curved, p.d)));
            self.goo.set_planes(k);
        } else if self.s.curved {
            let k = self.walls[..self.n].iter().map(|e| {
                let (x, y) = (e.mx - CX, e.my - CY);
                let d = x.hypot(y).max(1e-6);
                ([x / d, y / d, 0.0], d)
            }).chain([([0.0, 0.0, 1.0], BOXD / 2.0), ([0.0, 0.0, -1.0], BOXD / 2.0)]);
            self.goo.set_planes(k);
        }
    }
    /// The open wall the slime pours through, if there is one.
    fn gap(&self) -> Option<Gap> {
        if self.s.imp > 0 { return None; }
        let i = (0..self.n).find(|&i| self.walls[i].broken && self.walls[i].reform < 0.55)?;
        let e = &self.walls[i];
        if !self.planes.is_empty() {
            let k = self.wall_face[i];
            let p = self.planes.get(usize::try_from(k).ok()?)?;
            let (c, s) = (self.rot.cos(), self.rot.sin());
            let n = [p.n[0] * c - p.n[1] * s, p.n[0] * s + p.n[1] * c, p.n[2]];
            let d = self.face_dist(p.d);
            return Some(Gap { key: 1000 + k, c: n.map(|q| q * d), n });
        }
        let c = [e.mx - CX, e.my - CY, 0.0];
        let n = if self.s.curved { let d = c[0].hypot(c[1]).max(1e-6); [c[0] / d, c[1] / d, 0.0] } else { [-e.nx, -e.ny, 0.0] };
        Some(Gap { key: i as i32, c, n })
    }
    /// A new shape from the wreckage (the site's commitReform): fresh walls, an empty barrel of goo.
    pub fn reform(&mut self, walls: usize) {
        self.s.walls = walls.clamp(3, MAX_WALLS);
        self.make_solid();
        self.rebuild(false);
        self.goo = self.new_goo();
    }
    /// ONE STEP ALONG A STRAIGHT LINE OF THE CURVED SPACE (the web's hypSub). The ball's heading and its speed as it
    /// would be at the centre; it covers 2|v|/RD of hyperbolic distance a tick, exactly, on the hyperboloid (a straight
    /// line is P cosh s + V sinh s). A wall is a plane through the origin with a spacelike normal N; sinh(distance) =
    /// P.N, and the bounce is the Lorentz mirror V - 2(V.N)N. True: it has gone (out through a gap to the rim).
    fn hyp_sub(&mut self, b: &mut Ball, isub: f64, ts: f64, now: f64) -> bool {
        let rd = HYP_RD;
        let sp = b.vx.hypot(b.vy);
        let (ux, uy) = ((b.x - CX) / rd, (b.y - CY) / rd);
        let r2 = ux * ux + uy * uy;
        if !(r2 < 0.995) { return true; }
        let d = 1.0 - r2;
        let mut p = [(1.0 + r2) / d, 2.0 * ux / d, 2.0 * uy / d];
        let mut v;
        if sp > 1e-9 {
            let (wx, wy) = (b.vx / sp, b.vy / sp);
            let uw = ux * wx + uy * wy;
            v = [2.0 * uw / d, wx + 2.0 * ux * uw / d, wy + 2.0 * uy * uw / d];
            let ds = 2.0 * sp * isub / rd;
            let (ch, sh) = (ds.cosh(), ds.sinh());
            let p2 = [ch * p[0] + sh * v[0], ch * p[1] + sh * v[1], ch * p[2] + sh * v[2]];
            v = [sh * p[0] + ch * v[0], sh * p[1] + ch * v[1], sh * p[2] + ch * v[2]];
            p = p2;
        } else {
            v = [0.0, 1.0, 0.0];
        }
        let sr = (2.0 * BR / rd).sinh();
        let mut hit: Option<usize> = None;
        let mut hvn = 0.0;
        let mut outside = false;
        for i in 0..self.n {
            let e = self.walls[i];
            let open = e.broken && e.reform < 0.55;
            let dd = mdot(p, e.hn);
            if open { if dd < -sr { outside = true; } continue; }
            if dd < -sr { outside = true; }
            if dd >= sr || dd < -3.0 * sr { continue; }
            let mut in_span = true;
            for j in 0..self.n {
                let f = self.walls[j];
                if j == i || (f.broken && f.reform < 0.55) { continue; }
                if mdot(p, f.hn) < -sr { in_span = false; break; }
            }
            if !in_span { continue; }
            let vn = mdot(v, e.hn);
            if vn >= 0.0 { continue; }
            v = [v[0] - 2.0 * vn * e.hn[0], v[1] - 2.0 * vn * e.hn[1], v[2] - 2.0 * vn * e.hn[2]];
            if dd < 0.0 { p = [p[0] - 2.0 * dd * e.hn[0], p[1] - 2.0 * dd * e.hn[1], p[2] - 2.0 * dd * e.hn[2]]; }
            hit = Some(i);
            hvn = vn;
            outside = false;
        }
        p[0] = (1.0 + p[1] * p[1] + p[2] * p[2]).sqrt();
        let pv = mdot(p, v);
        v = [v[0] + pv * p[0], v[1] + pv * p[1], v[2] + pv * p[2]];
        let q = 1.0 + p[0];
        let (nx, ny) = (p[1] / q, p[2] / q);
        if outside && nx * nx + ny * ny > 0.9 { return true; }
        let dx = v[1] / q - p[1] * v[0] / (q * q);
        let dy = v[2] / q - p[2] * v[0] / (q * q);
        let dl = { let l = dx.hypot(dy); if l == 0.0 { 1.0 } else { l } };
        b.x = CX + nx * rd;
        b.y = CY + ny * rd;
        if sp > 1e-9 { b.vx = sp * dx / dl; b.vy = sp * dy / dl; }
        if let Some(i) = hit {
            self.walls[i].flash = 1.0;
            self.jitter(b);
            if now - b.last_hit > 60.0 {
                b.last_hit = now;
                let gd = self.goo.density(b.x, b.y, b.z);
                let under = gd > 0.3;
                let depth = if under { ((gd - 0.3) / 0.6).min(1.0) } else { 0.0 };
                if under && b.visc == 0.0 { b.visc = 0.80 + self.rand() * 0.12; }
                let goo = if under { ((0.35 + 0.65 * depth) * ((1.0 - b.visc) / 0.2)).min(1.0) } else { 0.0 };
                let imp = (hvn.abs() * sp / if ts == 0.0 { 1.0 } else { ts }).min(1.0) * (1.0 - goo * 0.45);
                let e = self.walls[i];
                self.trigger(e.cents, imp, goo, false, Some(i), now);
                self.goo.splash(b.x, b.y, b.z, e.nx, e.ny, &mut self.rng);
            }
        }
        false
    }

    /// The wormholes now, when portal space is on (for drawing): position, radius, wall normal.
    pub fn worms(&self) -> Option<&[Worm; 2]> {
        if self.worm_on || self.worm_open > 0.0 { Some(&self.worm) } else { None }
    }

    // ---- PORTAL SPACE (the web's wormPlace, wormTick, wormAt, wormEnter, wormExit, wormPull; fm1/core/tank.c's port) ----
    fn worm_dur(&self) -> f64 { (30000.0 / self.bpm).clamp(240.0, 520.0) }
    fn worm_next(&mut self, i: usize, other: usize) -> usize {
        let p = self.worm[i];
        if !self.planes.is_empty() {
            // a solid's: to a face that shares an edge with this one, never the other hole's
            let nb = self.face_nb.get(p.at).cloned().unwrap_or_default();
            if nb.is_empty() { return p.at; }
            let pick: Vec<usize> = nb.iter().copied().filter(|&k| k != other).collect();
            let pick = if pick.is_empty() { nb } else { pick };
            let r = self.rand();
            return pick[((r * pick.len() as f64) as usize).min(pick.len() - 1)];
        }
        let n = self.n;
        if n < 2 { return p.at; }
        let nb = [(p.at + 1) % n, (p.at + n - 1) % n];
        let mut pick = [0usize; 2];
        let mut np = 0;
        for &q in nb.iter() { if q != other { pick[np] = q; np += 1; } }
        if np == 0 { pick = nb; np = 2; }
        let fwd = ((p.at as i64 + p.dir as i64).rem_euclid(n as i64)) as usize;
        if pick[..np].contains(&fwd) && self.rand() < 0.75 { return fwd; }
        self.worm[i].dir = -p.dir;
        let back = ((p.at as i64 + self.worm[i].dir as i64).rem_euclid(n as i64)) as usize;
        if pick[..np].contains(&back) { return back; }
        pick[0]
    }
    fn worm_place(&mut self, i: usize, k: f64) {
        if !self.planes.is_empty() { self.worm_place_face(i, k); return; }
        let n = self.n;
        let p = self.worm[i];
        let (a, b) = (p.from % n, p.at % n);
        let fwd = (a + 1) % n == b;
        let back = (a + n - 1) % n == b;
        let (e, tt) = if a == b || (!fwd && !back) { (b, 0.5) }
            else if k < 0.5 { (a, if fwd { 0.5 + k } else { 0.5 - k }) }
            else { (b, if fwd { k - 0.5 } else { 1.5 - k }) };
        let w = self.walls[e];
        let l = { let l = (w.bx - w.ax).hypot(w.by - w.ay); if l == 0.0 { 1.0 } else { l } };
        let q = &mut self.worm[i];
        q.x = w.ax + (w.bx - w.ax) * tt - CX;
        q.y = w.ay + (w.by - w.ay) * tt - CY;
        q.z = q.za + (q.zb - q.za) * k;
        q.n = [w.nx, w.ny, 0.0];
        q.t1 = [(w.bx - w.ax) / l, (w.by - w.ay) / l, 0.0];
        q.wall = e as i32;
        q.face = -1;
        q.t2 = [0.0, 0.0, 1.0];
        q.cents = w.cents;
        let lim = (tt * l).min((1.0 - tt) * l).min(BOXD / 2.0 - q.z.abs());
        let room = (84.0f64).min(BOXD * 0.24).min(lim * 0.92 + 0.001);
        let sm = { let x = (lim / (room * 1.2)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        q.want = if w.broken { 0.0 } else { room * sm };
    }
    /// a solid's hole on its way from face `from` to face `at` (k = 0..1 of the way): the point of the surface the line
    /// from the middle through the faces' middles (eased between them) meets, sized to stay clear of the face's edges
    /// (the web's wormPlace for a solid)
    fn worm_place_face(&mut self, i: usize, k: f64) {
        let p = self.worm[i];
        let nf = self.planes.len();
        let ca = self.face_cen.get(p.from % nf.max(1)).copied().unwrap_or([0.0, 0.0, 1.0]);
        let cb = self.face_cen.get(p.at % nf.max(1)).copied().unwrap_or(ca);
        let u0 = [ca[0] + (cb[0] - ca[0]) * k, ca[1] + (cb[1] - ca[1]) * k, ca[2] + (cb[2] - ca[2]) * k];
        let (c, sn) = (self.rot.cos(), self.rot.sin());
        let u = [u0[0] * c - u0[1] * sn, u0[0] * sn + u0[1] * c, u0[2]];
        let (mut best, mut f) = (f64::MAX, usize::MAX);
        let nr: Vec<[f64; 3]> = self.planes.iter().map(|pl| [pl.n[0] * c - pl.n[1] * sn, pl.n[0] * sn + pl.n[1] * c, pl.n[2]]).collect();
        for (j, pl) in self.planes.iter().enumerate() {
            let du = nr[j][0] * u[0] + nr[j][1] * u[1] + nr[j][2] * u[2];
            if du > 1e-6 {
                let t = pl.d / du;
                if t < best { best = t; f = j; }
            }
        }
        if f == usize::MAX { self.worm[i].want = 0.0; return; }
        let q = [u[0] * best, u[1] * best, u[2] * best];
        let nk = nr[f];
        let mut d_edge = 1e9f64;
        for (j, pl) in self.planes.iter().enumerate() {
            if j == f { continue; }
            let dd = nr[j][0] * nk[0] + nr[j][1] * nk[1] + nr[j][2] * nk[2];
            let sq = (1.0 - dd * dd).max(1e-6).sqrt();
            d_edge = d_edge.min((pl.d - (nr[j][0] * q[0] + nr[j][1] * q[1] + nr[j][2] * q[2])) / sq);
        }
        let n = [-nk[0], -nk[1], -nk[2]];
        let t1 = { let t = if n[2].abs() < 0.9 { [-n[1], n[0], 0.0] } else { [1.0, 0.0, 0.0] }; let l = t[0].hypot(t[1]).hypot(t[2]); [t[0] / l, t[1] / l, t[2] / l] };
        let t2 = [n[1] * t1[2] - n[2] * t1[1], n[2] * t1[0] - n[0] * t1[2], n[0] * t1[1] - n[1] * t1[0]];
        let wall = (0..self.n).find(|&w| self.wall_face[w] == f as i32).map(|w| w as i32).unwrap_or(-1);
        let cents = self.cents_for_degree(self.face_deg.get(f).copied().unwrap_or(0));
        let open = self.face_open(f);
        let room = (84.0f64).min(BOXD * 0.24).min(d_edge * 0.9);
        let sm = { let x = (d_edge / (room * 1.2 + 1e-6)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        let w = &mut self.worm[i];
        w.x = q[0]; w.y = q[1]; w.z = q[2];
        w.n = n; w.t1 = t1; w.t2 = t2;
        w.face = f as i32; w.wall = wall; w.cents = cents;
        w.want = if open { 0.0 } else { room * sm };
    }
    fn worm_tick(&mut self, now: f64) {
        let on = self.s.portal;
        self.worm_on = on;
        self.worm_open += ((if on { 1.0 } else { 0.0 }) - self.worm_open) * 0.06;
        if !on && self.worm_open < 0.01 { self.worm_open = 0.0; }
        if !on && self.worm_open == 0.0 {
            for q in self.worm.iter_mut() { q.rad = 0.0; q.suck *= 0.9; q.spit *= 0.9; }
            return;
        }
        let b = now / 60000.0 * self.bpm;
        let fb = b.floor() as i64;
        let solid = !self.planes.is_empty();
        let n = if solid { self.planes.len() } else { self.n };
        let key = n as i64 + if solid { 10_000 } else { 0 };
        if self.worm_key != key {
            // a new shape: the two holes start on opposite sides
            self.worm_key = key;
            self.worm_beat = fb;
            for i in 0..2 {
                let q = &mut self.worm[i];
                q.at = if i == 0 { 0 } else { (n / 2).min(n - 1) };
                q.from = q.at;
                q.dir = if i == 1 { -1 } else { 1 };
                q.za = (if i == 1 { -0.12 } else { 0.12 }) * BOXD;
                q.zb = q.za;
            }
        }
        if fb != self.worm_beat {
            let steps = (fb - self.worm_beat).unsigned_abs().min(4);
            self.worm_beat = fb;
            for _ in 0..steps {
                for i in 0..2 {
                    // a new beat: each sets off for a neighbour
                    self.worm[i].from = self.worm[i].at;
                    self.worm[i].za = self.worm[i].zb;
                    let other = self.worm[1 - i].at;
                    let nx = self.worm_next(i, other);
                    self.worm[i].at = nx;
                    let r = self.rand();
                    self.worm[i].zb = (r * 2.0 - 1.0) * 0.26 * BOXD;
                }
            }
        }
        let f = b - b.floor();
        let k = { let k = (f / 0.6).min(1.0); k * k * (3.0 - 2.0 * k) };
        for i in 0..2 {
            if on { self.worm_place(i, k); } else { self.worm[i].want = 0.0; }
        }
        // the two never overlap: on the same wall they make room
        let (a, bb) = (self.worm[0], self.worm[1]);
        let d = (a.x - bb.x).hypot(a.y - bb.y).hypot(a.z - bb.z);
        if d < a.want + bb.want + 6.0 {
            let s = a.want + bb.want;
            let kk = ((d - 6.0) / if s != 0.0 { s } else { 1.0 }).max(0.0);
            self.worm[0].want *= kk;
            self.worm[1].want *= kk;
        }
        let open = self.worm_open;
        for q in self.worm.iter_mut() {
            q.rad += (q.want * open - q.rad) * 0.25;
            q.suck *= 0.9;
            q.spit *= 0.93;
        }
    }
    /// is a ball touching wall `idx` at box-local (x, y, z) inside a hole on it?
    fn worm_at(&self, idx: usize, x: f64, y: f64, z: f64) -> Option<usize> { self.worm_on_site(false, idx, x, y, z) }
    /// is a ball touching wall (or a solid's face) `idx` at box-local (x, y, z) inside a hole on it?
    fn worm_on_site(&self, face: bool, idx: usize, x: f64, y: f64, z: f64) -> Option<usize> {
        if !self.worm_on { return None; }
        for (i, p) in self.worm.iter().enumerate() {
            if p.rad < BR * 1.2 || (if face { p.face } else { p.wall }) != idx as i32 { continue; }
            let (dx, dy, dz) = (x - p.x, y - p.y, z - p.z);
            let dn = dx * p.n[0] + dy * p.n[1] + dz * p.n[2];
            let (ax, ay, az) = (dx - dn * p.n[0], dy - dn * p.n[1], dz - dn * p.n[2]);
            let m = p.rad - BR * 0.3;
            if ax * ax + ay * ay + az * az < m * m { return Some(i); }
        }
        None
    }
    fn worm_enter(&mut self, b: &mut Ball, i: usize, vx: f64, vy: f64, vz: f64, now: f64) {
        let p = self.worm[i];
        b.warp = true;
        b.wa = i;
        b.wb = 1 - i;
        b.wt0 = now;
        b.wdur = self.worm_dur();
        b.wc = [p.x, p.y, p.z];
        b.wn = p.n;
        b.wt1 = p.t1;
        b.wt2 = p.t2;
        b.wv = [vx, vy, vz];
        b.wspd = { let s = (vx * vx + vy * vy + vz * vz).sqrt(); if s == 0.0 { self.ball_speed() } else { s } };
        self.worm[i].suck = 1.0;
        if p.wall >= 0 { let w = &mut self.walls[p.wall as usize]; w.flash = w.flash.max(0.5); }
    }
    /// out: carried across, A's frame to B's, and spat out of B along its wall's inward normal, ringing that wall
    fn worm_exit(&mut self, b: &mut Ball, force: bool, now: f64) {
        let mut q = self.worm[b.wb.min(1)];
        if !force && self.worm_on && q.rad < BR * 1.6 && now - b.wt0 < b.wdur + 700.0 { return; } // B squeezing round a corner
        if !self.worm_on || q.rad < BR * 1.2 {
            // no other hole: back out of the one it went in
            q = Worm { x: b.wc[0], y: b.wc[1], z: b.wc[2], n: b.wn, t1: b.wt1, t2: b.wt2, rad: BR * 2.0, wall: -1, face: -1, cents: f64::NAN, ..Worm::default() };
        }
        // a solid turns all three directions across; the box's side walls work across only (depth has its own motion
        // there, between the panes), so the heading across turns and the depth speed is kept
        let sol = !self.planes.is_empty();
        let v = if sol { b.wv } else { [b.wv[0], b.wv[1], 0.0] };
        let spd = { let s = v[0].hypot(v[1]).hypot(v[2]); if s == 0.0 { b.wspd } else { s } };
        let a = -(v[0] * b.wn[0] + v[1] * b.wn[1] + v[2] * b.wn[2]);
        let c1 = v[0] * b.wt1[0] + v[1] * b.wt1[1] + v[2] * b.wt1[2];
        let c2 = if sol { v[0] * b.wt2[0] + v[1] * b.wt2[1] + v[2] * b.wt2[2] } else { 0.0 };
        let a2 = a.max(0.55 * spd);
        let off = BR + 1.5;
        let o = [a2 * q.n[0] + c1 * q.t1[0] + c2 * q.t2[0], a2 * q.n[1] + c1 * q.t1[1] + c2 * q.t2[1], a2 * q.n[2] + c1 * q.t1[2] + c2 * q.t2[2]];
        let ol = { let l = (o[0] * o[0] + o[1] * o[1] + o[2] * o[2]).sqrt(); if l == 0.0 { 1.0 } else { l } };
        b.x = CX + q.x + q.n[0] * off;
        b.y = CY + q.y + q.n[1] * off;
        b.z = ((q.z + q.n[2] * off) / BOXD + 0.5).clamp(0.03, 0.97);
        b.vx = o[0] / ol * spd;
        b.vy = o[1] / ol * spd;
        b.vz = if sol { o[2] / ol * spd / BOXD } else { b.wv[2] / BOXD };
        b.warp = false;
        b.last_hit = now;
        if q.wall >= 0 || q.face >= 0 {
            self.worm[b.wb.min(1)].spit = 1.0;
            if q.wall >= 0 { self.walls[q.wall as usize].flash = 1.0; }
            if q.face >= 0 { if let Some(f) = self.face_flash.get_mut(q.face as usize) { *f = 1.0; } }
            if !q.cents.is_nan() {
                self.trigger(q.cents, 0.85, 0.0, false, if q.wall >= 0 { Some(q.wall as usize) } else { None }, now);
            }
        }
        self.goo.splash(b.x, b.y, b.z, q.n[0], q.n[1], &mut self.rng);
    }
    /// a hole pulls: within a couple of its radii a ball heading for its wall bends toward it
    fn worm_pull(&self, b: &mut Ball, ts: f64) {
        if !self.worm_on { return; }
        let (x, y, z) = (b.x - CX, b.y - CY, (b.z - 0.5) * BOXD);
        for p in self.worm.iter() {
            if p.rad < BR * 1.2 { continue; }
            let reach = p.rad * 2.6;
            let (dx, dy, dz) = (p.x - x, p.y - y, p.z - z);
            let d = (dx * dx + dy * dy + dz * dz).sqrt();
            if d >= reach || d < 1.0 { continue; }
            let vz = b.vz * BOXD;
            let sp = { let s = (b.vx * b.vx + b.vy * b.vy + vz * vz).sqrt(); if s == 0.0 { 1.0 } else { s } };
            let head = -(b.vx * p.n[0] + b.vy * p.n[1] + vz * p.n[2]) / sp;
            if head <= 0.0 { continue; }
            let f = (1.0 - d / reach) * (1.0 - d / reach) * head * ts * 0.16;
            b.vx += dx / d * f;
            b.vy += dy / d * f;
            b.vz = (vz + dz / d * f) / BOXD;
        }
    }

    /// A hand flicks the shape round: `w` radians a tick of momentum (capped), easing off by itself.
    pub fn flick(&mut self, w: f64) {
        if w.is_finite() {
            self.spin_u = (self.spin_u + w).clamp(-0.08, 0.08);
        }
    }
    /// A hand strums from (x0, y0) to (x1, y1): every whole wall the stroke crosses, in the order it crosses them,
    /// as (wall index, its cents). The caller plays them (a hand's notes sound now, never on the grid).
    pub fn strum(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, out: &mut [(usize, f64); 16]) -> usize {
        let mut n = 0;
        let mut hits: [(f64, usize); 48] = [(0.0, 0); 48];
        let mut m = 0;
        for i in 0..self.n {
            let e = self.walls[i];
            if e.broken && e.reform < 0.55 { continue; }
            // the stroke's segment against the wall's: where along the stroke they cross (0..1)
            let (rx, ry) = (x1 - x0, y1 - y0);
            let (sx, sy) = (e.bx - e.ax, e.by - e.ay);
            let den = rx * sy - ry * sx;
            if den.abs() < 1e-9 { continue; }
            let t = ((e.ax - x0) * sy - (e.ay - y0) * sx) / den;
            let u = ((e.ax - x0) * ry - (e.ay - y0) * rx) / den;
            if (0.0..=1.0).contains(&t) && (-0.02..=1.02).contains(&u) && m < 48 {
                hits[m] = (t, i);
                m += 1;
            }
        }
        hits[..m].sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        for &(_, i) in hits[..m].iter() {
            if n < 16 {
                self.walls[i].flash = 1.0;
                out[n] = (i, self.walls[i].cents);
                n += 1;
            }
        }
        n
    }
    /// Empty the tank (studio's clear button).
    pub fn clear(&mut self) { self.balls.clear(); }
    /// A ball wherever a hand put it, flying off in a random direction at the tempo's speed. False when the tank is
    /// full or the point is outside the shape.
    pub fn drop_ball(&mut self, x: f64, y: f64) -> bool {
        if !self.inside(x, y) { return false; }
        let a = self.rand() * std::f64::consts::TAU;
        let sp = self.ball_speed();
        let vz = 0.003 + self.rand() * 0.004;
        self.add_ball_at(x, y, 0.02, a.cos() * sp, a.sin() * sp, vz)
    }
    pub fn rng(&mut self) -> &mut Rng { &mut self.rng }

    fn rand(&mut self) -> f64 { self.rng.next_f32() as f64 }

    fn total_degrees(&self) -> i32 { self.s.scale.degrees() as i32 * self.s.octs }
    fn cents_for_degree(&self, d: i32) -> f64 { self.s.scale.cents_for_degree(d) as f64 }

    /// The web's `buildEdges` for a plain polygon, turned by `rot`. Rebuilding keeps each wall's flash (and, as in
    /// the web app, a spinning rebuild closes any open wall: `buildEdges` makes fresh walls).
    fn rebuild(&mut self, keep_flash: bool) {
        if self.s.imp > 0 {
            self.rebuild_imp(keep_flash);
            return;
        }
        self.nseams = 0;
        if !self.planes.is_empty() {
            self.rebuild_slice(keep_flash);
            return;
        }
        let n = self.s.walls;
        let (c, s) = (self.rot.cos(), self.rot.sin());
        let rr = if self.s.curved { hyp_corner(n) * HYP_RD } else { R };
        for i in 0..n {
            let a = -std::f64::consts::FRAC_PI_2 + i as f64 * 2.0 * std::f64::consts::PI / n as f64;
            let (px, py) = (rr * a.cos(), rr * a.sin());
            self.verts[i] = (CX + (px * c - py * s), CY + (px * s + py * c));
        }
        let td = self.total_degrees();
        let mut degs = [0i32; MAX_WALLS];
        self.wall_degrees(n, td, &mut degs);
        let (mut cx, mut cy) = (0.0, 0.0);
        for v in &self.verts[..n] { cx += v.0; cy += v.1; }
        cx /= n as f64; cy /= n as f64;
        for i in 0..n {
            let (ax, ay) = self.verts[i];
            let (bx, by) = self.verts[(i + 1) % n];
            let (mut nx, mut ny) = (-(by - ay), bx - ax);
            let len = { let l = (nx * nx + ny * ny).sqrt(); if l == 0.0 { 1.0 } else { l } };
            nx /= len; ny /= len;
            if nx * (cx - ax) + ny * (cy - ay) < 0.0 { nx = -nx; ny = -ny; }
            let flash = if keep_flash { self.walls[i].flash } else { 0.0 };
            let (mut hn, mut mx, mut my) = ([0.0; 3], (ax + bx) / 2.0, (ay + by) / 2.0);
            if self.s.curved {
                (hn, mx, my) = hyp_wall(ax, ay, bx, by, cx, cy);
            }
            self.walls[i] = Wall { ax, ay, bx, by, nx, ny, deg: degs[i], cents: self.cents_for_degree(degs[i]), flash, broken: false, reform: 0.0, hn, mx, my, two: false, shep: false };
        }
        self.n = n;
        self.broken_n = 0;
    }

    /// THE IMPOSSIBLE SHAPES (the web's impEdges): a flat chart (impBox) with its sides glued by seams.
    /// Mobius: notes along the top and the bottom (one edge, round the twist), left and right glued with a flip.
    /// Klein / torus: a ring of 8 floating bars, both pairs of sides glued (Klein: top and bottom flipped).
    /// Penrose: the stairs, each step a piece of the outer wall and the stairwell's, a whole number of octaves a lap.
    fn rebuild_imp(&mut self, keep_flash: bool) {
        if self.s.imp == DRAWN { self.rebuild_drawn(keep_flash); return; }
        let name = IMPS[(self.s.imp as usize - 1).min(3)];
        let h = match name { "mobius" => R * 0.4, "penrose" => R * 0.95, _ => R * 0.8 };
        let w = if name == "mobius" { R * 1.02 } else { h };
        let (x0, y0, x1, y1) = (CX - w, CY - h, CX + w, CY + h);
        self.imp_box = [x0, y0, x1, y1];
        let td = self.total_degrees().max(1);
        let mut n = 0usize;
        let mut walls = [Wall::default(); MAX_WALLS];
        let mut push = |ax: f64, ay: f64, bx: f64, by: f64, deg: i32, nx: f64, ny: f64, two: bool, shep: bool, cents: f64| {
            if n < MAX_WALLS {
                walls[n] = Wall { ax, ay, bx, by, nx, ny, deg, cents, flash: 0.0, broken: false, reform: 0.0, hn: [0.0; 3],
                    mx: (ax + bx) / 2.0, my: (ay + by) / 2.0, two, shep };
                n += 1;
            }
        };
        let mut seams = [Seam::default(); 4];
        let mut ns = 0;
        let mut seam = |ax: f64, ay: f64, bx: f64, by: f64, nx: f64, ny: f64| { seams[ns] = Seam { ax, ay, bx, by, nx, ny, to: 0, flip: false }; ns += 1; ns - 1 };
        let mut glues: [(usize, usize, bool); 2] = [(0, 0, false); 2];
        let mut ng = 0;
        match name {
            "mobius" => {
                let k = 6;
                let mut d = [0i32; MAX_WALLS];
                self.wall_degrees(2 * k, td, &mut d);
                let ww = (x1 - x0) / k as f64;
                for i in 0..k { push(x0 + i as f64 * ww, y0, x0 + (i + 1) as f64 * ww, y0, d[i], 0.0, 1.0, false, false, self.cents_for_degree(d[i])); }
                for i in 0..k { push(x0 + i as f64 * ww, y1, x0 + (i + 1) as f64 * ww, y1, d[k + i], 0.0, -1.0, false, false, self.cents_for_degree(d[k + i])); }
                let a = seam(x1, y0, x1, y1, -1.0, 0.0);
                let b = seam(x0, y0, x0, y1, 1.0, 0.0);
                glues[ng] = (a, b, true); ng += 1;
            }
            "klein" | "torus" => {
                let k = 8;
                let mut d = [0i32; MAX_WALLS];
                self.wall_degrees(k, td, &mut d);
                let rr = (x1 - x0) * 0.27;
                let hl = rr * (std::f64::consts::PI / k as f64).sin() * 0.8;
                for i in 0..k {
                    let a = -std::f64::consts::FRAC_PI_2 + i as f64 * std::f64::consts::TAU / k as f64;
                    let (cx, cy, tx, ty) = (CX + a.cos() * rr, CY + a.sin() * rr, -a.sin(), a.cos());
                    push(cx - tx * hl, cy - ty * hl, cx + tx * hl, cy + ty * hl, d[i], a.cos(), a.sin(), true, false, self.cents_for_degree(d[i]));
                }
                let a = seam(x1, y0, x1, y1, -1.0, 0.0);
                let b = seam(x0, y0, x0, y1, 1.0, 0.0);
                glues[ng] = (a, b, false); ng += 1;
                let c = seam(x0, y0, x1, y0, 0.0, 1.0);
                let e = seam(x0, y1, x1, y1, 0.0, -1.0);
                glues[ng] = (c, e, name == "klein"); ng += 1;
            }
            _ => {
                // the stairs: a whole number of octaves a lap, one step a degree
                let len = self.s.scale.degrees();
                let s2 = (len * ((20.0 / len as f64).round().max(1.0) as usize)).min(36);
                let q = s2 / 4;
                let rem = s2 - 4 * q;
                let ih = (x1 - x0) / 2.0 * PEN_IN;
                let o = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
                let ii = [(CX - ih, CY - ih), (CX + ih, CY - ih), (CX + ih, CY + ih), (CX - ih, CY + ih)];
                let ni = [(0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)];
                let mut st = 0i32;
                for side in 0..4 {
                    let cnt = q + if side < rem { 1 } else { 0 };
                    let (oa, ob, ia, ib) = (o[side], o[(side + 1) % 4], ii[side], ii[(side + 1) % 4]);
                    for j in 0..cnt {
                        let (f0, f1) = (j as f64 / cnt as f64, (j + 1) as f64 / cnt as f64);
                        let l = |a: (f64, f64), b: (f64, f64), f: f64| (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                        let (p0, p1, i0, i1) = (l(oa, ob, f0), l(oa, ob, f1), l(ia, ib, f0), l(ia, ib, f1));
                        let c = self.cents_for_degree(st);
                        push(p0.0, p0.1, p1.0, p1.1, st, ni[side].0, ni[side].1, false, true, c);
                        push(i0.0, i0.1, i1.0, i1.1, st, -ni[side].0, -ni[side].1, true, true, c);
                        st += 1;
                    }
                }
            }
        }
        for &(a, b, flip) in glues[..ng].iter() {
            seams[a].to = b;
            seams[b].to = a;
            seams[a].flip = flip;
            seams[b].flip = flip;
        }
        for i in 0..n {
            if keep_flash && i < self.n { walls[i].flash = self.walls[i].flash; }
        }
        self.walls[..n].copy_from_slice(&walls[..n]);
        self.n = n;
        self.seams = seams;
        self.nseams = ns;
        self.verts[0] = (x0, y0);
        self.verts[1] = (x1, y0);
        self.verts[2] = (x1, y1);
        self.verts[3] = (x0, y1);
        self.broken_n = 0;
    }

    /// The drawing's walls: long ones low, short ones high, like the bars of a xylophone (the web's doodEdges).
    fn rebuild_drawn(&mut self, keep_flash: bool) {
        self.imp_box = [CX - R, CY - R, CX + R, CY + R];
        self.nseams = 0;
        self.broken_n = 0;
        let Some(d) = self.drawing.clone() else { self.n = 0; return };
        let n = d.px.len();
        let mut degs = [0i32; MAX_WALLS];
        self.wall_degrees(n, self.total_degrees().max(1), &mut degs);
        degs[..n].sort_unstable();
        for i in 0..n {
            let ((ax, ay), (bx, by)) = (d.px[i], d.px[(i + 1) % n]);
            let l = (bx - ax).hypot(by - ay).max(1e-9);
            let deg = degs[d.rank[i]];
            let flash = if keep_flash && i < self.n { self.walls[i].flash } else { 0.0 };
            self.walls[i] = Wall { ax, ay, bx, by, nx: -(by - ay) / l, ny: (bx - ax) / l, deg, cents: self.cents_for_degree(deg), flash, broken: false, reform: 0.0,
                hn: [0.0; 3], mx: (ax + bx) / 2.0, my: (ay + by) / 2.0, two: false, shep: false };
        }
        self.n = n;
    }
    /// One little step of a ball in a drawing (the web's doodStep): off the nearest wall, or off a corner that pokes in.
    fn drawn_step(&mut self, d: &Drawing, b: &mut Ball, ts: f64, now: f64) {
        let Some((i, nx, ny, cx, cy)) = d.touch(b.x, b.y) else { return };
        if self.walls[i].broken { return; } // the burst
        let vn = b.vx * nx + b.vy * ny;
        b.x = cx + nx * (BR + 0.01);
        b.y = cy + ny * (BR + 0.01);
        if vn >= 0.0 { return; }
        b.vx -= 2.0 * vn * nx;
        b.vy -= 2.0 * vn * ny;
        self.jitter(b);
        Self::off_wall(b, -nx, -ny, 0.0);
        self.walls[i].flash = 1.0;
        if now - b.last_hit > 60.0 {
            b.last_hit = now;
            let gd = self.goo.density(b.x, b.y, b.z);
            let goo = if gd > 0.3 { (0.35 + 0.65 * ((gd - 0.3) / 0.6).min(1.0)).min(1.0) } else { 0.0 };
            let imp = (vn.abs() / if ts == 0.0 { 1.0 } else { ts }).min(1.0) * (1.0 - goo * 0.45);
            self.rang += 1.0;
            self.trigger(self.walls[i].cents, imp, goo, false, Some(i), now);
            self.goo.splash(b.x, b.y, b.z, nx, ny, &mut self.rng);
        }
    }

    /// a ball out through a seam comes in through its partner: the same place along it (mirrored when the glue flips),
    /// as far in as it had gone out, the same speed, turned to match (the web's impSeam)
    fn imp_seam(&self, b: &mut Ball) -> bool {
        for k in 0..self.nseams {
            let s = self.seams[k];
            let d = (b.x - s.ax) * s.nx + (b.y - s.ay) * s.ny;
            if d >= 0.0 { continue; }
            let (ex, ey) = (s.bx - s.ax, s.by - s.ay);
            let l = { let l = ex.hypot(ey); if l == 0.0 { 1.0 } else { l } };
            let (tx, ty) = (ex / l, ey / l);
            let mut t = ((b.x - s.ax) * tx + (b.y - s.ay) * ty) / l;
            if !(-0.15..=1.15).contains(&t) { continue; }
            t = t.clamp(0.0, 1.0);
            let p = self.seams[s.to];
            let (px, py) = (p.bx - p.ax, p.by - p.ay);
            let pl = { let l = px.hypot(py); if l == 0.0 { 1.0 } else { l } };
            let t2 = if s.flip { 1.0 - t } else { t };
            let dd = (-d).min(BR);
            let vt = b.vx * tx + b.vy * ty;
            let vn = b.vx * s.nx + b.vy * s.ny;
            let vt2 = if s.flip { -vt } else { vt };
            b.x = p.ax + px * t2 + p.nx * dd;
            b.y = p.ay + py * t2 + p.ny * dd;
            b.vx = vt2 * px / pl - vn * p.nx;
            b.vy = vt2 * py / pl - vn * p.ny;
            return true;
        }
        false
    }
    /// never in the stairwell: out onto the nearest flight (the web's penOut)
    fn pen_out(&self, b: &mut Ball) {
        let ih = (self.imp_box[2] - self.imp_box[0]) / 2.0 * PEN_IN;
        let (dx, dy) = (b.x - CX, b.y - CY);
        if dx.abs() < ih && dy.abs() < ih {
            if dx.abs() > dy.abs() { b.x = CX + if dx < 0.0 { -1.0 } else { 1.0 } * (ih + BR + 1.0); }
            else { b.y = CY + if dy < 0.0 { -1.0 } else { 1.0 } * (ih + BR + 1.0); }
        }
    }
    /// an impossible shape's seams and box, for drawing
    pub fn imp_seams(&self) -> &[Seam] { &self.seams[..self.nseams] }

    /// A solid's planes and notes, for the settings now (the web's `solidSet`): a face per plane, its degree the
    /// web's (an orb plays every note once, low to high; the others ascend round like walls, on the home chord).
    fn make_solid(&mut self) {
        self.planes.clear();
        self.face_deg.clear();
        self.faces.clear();
        self.face_cen.clear();
        self.face_nb.clear();
        if self.s.solid == 0 {
            return;
        }
        let td = self.total_degrees().max(1);
        let name = match SOLIDS[(self.s.solid as usize - 1).min(SOLIDS.len() - 1)] {
            "orb" => format!("orb{}", (td as usize).clamp(solid::ORB_MINF, solid::ORB_MAXF)),
            n => n.to_string(),
        };
        let Some(pl) = solid::solid_planes(&name) else { return };
        let n = pl.len();
        if name.starts_with("orb") {
            self.face_deg = solid::orb_face_degrees(&pl, td as usize).into_iter().map(|d| d as i32).collect();
        } else {
            let mut idx: Vec<usize> = (0..n).collect();
            idx.sort_by(|&a, &b| {
                let (pa, pb) = (pl[a].n, pl[b].n);
                let by_y = pb[1] - pa[1];
                let k = if by_y != 0.0 { by_y } else { pa[2].atan2(pa[0]) - pb[2].atan2(pb[0]) };
                k.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
            });
            let mut d = [0i32; MAX_WALLS];
            self.wall_degrees(n.min(MAX_WALLS), td, &mut d);
            self.face_deg = vec![0; n];
            for (j, &k) in idx.iter().enumerate() {
                self.face_deg[k] = d[j.min(MAX_WALLS - 1)];
            }
        }
        self.faces = solid::solid_faces(&pl).into_iter().map(|f| f.into_iter().map(|q| q.p).collect()).collect();
        self.face_flash = vec![0.0; n];
        self.face_cen = self.faces.iter().map(|f| {
            let mut c = [0.0; 3];
            for p in f { c[0] += p[0]; c[1] += p[1]; c[2] += p[2]; }
            let k = f.len().max(1) as f64;
            [c[0] / k, c[1] / k, c[2] / k]
        }).collect();
        // two faces are neighbours when they share an edge (two corners)
        self.face_nb = (0..self.faces.len()).map(|i| (0..self.faces.len()).filter(|&j| j != i && self.faces[j].len() >= 3 && {
            let shared = self.faces[i].iter().filter(|a| self.faces[j].iter().any(|b| (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2]) < 0.5)).count();
            shared >= 2
        }).collect()).collect();
        self.planes = pl;
    }

    /// The middle slice (z = 0) of the solid turned by `rot`: the flat walls the goo, the beat lock and the window
    /// use, each tagged with the face that cut it (the web's `solidSlice`).
    fn rebuild_slice(&mut self, keep_flash: bool) {
        let (c, s) = (self.rot.cos(), self.rot.sin());
        let big = R * 8.0;
        let mut poly = [(0.0f64, 0.0f64, -1i32); 96];
        let mut np = 4;
        poly[0] = (-big, -big, -1);
        poly[1] = (big, -big, -1);
        poly[2] = (big, big, -1);
        poly[3] = (-big, big, -1);
        let mut tmp = [(0.0f64, 0.0f64, -1i32); 96];
        for (k, p) in self.planes.iter().enumerate() {
            let (nx, ny) = (p.n[0] * c - p.n[1] * s, p.n[0] * s + p.n[1] * c);
            if nx.hypot(ny) < 1e-9 {
                continue; // parallel to the slice: it cuts nothing here
            }
            let mut m = 0;
            for i in 0..np {
                let a = poly[i];
                let b = poly[(i + 1) % np];
                let da = nx * a.0 + ny * a.1 - p.d;
                let db = nx * b.0 + ny * b.1 - p.d;
                if da <= 0.0 && m < 96 {
                    tmp[m] = a;
                    m += 1;
                }
                if (da < 0.0) != (db < 0.0) && m < 96 {
                    let t = da / (da - db);
                    // the new point starts the edge along this plane when going out -> in
                    let tag = if da <= 0.0 { k as i32 } else { a.2 };
                    tmp[m] = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, tag);
                    m += 1;
                }
            }
            // after a crossing out -> in, the edge starting at the crossing lies along plane k
            poly[..m].copy_from_slice(&tmp[..m]);
            np = m;
            // tag fix: an edge along plane k starts at the point where the polygon re-enters
            for i in 0..np {
                let a = poly[i];
                let b = poly[(i + 1) % np];
                let on = |q: (f64, f64, i32)| (nx * q.0 + ny * q.1 - p.d).abs() < 1e-6;
                if on(a) && on(b) {
                    poly[i].2 = k as i32;
                }
            }
            if np < 3 {
                break;
            }
        }
        // drop zero-length edges
        let mut n = 0;
        let mut verts = [(0.0f64, 0.0f64, -1i32); 96];
        for i in 0..np {
            let v = poly[i];
            if n > 0 && (verts[n - 1].0 - v.0).hypot(verts[n - 1].1 - v.1) < 0.05 {
                verts[n - 1].2 = v.2;
                continue;
            }
            verts[n] = v;
            n += 1;
        }
        if n > 1 && (verts[n - 1].0 - verts[0].0).hypot(verts[n - 1].1 - verts[0].1) < 0.05 {
            n -= 1;
        }
        let n = n.min(MAX_WALLS);
        let (hk, curved) = (hkr(), self.s.curved);
        for i in 0..n {
            self.verts[i] = if curved {
                // a curved solid's slice: its corners, Klein -> Poincare (the web's buildEdges); the walls between are
                // the curved plane's straight lines (its Klein edges are straight, so this is exact)
                let u = klein_to_ball([verts[i].0 / hk, verts[i].1 / hk, 0.0]);
                (CX + u[0] * HYP_RD, CY + u[1] * HYP_RD)
            } else {
                (CX + verts[i].0, CY + verts[i].1)
            };
        }
        for i in 0..n {
            let (ax, ay) = self.verts[i];
            let (bx, by) = self.verts[(i + 1) % n];
            let (mut nx, mut ny) = (-(by - ay), bx - ax);
            let len = { let l = (nx * nx + ny * ny).sqrt(); if l == 0.0 { 1.0 } else { l } };
            nx /= len; ny /= len;
            if nx * (CX - ax) + ny * (CY - ay) < 0.0 { nx = -nx; ny = -ny; }
            let face = verts[i].2;
            let deg = if face >= 0 { self.face_deg.get(face as usize).copied().unwrap_or(0) } else { 0 };
            let flash = if keep_flash { self.walls[i].flash } else { 0.0 };
            let (broken, reform) = if keep_flash { (self.walls[i].broken, self.walls[i].reform) } else { (false, 0.0) };
            let (hn, mx, my) = if curved { hyp_wall(ax, ay, bx, by, CX, CY) } else { ([0.0; 3], (ax + bx) / 2.0, (ay + by) / 2.0) };
            self.walls[i] = Wall { ax, ay, bx, by, nx, ny, deg, cents: self.cents_for_degree(deg), flash, broken, reform, hn, mx, my, two: false, shep: false };
            self.wall_face[i] = face;
        }
        self.n = n;
        if !keep_flash {
            self.broken_n = 0;
        }
    }

    /// Is the solid's face k open (a slice wall it owns is broken)?
    fn face_open(&self, k: usize) -> bool {
        (0..self.n).any(|i| self.wall_face[i] == k as i32 && self.walls[i].broken && self.walls[i].reform < 0.55)
    }

    /// The solid's faces now (turned by rot), their degrees and flashes: for drawing. Empty for a prism.
    pub fn solid_faces(&self) -> (&[Vec<[f64; 3]>], &[i32], &[f64]) {
        (&self.faces, &self.face_deg, &self.face_flash)
    }
    /// The solid's face planes (unturned; `rot` turns them about z). Empty for a prism.
    pub fn planes(&self) -> &[solid::Plane] { &self.planes }

    /// ONE STEP INSIDE A SOLID (the web's `solidSub`): the ball moves in all three directions; a face it pushes out
    /// through reflects it (v - 2(v.n)n) and plays that face's note. An open face lets it out. True: it has left.
    fn solid_sub(&mut self, b: &mut Ball, isub: f64, ts: f64, now: f64) -> bool {
        if !b.s3 {
            b.s3 = true;
            let a = (self.rand() - 0.5) * 1.6;
            let sp = { let s = b.vx.hypot(b.vy); if s == 0.0 { ts } else { s } };
            let c = a.cos();
            b.vx *= c;
            b.vy *= c;
            b.vz = a.sin() * sp / BOXD;
            if b.z < 0.08 || b.z > 0.92 { b.z = 0.5; }
        }
        let (c, s) = (self.rot.cos(), self.rot.sin());
        let (mut x, mut y) = (b.x - CX + b.vx * isub, b.y - CY + b.vy * isub);
        let (mut vx, mut vy, mut vz) = (b.vx, b.vy, b.vz * BOXD);
        let mut z = (b.z - 0.5) * BOXD + vz * isub;
        let mut hit: i32 = -1;
        let mut hvn = 0.0;
        for k in 0..self.planes.len() {
            let p = self.planes[k];
            let (nx, ny, nz) = (p.n[0] * c - p.n[1] * s, p.n[0] * s + p.n[1] * c, p.n[2]);
            let dist = nx * x + ny * y + nz * z - p.d;
            if dist <= -BR { continue; }
            if self.face_open(k) { continue; }
            let vn = nx * vx + ny * vy + nz * vz;
            if vn > 0.0 && self.worm_on {
                // a wormhole on this face: in it goes (the web's solidSub, see PORTAL SPACE)
                if let Some(wi) = self.worm_on_site(true, k, x - dist * nx, y - dist * ny, z - dist * nz) {
                    b.x = x + CX;
                    b.y = y + CY;
                    b.z = z / BOXD + 0.5;
                    self.worm_enter(b, wi, vx, vy, vz, now);
                    return false;
                }
            }
            if vn > 0.0 {
                vx -= 2.0 * vn * nx;
                vy -= 2.0 * vn * ny;
                vz -= 2.0 * vn * nz;
                x -= (dist + BR) * nx;
                y -= (dist + BR) * ny;
                z -= (dist + BR) * nz;
                hit = k as i32;
                hvn = vn;
            } else if dist > -BR * 0.5 {
                x -= (dist + BR) * nx;
                y -= (dist + BR) * ny;
                z -= (dist + BR) * nz;
            }
        }
        b.x = x + CX;
        b.y = y + CY;
        b.z = z / BOXD + 0.5;
        b.vx = vx;
        b.vy = vy;
        b.vz = vz / BOXD;
        if x.hypot(y).hypot(z) > solid::SOLID_R * 2.5 { return true; }
        if hit >= 0 {
            let k = hit as usize;
            self.face_flash[k] = 1.0;
            for i in 0..self.n {
                if self.wall_face[i] == hit { self.walls[i].flash = 1.0; }
            }
            if now - b.last_hit > 60.0 {
                b.last_hit = now;
                let gd = self.goo.density(b.x, b.y, b.z);
                let under = gd > 0.3;
                let depth = if under { ((gd - 0.3) / 0.6).min(1.0) } else { 0.0 };
                if under && b.visc == 0.0 { b.visc = 0.80 + self.rand() * 0.12; }
                let goo = if under { ((0.35 + 0.65 * depth) * ((1.0 - b.visc) / 0.2)).min(1.0) } else { 0.0 };
                let imp = (hvn.abs() / if ts == 0.0 { 1.0 } else { ts }).min(1.0) * (1.0 - goo * 0.45);
                let cents = self.cents_for_degree(self.face_deg[k]);
                let wall = (0..self.n).find(|&i| self.wall_face[i] == hit);
                self.trigger(cents, imp, goo, false, wall, now);
                let p = self.planes[k];
                let (nx, ny) = (p.n[0] * c - p.n[1] * s, p.n[0] * s + p.n[1] * c);
                self.goo.splash(b.x, b.y, b.z.clamp(0.0, 1.0), -nx, -ny, &mut self.rng);
                self.jitter(b);
            }
            let p = self.planes[k];
            Self::off_wall(b, p.n[0] * c - p.n[1] * s, p.n[0] * s + p.n[1] * c, p.n[2]);
        }
        false
    }

    /// ONE STEP INSIDE A CURVED SOLID (the web's `hypSolidSub`): as `hyp_sub` in 2D, on the hyperboloid in R^{3,1}: a
    /// straight line is P cosh s + V sinh s, a face is the plane with Minkowski normal (d / HKR, n), a bounce is the
    /// Lorentz mirror. True: it has left (out through an open face to the rim).
    fn hyp_solid_sub(&mut self, b: &mut Ball, isub: f64, ts: f64, now: f64) -> bool {
        if !b.s3 {
            b.s3 = true;
            let a = (self.rand() - 0.5) * 1.6;
            let sp = { let s = b.vx.hypot(b.vy); if s == 0.0 { ts } else { s } };
            let c = a.cos();
            b.vx *= c;
            b.vy *= c;
            b.vz = a.sin() * sp / BOXD;
            if b.z < 0.08 || b.z > 0.92 { b.z = 0.5; }
        }
        let (rb, k) = (HYP_RD, hkr());
        let (c, s) = (self.rot.cos(), self.rot.sin());
        let vzp = b.vz * BOXD;
        let sp = b.vx.hypot(b.vy).hypot(vzp);
        let u = [(b.x - CX) / rb, (b.y - CY) / rb, (b.z - 0.5) * BOXD / rb];
        let r2 = u[0] * u[0] + u[1] * u[1] + u[2] * u[2];
        if !(r2 < 0.995) { return true; }
        let d = 1.0 - r2;
        let mut p = [(1.0 + r2) / d, 2.0 * u[0] / d, 2.0 * u[1] / d, 2.0 * u[2] / d];
        let mut v;
        if sp > 1e-9 {
            let w = [b.vx / sp, b.vy / sp, vzp / sp];
            let uw = u[0] * w[0] + u[1] * w[1] + u[2] * w[2];
            v = [2.0 * uw / d, w[0] + 2.0 * u[0] * uw / d, w[1] + 2.0 * u[1] * uw / d, w[2] + 2.0 * u[2] * uw / d];
            let ds = 2.0 * sp * isub / rb;
            let (ch, sh) = (ds.cosh(), ds.sinh());
            let p2 = [0, 1, 2, 3].map(|i| ch * p[i] + sh * v[i]);
            v = [0, 1, 2, 3].map(|i| sh * p[i] + ch * v[i]);
            p = p2;
        } else {
            v = [0.0, 1.0, 0.0, 0.0];
        }
        let sr = (2.0 * BR / rb).sinh();
        let (mut hit, mut hvn, mut outside): (i32, f64, bool) = (-1, 0.0, false);
        for kk in 0..self.planes.len() {
            let pl = self.planes[kk];
            let (nx, ny) = (pl.n[0] * c - pl.n[1] * s, pl.n[0] * s + pl.n[1] * c);
            let mut nn = [pl.d / k, nx, ny, pl.n[2]];
            let nl = mdot4(nn, nn).max(1e-12).sqrt();
            nn = nn.map(|x| x / nl); // outward: mdot(P, N) > 0 is outside
            let dd = mdot4(p, nn);
            if dd > sr { outside = true; }
            if self.face_open(kk) || dd <= -sr { continue; }
            let vn = mdot4(v, nn);
            if vn <= 0.0 {
                if dd > 0.0 { p = [0, 1, 2, 3].map(|i| p[i] - 2.0 * dd * nn[i]); } // a face sliding in carries the ball in
                continue;
            }
            v = [0, 1, 2, 3].map(|i| v[i] - 2.0 * vn * nn[i]);
            if dd > 0.0 { p = [0, 1, 2, 3].map(|i| p[i] - 2.0 * dd * nn[i]); }
            hit = kk as i32;
            hvn = vn;
            outside = false;
        }
        p[0] = (1.0 + p[1] * p[1] + p[2] * p[2] + p[3] * p[3]).sqrt();
        let pv = mdot4(p, v);
        v = [0, 1, 2, 3].map(|i| v[i] + pv * p[i]);
        let q = 1.0 + p[0];
        let nu = [p[1] / q, p[2] / q, p[3] / q];
        if outside && nu[0] * nu[0] + nu[1] * nu[1] + nu[2] * nu[2] > 0.9 { return true; }
        let du = [v[1] / q - p[1] * v[0] / (q * q), v[2] / q - p[2] * v[0] / (q * q), v[3] / q - p[3] * v[0] / (q * q)];
        let dl = { let l = du[0].hypot(du[1]).hypot(du[2]); if l == 0.0 { 1.0 } else { l } };
        b.x = CX + nu[0] * rb;
        b.y = CY + nu[1] * rb;
        b.z = nu[2] * rb / BOXD + 0.5;
        if sp > 1e-9 {
            b.vx = sp * du[0] / dl;
            b.vy = sp * du[1] / dl;
            b.vz = sp * du[2] / dl / BOXD;
        }
        if hit >= 0 {
            let kk = hit as usize;
            self.face_flash[kk] = 1.0;
            for i in 0..self.n {
                if self.wall_face[i] == hit { self.walls[i].flash = 1.0; }
            }
            self.jitter(b);
            let p = self.planes[kk];
            Self::off_wall(b, p.n[0] * c - p.n[1] * s, p.n[0] * s + p.n[1] * c, p.n[2]);
            if now - b.last_hit > 60.0 {
                b.last_hit = now;
                let gd = self.goo.density(b.x, b.y, b.z);
                let under = gd > 0.3;
                let depth = if under { ((gd - 0.3) / 0.6).min(1.0) } else { 0.0 };
                if under && b.visc == 0.0 { b.visc = 0.80 + self.rand() * 0.12; }
                let goo = if under { ((0.35 + 0.65 * depth) * ((1.0 - b.visc) / 0.2)).min(1.0) } else { 0.0 };
                let imp = (hvn.abs() * sp / if ts == 0.0 { 1.0 } else { ts }).min(1.0) * (1.0 - goo * 0.45);
                let cents = self.cents_for_degree(self.face_deg[kk]);
                let wall = (0..self.n).find(|&i| self.wall_face[i] == hit);
                self.trigger(cents, imp, goo, false, wall, now);
                let pl = self.planes[kk];
                let (nx, ny) = (pl.n[0] * c - pl.n[1] * s, pl.n[0] * s + pl.n[1] * c);
                self.goo.splash(b.x, b.y, b.z.clamp(0.0, 1.0), -nx, -ny, &mut self.rng);
            }
        }
        false
    }

    /// The web's `wallDegrees`: walls ascend round the shape, two of every three pulled onto the home chord.
    fn wall_degrees(&self, n: usize, td: i32, out: &mut [i32; MAX_WALLS]) {
        let len = self.s.scale.degrees() as i32;
        let mut ct = [0usize; 3];
        let k = home_chord(self.s.scale.cents, &mut ct);
        let is_tri = |d: i32| ct[..k].contains(&(d.rem_euclid(len) as usize));
        let mut prev = -1;
        for i in 0..n {
            let mut d = (i as f64 / n as f64 * td as f64).round() as i32;
            let (mut best, mut bd) = (None, 99);
            for c in d - 1..=d + 1 {
                if c < 0 || c >= td || c <= prev || !is_tri(c) { continue; }
                let dist = (c - d).abs();
                if dist < bd { bd = dist; best = Some(c); }
            }
            if let Some(b) = best { d = b; }
            if d < prev { d = prev; }
            if d >= td { d = td - 1; }
            out[i] = d;
            prev = d;
        }
    }

    /// Is a point inside the shape? (ray casting, the web's `inPoly`)
    pub fn inside(&self, x: f64, y: f64) -> bool {
        if let Some(d) = self.drawn() { return drawn::inside(x, y, &d.px); }
        if self.s.imp > 0 {
            let b = self.imp_box;
            return x > b[0] && x < b[2] && y > b[1] && y < b[3];
        }
        let vs = &self.verts[..self.n];
        let mut inside = false;
        let mut j = vs.len() - 1;
        for i in 0..vs.len() {
            let (xi, yi) = vs[i];
            let (xj, yj) = vs[j];
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi { inside = !inside; }
            j = i;
        }
        inside
    }

    /// A new ball where the web's `zInit` puts one: at the front glass, drifting back.
    pub fn add_ball_at(&mut self, x: f64, y: f64, z: f64, vx: f64, vy: f64, vz: f64) -> bool {
        if self.balls.len() >= self.balls.capacity() { return false; }
        let (x, y) = self.drawn().map_or((x, y), |d| d.fit(x, y));
        self.balls.push(Ball { x, y, z, vx, vy, vz, tq: 1.0, tg: 0.0, bl: 0, last_hit: f64::NEG_INFINITY, last_pane: f64::NEG_INFINITY, pane_n: 0, visc: 0.0, s3: false, warp: false, wa: 0, wb: 1, wt0: 0.0, wdur: 0.0, wc: [0.0; 3], wn: [0.0; 3], wt1: [0.0; 3], wt2: [0.0; 3], wv: [0.0; 3], wspd: 0.0, ln: false, st: 0.0, sc: 0.0 });
        true
    }

    /// A ball from the middle in a random direction at the tempo's speed, starting at the front glass (`zInit`).
    pub fn add_ball(&mut self) -> bool {
        let a = self.rand() * std::f64::consts::TAU;
        let r0 = R * 0.3 * self.rand();
        let sp = self.ball_speed();
        let vz = 0.003 + self.rand() * 0.004;
        self.add_ball_at(CX + a.cos() * r0, CY + a.sin() * r0, 0.02, a.cos() * sp, a.sin() * sp, vz)
    }

    /// Steady, tempo-driven ball speed (px a tick).
    pub fn ball_speed(&self) -> f64 { (self.bpm / 80.0) * 3.4 }

    /// Grid step `c`'s length in ms (swing: the even steps lean long, the odd ones short).
    pub fn tick_interval(&self, c: u64) -> f64 {
        let beat = 60.0 / self.bpm;
        let mut d = self.s.div * 4.0 * beat;
        if self.s.swing > 0.01 { d *= if c % 2 == 0 { 1.0 + self.s.swing * 0.5 } else { 1.0 - self.s.swing * 0.5 }; }
        d * 1000.0
    }

    /// One bar has passed (the host's bar line). A wall opens every 8 bars and the oldest gap heals every 24, so the
    /// oldest notes drift out and the tank never jams (the web's `advanceHarmony`, slime on).
    pub fn on_bar(&mut self) {
        self.sing.on_bar(self.now);
        self.bar_walls();
    }
    /// The conductor's bar line, `at` ms, planned before the tank gets there: the ear takes it when it does.
    pub fn bar_ahead(&mut self, at: f64, beats: f64, deg: i32, now: sing::Chord, next: sing::Chord) {
        self.home_root_deg = deg;
        self.sing.bar_ahead(at, beats, now, next);
        self.bar_walls();
    }
    fn bar_walls(&mut self) {
        if self.s.imp > 0 { return; } // its own space: nothing opens
        self.wall_bars += 1;
        if self.wall_bars % 8 == 0 { self.break_wall(); }
        if self.wall_bars % 24 == 0 { self.repair_wall(); }
    }

    fn break_wall(&mut self) {
        if self.now - self.last_break < 650.0 { return; }
        self.last_break = self.now;
        let n = self.n;
        let live = self.walls[..n].iter().filter(|e| !e.broken).count();
        let broken_now = n - live;
        if broken_now >= ((n as f64 * 0.34).floor() as usize).max(1) || live <= 3 { return; }
        let len = self.s.scale.degrees() as i32;
        let root = self.home_root_deg.rem_euclid(len);
        // don't open the tonic wall: the harmony stays grounded
        let is_cand = |e: &Wall| !e.broken && deg_of(self.s.scale, e.cents) != root;
        let cand = self.walls[..n].iter().filter(|e| is_cand(e)).count();
        let pool = if cand > 0 { cand } else { live };
        let pick = (self.rand() * pool as f64) as usize;
        let mut k = 0;
        for i in 0..n {
            let e = self.walls[i];
            let ok = if cand > 0 { is_cand(&e) } else { !e.broken };
            if !ok { continue; }
            if k == pick {
                self.walls[i].broken = true;
                self.walls[i].reform = 0.0;
                if self.broken_n < MAX_WALLS { self.broken_order[self.broken_n] = i; self.broken_n += 1; }
                break;
            }
            k += 1;
        }
    }

    fn repair_wall(&mut self) {
        if self.broken_n == 0 { return; }
        let i = self.broken_order[0];
        self.broken_order.copy_within(1..self.broken_n, 0);
        self.broken_n -= 1;
        if !self.walls[i].broken { return; }
        self.walls[i].reform = 0.001;
    }

    /// One 60 Hz physics step. Returns this tick's hits.
    /// Spread the goo's after-move work over the audio blocks between ticks (the plugin; see goo.rs). Same numbers.
    pub fn set_goo_deferred(&mut self, on: bool) {
        self.goo_deferred = on;
        self.goo.set_deferred(on);
    }
    /// The goo's after-move work left before the next tick, in drops.
    pub fn goo_pending(&self) -> usize { self.goo.pending() }
    /// Do up to `budget` drops of it.
    pub fn goo_work(&mut self, budget: usize) { self.goo.work(budget); }

    /// One tick with the DAW stopped, for a hand's own notes: the slime adds none.
    pub fn tick_by_hand(&mut self, clock: &Clock) -> &[Hit] {
        let auto = std::mem::replace(&mut self.s.auto_notes, false);
        self.tick(clock);
        self.s.auto_notes = auto;
        &self.hits
    }

    pub fn tick(&mut self, clock: &Clock) -> &[Hit] {
        self.goo.finish(); // the last tick's goo work, if the blocks left any: the balls below read it
        self.hits.clear();
        self.playing = clock.playing;
        if !clock.playing { return &self.hits; } // the DAW stopped: the tank is frozen
        self.bpm = clock.bpm.max(1.0);
        let now = clock.now_ms;
        self.now = now;
        self.sing.advance(now);
        // the grid (the web's transport): drift-free, re-anchors if it fell far behind
        let ti = self.tick_interval(self.tick_count);
        if now - self.last_tick >= ti {
            self.last_tick = if now - self.last_tick > ti * 3.0 { now } else { self.last_tick + ti };
            self.tick_count += 1;
        }
        // base spin (studio): the same walls, turned; a struck one keeps its flash. A flick adds momentum that eases off
        self.spin_u *= 0.985;
        if self.spin_u.abs() < 1e-5 { self.spin_u = 0.0; }
        if self.s.imp == 0 && (self.s.spin != 0.0 || self.spin_u != 0.0) {
            let d = self.s.spin * 0.0003 + self.spin_u;
            self.rot += d;
            self.rebuild(true);
            self.rot_v = d;
        } else { self.rot_v = 0.0; }
        if self.s.auto_notes { self.auto_notes(now); }
        self.worm_tick(now);
        self.step(now);
        self.goo.set_deferred(self.goo_deferred); // a new shape's goo starts undeferred
        self.goo_planes();
        let gap = self.gap();
        self.goo.step(now, self.bpm, &self.walls[..self.n], &self.balls, gap, &mut self.rng);
        // the view leans round once every 16 bars (the web's `viewTick`, which the balls' gravity reads)
        self.phi += std::f64::consts::TAU * (FIXED / 1000.0) / (16.0 * (4.0 * 60.0 / self.bpm).max(0.2));
        // a healing wall fades back in (the web does this in the 3D draw, wallUpkeep)
        for e in self.walls[..self.n].iter_mut() {
            if e.broken && e.reform > 0.0 { e.reform = (e.reform + 0.007).min(1.0); if e.reform >= 1.0 { e.broken = false; e.reform = 0.0; } }
            e.flash *= 0.86;
        }
        for f in self.face_flash.iter_mut() { *f *= 0.86; }
        &self.hits
    }

    /// The slime's auto-notes (the web's transport): one roll a beat, a strong beat every other one. A note floats in
    /// only while the air is fairly clear (fewer than 7 balls): 60% on a strong beat, 22% on a weak one.
    fn auto_notes(&mut self, now: f64) {
        let beat = 60000.0 / self.bpm.max(40.0);
        let mut next = match self.mel_next { Some(m) if now - m <= beat * 4.0 => m, _ => now }; // (re)start without a burst
        while now >= next {
            let strong = self.mel_step_n % 2 == 0;
            if self.balls.len() < 7 {
                let roll = self.rand();
                if roll < if strong { 0.6 } else { 0.22 } { self.auto_melody_note(strong); }
            }
            self.mel_step_n += 1;
            next += beat;
        }
        self.mel_next = Some(next);
    }

    /// A gentle, floaty ball, leaned toward the wall that plays the melody's next note. The lean is wide, so the
    /// geometry still decides a lot (the web's `autoMelodyNote`).
    fn auto_melody_note(&mut self, strong: bool) {
        let len = self.s.scale.degrees() as i32;
        let root = self.home_root_deg;
        let deg = { let rng = &mut self.rng; self.melody.next_deg(strong, len, root, sing::thirds(self.s.scale), &mut || rng.next_f32() as f64) };
        let cents = self.cents_for_degree(deg);
        let td = self.total_degrees();
        let oct = ((cents / 1200.0).floor() as i32).min((td as f64 / len as f64).ceil() as i32 - 1).max(0);
        let dd = (td - 1).min(oct * len + deg_of(self.s.scale, cents)); // the note-wall we lean toward
        self.aim_deg = dd;
        let ang = self.rot - std::f64::consts::FRAC_PI_2 + ((dd as f64 + 0.5) / td as f64) * std::f64::consts::TAU
            + (self.rand() - 0.5) * 1.4;
        let sp = self.ball_speed() * (0.45 + self.rand() * 0.3);
        let r0 = R * 0.14 * self.rand();
        if self.balls.len() >= MAXBALLS { return; } // full: skip this note, the open walls let old ones go
        let vz = 0.003 + self.rand() * 0.004;
        self.add_ball_at(CX + ang.cos() * r0, CY + ang.sin() * r0, 0.02, ang.cos() * sp, ang.sin() * sp, vz);
    }

    fn step(&mut self, now: f64) {
        self.balls.retain(|b| b.x.is_finite() && b.y.is_finite() && b.vx.is_finite() && b.vy.is_finite());
        if self.s.imp > 1 && self.balls.len() > 9 { self.balls.remove(0); } // a closed impossible shape has no gap: the oldest melts
        if self.s.imp == 0 && self.balls.len() > MAXBALLS && !self.walls[..self.n].iter().any(|e| e.broken) { self.break_wall(); }
        if self.s.imp == DRAWN {
            // over 12 notes a bar the oldest ball melts, at most one every quarter bar or so, and never the last
            self.rang *= (-FIXED / (240_000.0 / self.bpm)).exp();
            if self.rang > 12.0 && self.balls.len() > 1 { self.balls.remove(0); self.rang -= 3.0; }
        }
        // AUTO gravity: a whisper, just enough drift that a full tank feels a touch heavier, never a fall
        let g = self.goo.settle() * 0.09;
        let ts = self.ball_speed();
        let gy = g * 0.55;
        let drawing = self.drawn().cloned();
        let mut bi = self.balls.len();
        while bi > 0 {
            bi -= 1;
            let mut b = self.balls[bi];
            self.singer = bi;
            if b.warp {
                // in the other dimension: no physics until the far hole spits it out
                if !self.worm_on || now - b.wt0 >= b.wdur {
                    let force = !self.worm_on;
                    self.worm_exit(&mut b, force, now);
                }
                self.balls[bi] = b;
                continue;
            }
            b.vy += gy;
            if b.vy > ts * 1.6 { b.vy = ts * 1.6; }
            // substep so a fast ball can never leap past a wall: at most half a radius per micro-step
            let dist0 = (b.vx * b.vx + b.vy * b.vy).sqrt();
            let sub = ((dist0 / (BR * 0.5)).ceil() as usize).clamp(1, 8);
            let isub = 1.0 / sub as f64;
            let mut killed = false;
            if !self.planes.is_empty() {
                for _ in 0..sub {
                    let gone = if self.s.curved { self.hyp_solid_sub(&mut b, isub, ts, now) } else { self.solid_sub(&mut b, isub, ts, now) };
                    if gone { killed = true; break; }
                    if b.warp { break; }
                }
                if killed { self.balls.remove(bi); continue; }
                if b.warp { self.balls[bi] = b; continue; }
                self.worm_pull(&mut b, ts);
                b.vz = b.vz.clamp(-0.02, 0.02);
                if b.ln { self.sing_lean(&mut b, bi, now); }
                self.beat_lock(&mut b, now);
                let tsb = ts * b.tq;
                let sp = { let s = (b.vx * b.vx + b.vy * b.vy + (b.vz * BOXD).powi(2)).sqrt(); if s == 0.0 { 1.0 } else { s } };
                let k = (tsb / sp) * (1.0 - g) + g;
                b.vx *= k;
                b.vy *= k;
                b.vz *= k;
                let gd = self.goo.density(b.x, b.y, b.z);
                if gd > 0.3 {
                    if b.visc == 0.0 { b.visc = 0.68 + self.rand() * 0.16; }
                    let depth = ((gd - 0.3) / 0.6).min(1.0);
                    let drag = (1.0 - (1.0 - b.visc) * (0.8 + 1.3 * depth)).max(0.55);
                    b.vx *= drag;
                    b.vy *= drag;
                    b.vz *= drag;
                }
                self.balls[bi] = b;
                continue;
            }
            if self.s.curved && self.planes.is_empty() {
                for _ in 0..sub {
                    if self.hyp_sub(&mut b, isub, ts, now) { killed = true; break; }
                }
            } else {
            for _ in 0..sub {
                b.x += b.vx * isub;
                b.y += b.vy * isub;
                let mut hit_wall = false;
                if let Some(d) = &drawing { self.drawn_step(d, &mut b, ts, now); }
                for wi in 0..if drawing.is_some() { 0 } else { self.n } {
                    let e = self.walls[wi];
                    if e.broken && e.reform < 0.55 { continue; }
                    // a floating bar (an impossible shape's) is struck from either side
                    let (mut nx, mut ny) = (e.nx, e.ny);
                    let mut dist = (b.x - e.ax) * nx + (b.y - e.ay) * ny;
                    if e.two && dist < 0.0 { dist = -dist; nx = -nx; ny = -ny; }
                    if dist >= BR { continue; }
                    let (ex, ey) = (e.bx - e.ax, e.by - e.ay);
                    let l2 = { let l = ex * ex + ey * ey; if l == 0.0 { 1.0 } else { l } };
                    let t = ((b.x - e.ax) * ex + (b.y - e.ay) * ey) / l2;
                    if !(-0.05..=1.05).contains(&t) { continue; } // past a corner: corners stay open to escape
                    let vn = b.vx * nx + b.vy * ny;
                    if vn < 0.0 && self.worm_on {
                        // a wormhole on this wall: in it goes
                        if let Some(wi2) = self.worm_at(wi, b.x - CX - dist * nx, b.y - CY - dist * ny, (b.z - 0.5) * BOXD) {
                            let (vx, vy, vz) = (b.vx, b.vy, b.vz * BOXD);
                            self.worm_enter(&mut b, wi2, vx, vy, vz, now);
                            hit_wall = true;
                            break;
                        }
                    }
                    if vn < 0.0 {
                        hit_wall = true;
                        b.vx -= 2.0 * vn * nx;
                        b.vy -= 2.0 * vn * ny;
                        self.jitter(&mut b);
                        b.x += (BR - dist) * nx;
                        b.y += (BR - dist) * ny;
                        self.walls[wi].flash = 1.0;
                        if now - b.last_hit > 60.0 {
                            b.last_hit = now;
                            // a goo-slathered hit rings softer and rounder
                            let gd = self.goo.density(b.x, b.y, b.z);
                            let under = gd > 0.3;
                            let depth = if under { ((gd - 0.3) / 0.6).min(1.0) } else { 0.0 };
                            if under && b.visc == 0.0 { b.visc = 0.80 + self.rand() * 0.12; }
                            let goo = if under { ((0.35 + 0.65 * depth) * ((1.0 - b.visc) / 0.2)).min(1.0) } else { 0.0 };
                            let imp = (vn.abs() / if ts == 0.0 { 1.0 } else { ts }).min(1.0) * (1.0 - goo * 0.45);
                            self.trigger(e.cents, imp, goo, false, Some(wi), now);
                            self.goo.splash(b.x, b.y, b.z, nx, ny, &mut self.rng); // the note's drops join the pool
                        }
                    }
                }
                if self.s.imp > 0 {
                    self.imp_seam(&mut b);
                    if self.s.imp == 4 { self.pen_out(&mut b); }
                    // (a chart: nothing leaves; a ball pushed past a side without a seam is put back on it)
                    let bx = self.imp_box;
                    b.x = b.x.clamp(bx[0] + 1.0, bx[2] - 1.0);
                    b.y = b.y.clamp(bx[1] + 1.0, bx[3] - 1.0);
                }
                // a ball that truly left through an open gap and wandered off is gone
                if !hit_wall && !self.inside(b.x, b.y) && (b.x < -80.0 || b.x > W + 80.0 || b.y < -80.0 || b.y > H + 80.0) {
                    killed = true;
                    break;
                }
            }
            }
            if killed { self.balls.remove(bi); continue; }
            if b.warp { self.balls[bi] = b; continue; }
            if self.s.imp > 0 { b.z = 0.5; b.vz = 0.0; }
            // the third dimension: between the front and the back pane
            if b.vz != 0.0 {
                if g > 0.0 { let gv = self.gravity(); b.vx += gv[0] * gy; b.vz += gv[2] * gy / BOXD; } // the tilted box leans balls toward a pane
                b.vz = b.vz.clamp(-0.012, 0.012);
                if b.vz.abs() < 0.0015 { b.vz = if b.vz < 0.0 { -0.0015 } else { 0.0015 }; } // never parked against the glass
                b.z += b.vz * b.tq;
                if b.z < 0.0 { b.z = -b.z; b.vz = -b.vz; self.hit_pane(&mut b, false, now); }
                else if b.z > 1.0 { b.z = 2.0 - b.z; b.vz = -b.vz; self.hit_pane(&mut b, true, now); }
            }
            // steady tempo speed, give or take beat lock's little steer onto the grid
            self.worm_pull(&mut b, ts);
            if b.ln { self.sing_lean(&mut b, bi, now); }
            self.beat_lock(&mut b, now);
            let tsb = ts * b.tq;
            let sp = { let s = (b.vx * b.vx + b.vy * b.vy).sqrt(); if s == 0.0 { 1.0 } else { s } };
            let k = (tsb / sp) * (1.0 - g) + g;
            b.vx *= k;
            b.vy *= k;
            if g > 0.0 { b.vx *= 1.0 - g * 0.06; b.vy *= 1.0 - g * 0.015; } // they land and settle instead of skating
            // the goo is thick: a ball wading through it drags at its own rate, deeper = thicker, so a full tank
            // plays looser than an empty one
            let gd = self.goo.density(b.x, b.y, b.z);
            if gd > 0.3 {
                if b.visc == 0.0 { b.visc = 0.68 + self.rand() * 0.16; }
                let depth = ((gd - 0.3) / 0.6).min(1.0);
                let drag = (1.0 - (1.0 - b.visc) * (0.8 + 1.3 * depth)).max(0.55);
                b.vx *= drag;
                b.vy *= drag;
                if b.vz != 0.0 { b.vz *= drag; }
            }
            self.balls[bi] = b;
        }
    }

    /// The front and back panes: the back plays the chord's root, the front a chord tone an octave up.
    fn pane_note(&self, back: bool, k: u32) -> f64 {
        let rd = self.home_root_deg;
        if back { self.cents_for_degree(rd) } else { self.cents_for_degree(rd + if k % 2 == 1 { 2 } else { 4 }) + 1200.0 }
    }

    fn hit_pane(&mut self, b: &mut Ball, back: bool, now: f64) {
        if now - b.last_pane < 140.0 { return; }
        b.last_pane = now;
        if !self.inside(b.x, b.y) { return; }
        if !back { b.pane_n += 1; }
        let c = self.pane_note(back, b.pane_n);
        self.trigger(c, 0.35, 0.0, true, None, now);
        self.goo.splash(b.x, b.y, if back { 0.97 } else { 0.03 }, 0.0, -1.0, &mut self.rng);
    }

    /// Down, as the leaning box feels it (the web's `boxGravity` off the `viewTick` turn): [x, y, z per unit].
    fn gravity(&self) -> [f64; 3] {
        let (ux, uy) = (self.phi.cos(), self.phi.sin());
        let th = 0.3 + 0.34 * (0.5 - 0.5 * (self.phi * 0.5).cos()); // 16 bars to lean all the way in, 16 back
        let (c, s) = (th.cos(), th.sin());
        let k = 1.0 - c;
        [ux * uy * k, c + uy * uy * k, -ux * s]
    }

    /// The goo, for tests and the engine.
    pub fn goo(&self) -> &Goo { &self.goo }

    /// Knock a bouncing ball a little off its angle; its speed stays.
    /// A note leaves the wall it hit (the web's `offWall`): at least a third of its speed is off the wall after a bounce, so a
    /// turning wall does not catch a skimming note up again and again. `n` points out of the tank; the speed never changes.
    fn off_wall(b: &mut Ball, nx: f64, ny: f64, nz: f64) {
        let vz = b.vz * BOXD;
        let sp = b.vx.hypot(b.vy).hypot(vz);
        let vn = nx * b.vx + ny * b.vy + nz * vz;
        if sp < 1e-6 || vn <= -sp / 3.0 { return; }
        let (tx, ty, tz) = (b.vx - vn * nx, b.vy - vn * ny, vz - vn * nz);
        let tl = tx.hypot(ty).hypot(tz);
        let (k, q) = if tl > 1e-9 { (sp * 8f64.sqrt() / 3.0 / tl, sp / 3.0) } else { (0.0, sp) };
        b.vx = tx * k - nx * q;
        b.vy = ty * k - ny * q;
        b.vz = (tz * k - nz * q) / BOXD;
    }

    fn jitter(&mut self, b: &mut Ball) {
        b.ln = true; // every bounce comes through here
        if self.s.chaos <= 0.0 { return; }
        let sp = (b.vx * b.vx + b.vy * b.vy).sqrt();
        let a = b.vy.atan2(b.vx) + (self.rand() - 0.5) * self.s.chaos * 2.2;
        b.vx = a.cos() * sp;
        b.vy = a.sin() * sp;
    }

    fn vel_for_hit(&mut self) -> f64 {
        if self.s.vel_rand {
            let (lo, hi) = (self.s.vel_min as f64, self.s.vel_max as f64);
            (lo + self.rand() * (hi - lo)).round()
        } else { self.s.vel_fix as f64 }
    }

    /// The web's `trigger` for a ball: the level, and whether quantize holds the note for the next grid line.
    fn trigger(&mut self, cents: f64, imp: f64, goo: f64, pane: bool, wall: Option<usize>, now: f64) {
        let mut vel = (self.vel_for_hit() * (1.0 - goo * 0.3)).round();
        if pane { vel = (vel * 0.62).round().max(1.0); }
        let mut cents = cents;
        if self.sing.on {
            // its octave (not the Penrose stairs: a step there is every octave at once), then how loud: a bit more than half
            // is how well it fits the line, the rest is luck. A fixed velocity stays fixed.
            if self.s.imp != 4 { let r = [self.rand(), self.rand()]; cents = self.sing.octave(cents, now, self.s.octs, pane, r); }
            let (lo, hi) = (self.s.vel_min as f64, self.s.vel_max as f64);
            if self.s.vel_rand {
                let mut around = [(0.0, 0.0); MAXBALLS + 8];
                let mut k = 0;
                for (i, o) in self.balls.iter().enumerate() { if i != self.singer && !o.warp && o.st > now + FIXED && k < around.len() { around[k] = (o.st, o.sc); k += 1; } }
                let cost = self.sing.cost(cents, now, self.bpm, &around[..k]);
                let fit = 1.0 - (cost / 2.4).clamp(0.0, 1.0);
                let end = self.sing.breath(now, self.bpm);
                vel = ((lo + (0.04 + 0.45 * self.rand() + 0.55 * fit).min(1.0) * (hi - lo)) * (1.0 - goo * 0.3) * if pane { 0.62 } else { 1.0 }
                    * if end && fit < 0.7 { 0.75 } else { 1.0 }).round().max(1.0);
            }
            self.sing.heard(cents, now, self.bpm, !self.s.vel_rand || vel >= lo + 0.42 * (hi - lo));
        }
        let ti = self.tick_interval(self.tick_count);
        let (prev, next) = (self.last_tick, self.last_tick + ti);
        let held = self.s.quantize && goo == 0.0 && now - prev > QLATE && next - now <= QWAIT;
        let sound = if held { next } else { now };
        let near = |t: f64| (t - prev).abs().min((next - t).abs());
        if self.hits.len() < MAX_HITS {
            self.hits.push(Hit { cents, vel: vel.clamp(1.0, 127.0) as u8, imp, goo, pane, wall, at_ms: now, sound_ms: sound,
                grid_ms: near(sound), hit_grid_ms: near(now) });
        }
    }

    /// The curved tanks keep time too (the web's hypHitTicks): the ball flies P cosh s + V sinh s, so its distance to a wall
    /// is a cosh s + b sinh s, and it touches where a quadratic in e^s says. The walls turn with the shape: three rounds.
    fn hyp_hit_ticks(&self, b: &Ball) -> (f64, f64) {
        let (rb, solid) = (HYP_RD, !self.planes.is_empty());
        let u = [(b.x - CX) / rb, (b.y - CY) / rb, if solid { (b.z - 0.5) * BOXD / rb } else { 0.0 }];
        let vz = if solid { b.vz * BOXD } else { 0.0 };
        let r2 = u[0] * u[0] + u[1] * u[1] + u[2] * u[2];
        let sp = b.vx.hypot(b.vy).hypot(vz);
        if !(r2 < 0.99) || sp < 1e-6 { return (f64::INFINITY, 0.0); }
        let d = 1.0 - r2;
        let w = [b.vx / sp, b.vy / sp, vz / sp];
        let uw = u[0] * w[0] + u[1] * w[1] + u[2] * w[2];
        let p = [(1.0 + r2) / d, 2.0 * u[0] / d, 2.0 * u[1] / d, 2.0 * u[2] / d];
        let v = [2.0 * uw / d, w[0] + 2.0 * u[0] * uw / d, w[1] + 2.0 * u[1] * uw / d, w[2] + 2.0 * u[2] * uw / d];
        let (ds, sr) = (2.0 * sp / rb, (2.0 * BR / rb).sinh());
        let (mut best, mut note) = (f64::INFINITY, 0.0);
        if !solid && b.vz != 0.0 {
            let t = if b.vz < 0.0 { b.z / (-b.vz * b.tq) } else { (1.0 - b.z) / (b.vz * b.tq) }; // the panes
            if t >= 0.0 { best = t; note = self.pane_note(b.vz > 0.0, b.pane_n + 1); }
        }
        let mut wall = |n: [f64; 4], cents: f64| {
            let mut t = 0.0f64;
            for _ in 0..3 {
                let (s, c) = (self.rot_v * t).sin_cos();
                let m = [n[0], n[1] * c - n[2] * s, n[1] * s + n[2] * c, n[3]]; // pointing in
                let (a, bb) = (mdot4(p, m), mdot4(v, m));
                let q = sr * sr - a * a + bb * bb;
                if a <= sr || q < 0.0 { return; }
                let (e, rt) = (a + bb, q.sqrt());
                let z = if e.abs() < 1e-9 { (a - bb) / (2.0 * sr) } else {
                    let g = |z: f64| if z > 1.0 { z } else { f64::INFINITY };
                    g((sr - rt) / e).min(g((sr + rt) / e))
                };
                if !z.is_finite() || z <= 0.0 { return; }
                t = z.ln() / ds;
            }
            if t >= 0.0 && t < best { best = t; note = cents; }
        };
        if solid {
            let (c, s) = (self.rot.cos(), self.rot.sin());
            for (k, pl) in self.planes.iter().enumerate() {
                if self.face_open(k) { continue; }
                let q = pl.d / hkr();
                let l = (1.0 - q * q).max(1e-12).sqrt();
                wall([-q / l, -(pl.n[0] * c - pl.n[1] * s) / l, -(pl.n[0] * s + pl.n[1] * c) / l, -pl.n[2] / l], self.cents_for_degree(self.face_deg[k]));
            }
        } else {
            for e in &self.walls[..self.n] {
                if e.broken && e.reform < 0.55 { continue; }
                wall([e.hn[0], e.hn[1], e.hn[2], 0.0], e.cents);
            }
        }
        (best, note)
    }

    /// Ticks until a ball on an impossible shape next rings a wall, across one seam at most (the web's impHitTicks).
    fn imp_hit_ticks(&self, b: &Ball) -> (f64, f64) {
        let (mut q, mut acc) = (*b, 0.0);
        for _ in 0..2 {
            let (mut best, mut st, mut sm, mut note) = (f64::INFINITY, f64::INFINITY, None, 0.0);
            for e in &self.walls[..self.n] {
                if e.broken && e.reform < 0.55 { continue; }
                let d = (q.x - e.ax) * e.nx + (q.y - e.ay) * e.ny;
                let sd = if e.two && d < 0.0 { -1.0 } else { 1.0 };
                let (dn, vs) = (d * sd, (q.vx * e.nx + q.vy * e.ny) * sd);
                if vs >= -1e-6 || dn < BR { continue; }
                let t = (dn - BR) / -vs;
                if t >= best { continue; }
                let (ex, ey) = (e.bx - e.ax, e.by - e.ay);
                let u = ((q.x + q.vx * t - e.ax) * ex + (q.y + q.vy * t - e.ay) * ey) / (ex * ex + ey * ey).max(1e-9);
                if (-0.05..=1.05).contains(&u) { best = t; note = e.cents; }
            }
            for s in &self.seams[..self.nseams] {
                let vn = q.vx * s.nx + q.vy * s.ny;
                if vn >= -1e-6 { continue; }
                let t = ((q.x - s.ax) * s.nx + (q.y - s.ay) * s.ny) / -vn;
                if t >= 0.0 && t < st { st = t; sm = Some(*s); }
            }
            if best <= st { return (acc + best, note); }
            let Some(s) = sm else { return (f64::INFINITY, 0.0) };
            q.x += q.vx * st - s.nx * 0.01; // just across, as the ball will go
            q.y += q.vy * st - s.ny * 0.01;
            if !self.imp_seam(&mut q) { return (f64::INFINITY, 0.0); }
            acc += st;
        }
        (f64::INFINITY, 0.0)
    }

    /// Ticks until this ball next makes a note (a wall or a pane), flying straight at its current speed. A spinning
    /// shape turns its walls into the ball's path, so then the flight is walked forward in the shape's turning frame.
    /// ...and the note it makes, in cents.
    fn hit_ticks(&self, b: &Ball) -> (f64, f64) {
        let (mut best, mut note) = (f64::INFINITY, 0.0);
        if self.s.imp > 0 { return self.imp_hit_ticks(b); }
        if self.s.curved { return self.hyp_hit_ticks(b); }
        if !self.planes.is_empty() {
            // straight flight to the first face (the web's hitTicks for a solid, the shape still)
            let (c, s) = (self.rot.cos(), self.rot.sin());
            let (x, y, z) = (b.x - CX, b.y - CY, (b.z - 0.5) * BOXD);
            let (vx, vy, vz) = (b.vx, b.vy, b.vz * BOXD);
            for (k, p) in self.planes.iter().enumerate() {
                if self.face_open(k) { continue; }
                let (nx, ny, nz) = (p.n[0] * c - p.n[1] * s, p.n[0] * s + p.n[1] * c, p.n[2]);
                let vn = nx * vx + ny * vy + nz * vz;
                if vn <= 1e-6 { continue; }
                let t = (p.d - BR - (nx * x + ny * y + nz * z)) / vn;
                if t >= 0.0 && t < best { best = t; note = self.cents_for_degree(self.face_deg[k]); }
            }
            return (best / b.tq.max(0.1), note);
        }
        if b.vz != 0.0 {
            let t = if b.vz < 0.0 { b.z / (-b.vz * b.tq) } else { (1.0 - b.z) / (b.vz * b.tq) };
            if t >= 0.0 { best = t; note = self.pane_note(b.vz > 0.0, b.pane_n + 1); }
        }
        let (x0, y0) = (b.x - CX, b.y - CY);
        let mut q = [[0f64; 3]; MAX_WALLS];
        let mut cs = [0f64; MAX_WALLS];
        let mut m = 0;
        for e in &self.walls[..self.n] {
            if e.broken && e.reform < 0.55 { continue; }
            q[m] = [-e.nx, -e.ny, -((e.ax - CX) * e.nx + (e.ay - CY) * e.ny) - BR];
            cs[m] = e.cents;
            m += 1;
        }
        let w = self.rot_v;
        if w.abs() < 1e-6 {
            for (k, qq) in q[..m].iter().enumerate() {
                let vn = qq[0] * b.vx + qq[1] * b.vy;
                if vn <= 1e-6 { continue; }
                let t = (qq[2] - (qq[0] * x0 + qq[1] * y0)) / vn;
                if t >= 0.0 && t < best { best = t; note = cs[k]; }
            }
            return (best, note);
        }
        let room = |t: f64, k: usize| {
            let (x, y) = (x0 + b.vx * t, y0 + b.vy * t);
            let a = -w * t;
            let (ca, sa) = (a.cos(), a.sin());
            q[k][2] - (q[k][0] * (x * ca - y * sa) + q[k][1] * (x * sa + y * ca))
        };
        let mut prev = [0f64; MAX_WALLS];
        for k in 0..m { prev[k] = room(0.0, k); }
        const DT: f64 = 4.0;
        let mut t = DT;
        while t <= best.min(320.0) {
            for k in 0..m {
                let r = room(t, k);
                if prev[k] > 0.0 && r <= 0.0 { let hit = t - DT * r / (r - prev[k]); if hit < best { best = hit; note = cs[k]; } }
                prev[k] = r;
            }
            t += DT;
        }
        (best, note)
    }

    /// THE TANK SINGS (the web's `singLean`): in the tick after a bounce, turn the ball by at most `sing::LEAN` toward the
    /// wall in reach whose note sits best in the line, given what the other balls are about to ring.
    fn sing_lean(&mut self, b: &mut Ball, me: usize, now: f64) {
        b.ln = false;
        b.st = 0.0;
        let (n0, c0) = self.hit_ticks(b);
        if n0 < 1e5 { b.st = now + n0 * FIXED; b.sc = c0; }
        if !self.sing.on { return; }
        let mut around = [(0.0, 0.0); MAXBALLS + 8];
        let mut k = 0;
        for (i, o) in self.balls.iter().enumerate() {
            if i != me && !o.warp && o.st > now && k < around.len() { around[k] = (o.st, o.sc); k += 1; }
        }
        let luck = if self.balls.len() < 3 { 0.55 } else if self.balls.len() < 5 { 0.35 } else { 0.2 };
        let (vx, vy) = (b.vx, b.vy);
        let (mut bv, mut ba, mut bs) = (f64::INFINITY, 0.0, (b.st, b.sc));
        for a in sing::ANGLES {
            let (s, c) = (a * sing::LEAN).sin_cos();
            b.vx = vx * c - vy * s;
            b.vy = vx * s + vy * c;
            let (n, note) = if a == 0.0 { (n0, c0) } else { self.hit_ticks(b) };
            if !(n < 1e5) || n < 6.0 { continue; } // under 6 ticks: a corner, not a flight
            let t = now + n * FIXED;
            let v = self.sing.cost(note, t, self.bpm, &around[..k]) + a.abs() * 0.15 + self.rand() * luck;
            if v < bv { bv = v; ba = a * sing::LEAN; bs = (t, note); }
        }
        let (s, c) = f64::sin_cos(ba);
        b.vx = vx * c - vy * s;
        b.vy = vx * s + vy * c;
        (b.st, b.sc) = bs;
        self.sing.leans += 1;
        self.sing.widest = self.sing.widest.max(ba.abs());
    }

    /// BEAT LOCK: steer a ball's speed a little (never more than about a fifth) so its next note lands on a grid line.
    fn beat_lock(&self, b: &mut Ball, now: f64) {
        let goo_here = self.goo.density(b.x, b.y, b.z); // a ball in the goo is not steered
        if !self.s.quantize || !self.playing || goo_here > 0.3 {
            b.tq += (1.0 - b.tq) * 0.2;
            b.tg = 0.0;
            return;
        }
        b.bl += 1;
        if b.bl % 2 == 1 { return; } // every other tick is plenty
        let tq = b.tq;
        let n = self.hit_ticks(b).0;
        if !(n < 1e5) { b.tq = tq + (1.0 - tq) * 0.2; b.tg = 0.0; return; }
        if n < 4.0 { return; } // too close to steer smoothly: hold course
        let left = n * FIXED;
        let t_hit = now + left;
        let count = (2.0 + ((left * 1.4) / self.tick_interval(self.tick_count).max(30.0)).ceil()).min(400.0) as usize;
        let want = |g: f64| tq * left / (g - now).max(1.0);
        let mut tg = if b.tg != 0.0 && b.tg > now + FIXED * 3.0 && (want(b.tg) - 1.0).abs() < 0.22 { b.tg } else { 0.0 };
        if tg == 0.0 {
            let mut bd = 1e9;
            let (mut g, mut c) = (self.last_tick, self.tick_count);
            for _ in 0..count {
                g += self.tick_interval(c);
                c += 1;
                if g <= now + FIXED * 2.0 { continue; }
                let w = want(g);
                let d = w.ln().abs();
                if (w - 1.0).abs() < 0.22 && d < bd { bd = d; tg = g; }
                if g > t_hit + left { break; }
            }
        }
        if tg == 0.0 { b.tq = tq + (1.0 - tq) * 0.2; return; }
        b.tg = tg;
        b.tq = tq + (want(tg).clamp(0.8, 1.22) - tq) * 0.35;
    }
}

/// The scale degree (0..len-1) nearest to a pitch, ignoring the octave (the web's `degOf`).
fn deg_of(scale: &Scale, cents: f64) -> i32 {
    let rem = (cents.round() as i64).rem_euclid(1200) as f64;
    let (mut idx, mut bd) = (0, 1e9);
    for (i, &c) in scale.cents.iter().enumerate() {
        let d = (c as f64 - rem).abs().min(1200.0 - (c as f64 - rem).abs());
        if d < bd { bd = d; idx = i as i32; }
    }
    idx
}
