//! The goo in 3D: a lava lamp inside the prism (ADR 0007: the real goo, not a stand-in; ADR 0008: the 3D one).
//! Ported from the web app's `splash`, `fillPhysics`, `gooStep3D`, `lavaTick`, `gooContain3D`, `gooWake`,
//! `relax3D` and `buildGooHash`/`gooAt3`, number for number.
//!
//! Every wall hit splashes five drops. The ones the music clock allows join the goo (a shape may hold b/66 of a full
//! tank by bar b, so it fills in about 64 bars whatever the hit rate); the rest fly and fade. Pooled drops gather
//! into one soft heart that drifts round the middle and is squeezed on every beat. A ball pushes the goo aside, and
//! the goo slows the ball and softens its notes: [`Goo::density`] is what the balls feel.
//!
//! Left out because nothing hears them: colour (hues, ripples), the drawn position between ticks, the 2D goo
//! (ADR 0008), the burst (step 2b: a full tank stays full). The web's three hearts are one heart since it stopped
//! budding new ones, so only heart 0 is kept (the other two were computed and never used).
//! Nothing allocates after [`Goo::new`].
//!
//! THE SLIME AND THE SOUND ARE ONE THING (Flah 2026-12-22; the web's THE SLIME POURS OUT OF AN OPEN WALL): an open wall lets a
//! share of the goo pour out ([`Gap`]), a burst lets all of it go ([`Goo::burst`]), and [`Goo::fill`] follows both, so the
//! engine's low-pass, echo, room and envelopes do too. A solid holds its goo by its own faces ([`Goo::set_planes`]), and an
//! impossible shape has the web's flat goo on its chart ([`Goo::flat`]).
//!
//! SPREAD OUT (2026-12-17, Flah: "make sure they arent gonna be laggy or slow"): a full goo's tick took 1.2 ms (worst
//! 4.4), 0.94 of it in [`Goo::relax`], all inside one audio block: at a 128-sample buffer (2.7 ms) that is a dropout.
//! Nothing reads the goo's after-move work (relax x2, contain, the density grid) before the next tick's balls, so a
//! deferred goo ([`Goo::set_deferred`]) does the moves and every random draw on its tick, keeps a copy of the walls,
//! and leaves the rest to [`Goo::work`] in the audio blocks before the next tick; [`Goo::finish`] does whatever is
//! left when that tick comes. The same operations in the same order on the same numbers: bit for bit the old goo.

use super::{Ball, Wall, BOXD, BR, CX, CY, MAX_WALLS, R};
use super::drawn::Drawing;
use crate::Rng;
use std::sync::Arc;

/// A drop's full radius.
pub const PR: f64 = 8.0;
/// The goo's gravity (the web's `GRAV`, straight down the tank: no phone to tilt).
const GRAV: f64 = 0.17;
/// The goo keeps this far inside the glass (px).
const GOO_IN: f64 = 10.0;
/// How much of the tank a full goo takes up.
const GOO_SHARE: f64 = 0.065;
/// The density grid's cell (px).
pub const GOOC: f64 = 24.0;
/// The shape's song: bars to fill.
const FILL_BARS: f64 = 66.0;
/// The neighbour grid's cell: two drop radii.
const CELL: f64 = 2.0 * PR;

/// The 13 neighbour cells "after" a cell: each pair of drops is met once.
const HALF_SHELL: [[i32; 3]; 13] = {
    let mut o = [[0i32; 3]; 13];
    let mut n = 0;
    let mut dz = -1;
    while dz <= 1 {
        let mut dy = -1;
        while dy <= 1 {
            let mut dx = -1;
            while dx <= 1 {
                if dz > 0 || (dz == 0 && (dy > 0 || (dy == 0 && dx > 0))) { o[n] = [dx, dy, dz]; n += 1; }
                dx += 1;
            }
            dy += 1;
        }
        dz += 1;
    }
    o
};

#[derive(Debug, Clone, Copy, Default)]
pub struct Drop {
    pub x: f64, pub y: f64,
    /// Depth, 0 = front pane, 1 = back pane.
    pub z: f64,
    pub vx: f64, pub vy: f64, pub vz: f64,
    pub r: f64,
    age: u32,
    /// Part of the goo (otherwise still flying as spray).
    pub pooled: bool,
    /// Spray past the music clock's allowance: it flies and is gone.
    pub fade: bool,
    /// 0 in the tank, 1 on its way to an open wall, 2 out of it and falling.
    pub out: u8,
}

/// An open wall (or a solid's open face): its middle and its outward normal, px from the tank's middle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gap { pub key: i32, pub c: [f64; 3], pub n: [f64; 3] }

/// An open wall lets this share of the slime go, over this many seconds (the web's SPILL).
const SPILL_SHARE: f64 = 0.3;
/// Past this many bars it holds tight: the last stretch builds to the burst.
const SPILL_UNTIL: f64 = 50.0;
const SPILL_SECS: f64 = 2.6;
/// The flat goo of an impossible shape reads this much thicker (a sheet one drop deep fills a fifth of the grid's cells).
const FLAT_DENS: f64 = 4.5;

/// A flat grid over the tank, its dimensions fixed by the tank's size.
#[derive(Debug, Clone, Copy)]
struct Grid { nx: usize, nz: usize, ox: f64, oy: f64, oz: f64, cell: f64 }

impl Grid {
    fn new(cell: f64) -> Grid {
        let span = 2.0 * R * 1.3 + 4.0 * cell;
        let nx = (span / cell).ceil() as usize + 2;
        let nz = ((BOXD + 4.0 * cell) / cell).ceil() as usize + 2;
        Grid { nx, nz, ox: CX - span / 2.0, oy: CY - span / 2.0, oz: -BOXD / 2.0 - 2.0 * cell, cell }
    }
    fn len(&self) -> usize { self.nx * self.nx * self.nz }
    /// The cell a point falls in, clamped to the grid.
    fn cell_of(&self, x: f64, y: f64, z: f64) -> [usize; 3] {
        let c = |v: f64, o: f64, n: usize| { let a = ((v - o) / self.cell).floor(); if a < 0.0 { 0 } else if a >= n as f64 { n - 1 } else { a as usize } };
        [c(x, self.ox, self.nx), c(y, self.oy, self.nx), c((z - 0.5) * BOXD, self.oz, self.nz)]
    }
    fn key(&self, a: usize, b: usize, c: usize) -> usize { (c * self.nx + b) * self.nx + a }
}

pub struct Goo {
    drops: Vec<Drop>,
    /// The drop budget for this shape (the web's `partCap`).
    cap: usize,
    /// How far the heart may wander from the middle on each axis (`gooRoom`).
    room: [f64; 3],
    /// The shape's song clock, in beats (`fillBeats`).
    fill_beats: f64,
    /// Pooled drops over 92% of the budget, read every 10 ticks (the web reads it in the draw, `measureFill`).
    measured_fill: f64,
    ticks: u64,
    // the lava lamp (`LAVA`): the beat it last squeezed on, the squeeze's axis and strength, the heart's centre
    lava_beat: Option<i64>,
    axis: [f64; 3],
    kick: f64,
    heart: [f64; 3],
    core: f64,
    // the neighbour grid, a linked list per cell (`_RG`)
    rg: Grid,
    head: Vec<i32>,
    next: Vec<i32>,
    cells: Vec<[usize; 3]>,
    // the density grid (`_GD`): pooled drop volume per cell
    gd: Grid,
    dens: Vec<f64>,
    dens_n: usize,
    // the work after the moves, when it is spread over the audio blocks (see the top)
    deferred: bool,
    stage: Stage,
    wl: [Wall; MAX_WALLS],
    wn: usize,
    /// How long the shape has really lived, in beats: `fill_beats` falls back when slime is lost and catches up to this.
    song_beats: f64,
    /// A solid's faces as they stand (outward normal, distance): the goo is held by them instead of the slice's walls.
    planes: Vec<([f64; 3], f64)>,
    /// An impossible shape's chart: its box, and half the stairwell (0: none).
    chart: Option<([f64; 4], f64)>,
    /// A drawing's walls hold it instead of the chart's box, and the young blob hangs in its roomiest place.
    skin: Option<Arc<Drawing>>,
    gap: i32,
    spill_left: usize,
    spill_rate: f64,
    spill_acc: f64,
    gap_at: Option<Gap>,
    /// The burst: how full it was, with how many drops.
    pouring: Option<(f64, usize)>,
}

/// Where the after-move work is: binning for relax pass p, its pairs from drop i, the walls from drop i, done.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage { Idle, Bin(u8), Pairs(u8, usize), Contain(usize) }

impl Goo {
    /// An empty tank. `area` is the shape's area (px^2), `room` the shortest way from the middle to a wall.
    pub fn new(area: f64, room: f64) -> Goo { Goo::sized(area * BOXD, [room, room, BOXD / 2.0], f64::INFINITY) }
    /// A solid's: its volume, and the shortest way from its middle to a face. A pointed one has much of its inside in
    /// corners a blob never reaches, so the round room in its middle counts too (the web's `partCap`).
    pub fn solid(vol: f64, room: f64) -> Goo {
        let ru = (room - GOO_IN - PR).max(20.0);
        Goo::sized(vol, [room; 3], 0.25 * 4.18879 * ru * ru * ru / 3300.0)
    }
    /// An impossible shape's: a flat sheet on its chart (box x0 y0 x1 y1, half the stairwell's side or 0).
    pub fn flat(b: [f64; 4], hole: f64) -> Goo {
        let area = (b[2] - b[0]) * (b[3] - b[1]) - 4.0 * hole * hole;
        let mut g = Goo::sized(f64::INFINITY, [40.0; 3], area / 260.0);
        g.chart = Some((b, hole));
        g
    }
    /// A drawing's: the same flat sheet, inside its own outline.
    pub fn drawn(b: [f64; 4], d: Arc<Drawing>) -> Goo {
        let mut g = Goo::sized(f64::INFINITY, [40.0; 3], d.area / 260.0);
        g.chart = Some((b, 0.0));
        g.skin = Some(d);
        g
    }
    fn sized(vol: f64, room: [f64; 3], most: f64) -> Goo {
        // THE 3D TANK HOLDS GOO BY VOLUME: a prism's inside is its area times its depth (`tankVolume`, `partCap`)
        let cap = (1600.0f64).min(vol * GOO_SHARE / 3300.0).min(most).floor().max(8.0) as usize;
        let max = cap * 2 + 16; // the allowance caps the goo at `cap`; spray tops out near 1.15 x cap
        let (rg, gd) = (Grid::new(CELL), Grid::new(GOOC));
        Goo { drops: Vec::with_capacity(max), cap, room, fill_beats: 0.0, measured_fill: 0.0, ticks: 0,
            lava_beat: None, axis: [1.0, 0.0, 0.0], kick: 0.0, heart: [0.0; 3], core: 0.0,
            rg, head: vec![-1; rg.len()], next: vec![-1; max], cells: vec![[0; 3]; max],
            gd, dens: vec![0.0; gd.len()], dens_n: 0, deferred: false, stage: Stage::Idle, wl: [Wall::default(); MAX_WALLS], wn: 0,
            song_beats: 0.0, planes: Vec::with_capacity(128), chart: None, skin: None, gap: -1, spill_left: 0, spill_rate: 0.0, spill_acc: 0.0, gap_at: None, pouring: None }
    }

    /// A solid's faces as they stand now (outward normal, distance from the middle).
    pub fn set_planes(&mut self, p: impl Iterator<Item = ([f64; 3], f64)>) {
        self.finish(); // (the last tick's walls pass read the old ones)
        self.planes.clear();
        self.planes.extend(p.take(128));
    }
    /// THE BURST: nothing holds it any more, it heaves out and falls; the level is the share still in the wreckage.
    pub fn burst(&mut self, rng: &mut Rng) {
        self.finish();
        self.pouring = Some((self.measured_fill, self.drops.len().max(1)));
        for p in self.drops.iter_mut() {
            let (dx, dy) = ((p.x - CX) / R, (p.y - CY) / R);
            let s = 0.9 * dx.hypot(dy).min(1.2) + rng.next_f32() as f64 * 0.25;
            p.out = 2;
            p.age = 0;
            p.vx += dx * s * 1.4 + (rng.next_f32() as f64 - 0.5) * 0.3;
            p.vy += dy * s * 1.4 - 0.6 + (rng.next_f32() as f64 - 0.5) * 0.3;
        }
    }
    pub fn drops(&self) -> &[Drop] { &self.drops }
    pub fn cap(&self) -> usize { self.cap }

    /// How full the tank reads, 0..1 (pooled drops over 92% of the budget).
    pub fn fill(&self) -> f64 { self.measured_fill }

    /// 0 = young goo floats weightless, 1 (half full or more) = heavy enough to settle (`settleAmt`).
    pub fn settle(&self) -> f64 { ((self.measured_fill - 0.22) / 0.28).clamp(0.0, 1.0) }

    /// Five drops off a wall hit, thrown back into the tank along the wall's normal and fanned along it. Only as many
    /// join the goo as the music clock allows; the rest are spray that fades.
    pub fn splash(&mut self, x: f64, y: f64, z: f64, inx: f64, iny: f64, rng: &mut Rng) {
        if self.pouring.is_some() { return; } // no new fill while it is broken open
        let z = if self.chart.is_some() { 0.5 } else { z };
        let feed = self.drops.iter().filter(|p| !p.fade && p.out < 2).count();
        let allowance = (self.fill_beats / 4.0 / (FILL_BARS * 1.13)).min(1.0) * self.cap as f64;
        let keep = (allowance - feed as f64).floor().clamp(0.0, 5.0) as usize;
        let mut rand = || rng.next_f32() as f64;
        for i in 0..5 {
            if i >= keep && self.drops.len() as f64 >= self.cap as f64 * 1.15 { break; } // spray that only fades is capped too
            if self.drops.len() == self.drops.capacity() { break; }
            let sp = 1.4 + rand() * 2.6;
            let (tx, ty) = (-iny, inx);
            let tang = (rand() - 0.5) * 3.6;
            let px = x + (rand() - 0.5) * 8.0;
            let py = y + (rand() - 0.5) * 8.0;
            self.drops.push(Drop { x: px, y: py, z, vx: inx * sp + tx * tang, vy: iny * sp + ty * tang, vz: 0.0, r: 2.0, age: 0,
                pooled: false, fade: i >= keep, out: 0 });
        }
    }

    /// How thick the goo is round a point, 0..1 (`gooAt3`): packed drops read about 1, a heart's skin about 0.5.
    /// Depth counts: a ball in front of the goo is not in it.
    pub fn density(&self, x: f64, y: f64, z: f64) -> f64 {
        if self.dens_n == 0 { return 0.0; }
        let g = &self.gd;
        let cx = ((x - g.ox) / GOOC).floor() as i64;
        let cy = ((y - g.oy) / GOOC).floor() as i64;
        let cz = (((z - 0.5) * BOXD - g.oz) / GOOC).floor() as i64;
        let mut s = 0.0;
        for i in -1..=1 {
            for j in -1..=1 {
                for k in -1..=1 {
                    let (a, b, c) = (cx + i, cy + j, cz + k);
                    if a < 0 || b < 0 || c < 0 || a >= g.nx as i64 || b >= g.nx as i64 || c >= g.nz as i64 { continue; }
                    s += self.dens[g.key(a as usize, b as usize, c as usize)];
                }
            }
        }
        (s * 4.18879 / (27.0 * GOOC * GOOC * GOOC) * 1.9 * if self.chart.is_some() { FLAT_DENS } else { 1.0 }).min(1.0)
    }

    /// One physics tick (`fillPhysics` for the 3D tank). `balls_in` says whether any ball is flying (the song clock
    /// runs while there is goo or a ball, and starts again from an empty tank).
    pub fn step(&mut self, now_ms: f64, bpm: f64, walls: &[Wall], balls: &[Ball], gap: Option<Gap>, rng: &mut Rng) {
        self.finish();
        if self.pouring.is_some() { self.pour(); return; }
        if !self.drops.is_empty() || !balls.is_empty() {
            let db = bpm / 3600.0;
            self.song_beats += db;
            self.fill_beats += db * (1.0 + ((self.song_beats - self.fill_beats) / 8.0).clamp(0.0, 3.0)); // catching up after a spill
        } else { self.song_beats = 0.0; self.fill_beats = 0.0; }
        self.spill_tick(gap);
        self.drops.retain(|p| !(p.fade && p.age > 34)); // spray that only splashed has flown: gone (in place, no allocation)
        self.step3d(now_ms, bpm, walls, balls, rng);
        self.ticks += 1;
        self.measure(); // every tick: the sound follows it (every 10th was a staircase)
        self.wn = walls.len().min(MAX_WALLS);
        self.wl[..self.wn].copy_from_slice(&walls[..self.wn]);
        self.stage = Stage::Bin(0);
        if !self.deferred { self.finish(); }
    }

    /// Which drops go, while a wall is open: the ones nearest the gap, a share of the goo and no more. Healed, whatever has
    /// not left goes home.
    fn spill_tick(&mut self, gap: Option<Gap>) {
        self.gap_at = gap;
        let Some(g) = gap else {
            if self.gap >= 0 { for p in self.drops.iter_mut() { if p.out == 1 { p.out = 0; } } }
            self.gap = -1;
            self.spill_left = 0;
            return;
        };
        if g.key != self.gap {
            let n = self.drops.iter().filter(|p| p.pooled).count();
            self.gap = g.key;
            self.spill_left = if n > 12 && self.song_beats < SPILL_UNTIL * 4.0 { (n as f64 * SPILL_SHARE) as usize } else { 0 };
            self.spill_rate = self.spill_left as f64 / (SPILL_SECS * 60.0);
            self.spill_acc = 0.0;
        }
        if self.spill_left == 0 { return; }
        self.spill_acc += self.spill_rate;
        while self.spill_acc >= 1.0 && self.spill_left > 0 {
            self.spill_acc -= 1.0;
            self.spill_left -= 1;
            let (mut best, mut bd) = (usize::MAX, f64::INFINITY);
            for (i, p) in self.drops.iter().enumerate() {
                if !p.pooled || p.out != 0 { continue; }
                let (dx, dy, dz) = (p.x - CX - g.c[0], p.y - CY - g.c[1], (p.z - 0.5) * BOXD - g.c[2]);
                let d = dx * dx + dy * dy + dz * dz;
                if d < bd { bd = d; best = i; }
            }
            if best != usize::MAX { self.drops[best].out = 1; }
        }
    }

    /// A burst's tick: every drop falls, the neighbours' pushes keep it one liquid; gone once it is off the picture.
    fn pour(&mut self) {
        for p in self.drops.iter_mut() {
            p.age += 1;
            p.vy += GRAV;
            p.vx *= 0.99; p.vy *= 0.99; p.vz *= 0.96;
            p.x += p.vx; p.y += p.vy; p.z += p.vz / BOXD;
        }
        self.drops.retain(|p| p.y < CY + R * 2.2 && p.age < 600);
        if let Some((lvl, n)) = self.pouring {
            let k = self.drops.iter().filter(|p| (p.x - CX).hypot(p.y - CY) < R * 1.05).count();
            self.measured_fill = lvl * k as f64 / n as f64;
        }
        self.dens.fill(0.0);
        self.dens_n = 0;
        self.stage = Stage::Bin(1); // (one relax pass: loose, falling)
        if !self.deferred { self.finish(); }
    }

    /// Spread the work after the moves over the audio blocks (the plugin), or do it all on the tick (the default).
    pub fn set_deferred(&mut self, on: bool) {
        self.deferred = on;
        if !on { self.finish(); }
    }

    /// How much after-move work is left, in drops (each relax pass and the walls count every drop once).
    pub fn pending(&self) -> usize {
        let n = self.drops.len();
        match self.stage {
            Stage::Idle => 0,
            Stage::Bin(p) => (2 - p as usize) * n + n,
            Stage::Pairs(p, i) => (1 - p as usize) * n + (n - i.min(n)) + n,
            Stage::Contain(i) => n - i.min(n) + 1,
        }
    }

    /// Do up to `budget` drops of the after-move work (see the top), in order.
    pub fn work(&mut self, mut budget: usize) {
        while budget > 0 {
            match self.stage {
                Stage::Idle => return,
                Stage::Bin(p) => { self.bin(); self.stage = Stage::Pairs(p, 0); }
                Stage::Pairs(p, i) => {
                    let n = self.drops.len();
                    let e = i.saturating_add(budget).min(n);
                    for k in i..e { self.pairs_of(k); }
                    budget -= e - i;
                    self.stage = if e < n { Stage::Pairs(p, e) } else if p == 0 { Stage::Bin(1) } else { Stage::Contain(0) };
                }
                Stage::Contain(i) => {
                    let n = self.drops.len();
                    let e = i.saturating_add(budget).min(n);
                    if self.pouring.is_none() {
                        let (wl, pl, ch, sk) = (&self.wl[..self.wn], &self.planes[..], self.chart, self.skin.as_deref());
                        for p in self.drops[i..e].iter_mut() { if p.out == 0 { hold(p, wl, pl, ch, sk); } }
                    }
                    budget -= e - i;
                    if e < n { self.stage = Stage::Contain(e); continue; }
                    self.build_density();
                    self.stage = Stage::Idle;
                    return;
                }
            }
        }
    }

    /// Whatever after-move work is left, now (the next tick's balls read the density grid).
    pub fn finish(&mut self) {
        if self.stage != Stage::Idle { self.work(usize::MAX); }
    }

    /// The fill: pooled drops over 92% of the budget (a volume is full when the drops are all in).
    fn measure(&mut self) {
        let k = self.drops.iter().filter(|p| p.pooled).count();
        self.measured_fill = (k as f64 / (self.cap as f64 * 0.92).max(1.0)).min(1.0);
    }

    /// The lava lamp (`lavaTick`): on every new beat the heart is squeezed along a fresh axis, harder on the downbeat
    /// and the fuller the tank; the heart's centre wanders on its own slow cycle.
    fn lava(&mut self, beats: f64, pooled_n: usize, rng: &mut Rng) -> f64 {
        let fb = beats.floor() as i64;
        if self.lava_beat != Some(fb) {
            let first = self.lava_beat.is_none();
            self.lava_beat = Some(fb);
            if !first {
                let down = fb.rem_euclid(4) == 0;
                let fill = (pooled_n as f64 / (self.cap as f64 * 0.9).max(1.0)).min(1.0);
                let mut rand = || rng.next_f32() as f64;
                let z = rand() * 2.0 - 1.0;
                let a = rand() * std::f64::consts::TAU;
                let s = (1.0 - z * z).sqrt();
                self.axis = [s * a.cos(), s * a.sin(), z];
                self.kick = (0.5 + 0.5 * fill) * if down { 1.35 } else { 1.0 } * (0.8 + rand() * 0.4);
            }
        }
        let (w, cr) = (0.09, self.core + GOO_IN + PR);
        let room = self.room;
        let amp = |k: usize, f: f64| (room[k] * f).min((room[k] - cr).max(0.0)); // a big heart wanders less
        self.heart = [amp(0, 0.42) * (beats * w).sin(), amp(1, 0.5) * (beats * w * 0.63).sin(), amp(2, 0.42) * (beats * w * 1.21).sin()];
        beats - fb as f64
    }

    fn step3d(&mut self, now_ms: f64, bpm: f64, walls: &[Wall], balls: &[Ball], rng: &mut Rng) {
        let pooled_n = self.drops.iter().filter(|p| p.pooled).count();
        // where the music is, in beats (the web's `beatNow` with the band off: its clock times the tempo)
        let phase = self.lava(now_ms / 60000.0 * bpm, pooled_n, rng);
        let env = (-phase * 10.0).exp(); // the squeeze, sharp on the beat and gone before the next
        self.core = 8.5 * (pooled_n.max(1) as f64).cbrt(); // how big a packed heart of that many drops is
        let (h, axis, kick, core) = (self.heart, self.axis, self.kick, self.core);
        let t = now_ms * 0.001;
        let (gap, chart, settle) = (self.gap_at, self.chart, self.settle());
        let skin = self.skin.clone();
        let (hx, hy) = skin.as_ref().map_or((CX, CY - R * 0.05), |d| d.core);
        let (pl, mut left) = (&self.planes[..], 0usize);
        for p in self.drops.iter_mut() {
            p.age += 1;
            if p.out == 2 {
                // out of the tank: it falls
                p.vy += GRAV; p.vx *= 0.99; p.vy *= 0.99; p.vz *= 0.96;
                p.x += p.vx; p.y += p.vy; p.z += p.vz / BOXD;
                continue;
            }
            if p.out == 1 { if let Some(g) = gap {
                // drawn to the gap and through it, still part of the lump
                let q = [p.x - CX, p.y - CY, (p.z - 0.5) * BOXD];
                let d = [0, 1, 2].map(|i| g.c[i] + g.n[i] * 24.0 - q[i]);
                let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
                p.vx = (p.vx + d[0] / l * 0.5) * 0.9; p.vy = (p.vy + d[1] / l * 0.5) * 0.9; p.vz = (p.vz + d[2] / l * 0.5) * 0.9;
                p.x += p.vx; p.y += p.vy; p.z += p.vz / BOXD;
                if (p.x - CX - g.c[0]) * g.n[0] + (p.y - CY - g.c[1]) * g.n[1] + ((p.z - 0.5) * BOXD - g.c[2]) * g.n[2] > 0.0 { p.out = 2; p.pooled = false; p.age = 0; left += 1; }
                continue;
            } }
            if chart.is_some() {
                // a sheet on an impossible shape's chart (the web's flat goo): nearly weightless while young, then it settles
                if !p.pooled && !p.fade && (p.age > 50 || (p.age > 10 && p.vx.hypot(p.vy) < 1.2)) { p.pooled = true; }
                if p.pooled && p.r < PR { p.r += 0.12; }
                p.vy += if p.pooled { GRAV * (0.12 + 0.88 * settle) } else { GRAV };
                if p.pooled && settle < 1.0 { p.vx += (hx - p.x) * 0.0009 * (1.0 - settle); p.vy += (hy - p.y) * 0.0011 * (1.0 - settle); }
                p.x += p.vx; p.y += p.vy; p.vx *= 0.985; p.vy *= 0.992; p.z = 0.5; p.vz = 0.0;
                hold(p, walls, pl, chart, skin.as_deref());
                continue;
            }
            if !p.pooled && !p.fade && (p.age > 40 || (p.age > 10 && (p.vx * p.vx + p.vy * p.vy + p.vz * p.vz).sqrt() < 1.2)) { p.pooled = true; }
            if p.pooled {
                if p.r < PR { p.r += 0.12; }
                let (rx, ry, rz) = (p.x - CX - h[0], p.y - CY - h[1], (p.z - 0.5) * BOXD - h[2]);
                let d = { let d = (rx * rx + ry * ry + rz * rz).sqrt(); if d == 0.0 { 1.0 } else { d } };
                let c = core * 0.75;
                if d > c { let k = 0.012 * (d - c) / d; p.vx -= rx * k; p.vy -= ry * k; p.vz -= rz * k; }
                if env > 0.01 {
                    // the beat: a sharp stretch along its axis, a squeeze across it, a breath out
                    let ka = kick * env;
                    let al = rx * axis[0] + ry * axis[1] + rz * axis[2];
                    let (sx, sy, sz) = (axis[0] * al, axis[1] * al, axis[2] * al);
                    p.vx += ka * (0.045 * sx - 0.024 * (rx - sx) + 0.01 * rx);
                    p.vy += ka * (0.045 * sy - 0.024 * (ry - sy) + 0.01 * ry);
                    p.vz += ka * (0.045 * sz - 0.024 * (rz - sz) + 0.01 * rz);
                }
                // a slow shimmer: never a perfect ball
                p.vx += 0.035 * (t * 1.3 + p.y * 0.035).sin();
                p.vy += 0.035 * (t * 1.1 + p.z * BOXD * 0.035).sin();
                p.vz += 0.035 * (t * 0.9 + p.x * 0.035).sin();
                p.vy += GRAV * 0.1; // nearly afloat, like wax in warm oil
                p.vx *= 0.88; p.vy *= 0.88; p.vz *= 0.88;
            } else {
                p.vy += GRAV; p.vx *= 0.985; p.vy *= 0.992; p.vz *= 0.96; // spray still flies and falls
            }
            p.x += p.vx; p.y += p.vy; p.z += p.vz / BOXD;
            hold(p, walls, pl, chart, skin.as_deref());
        }
        if left > 0 {
            // the shape's clock goes back to the slime that is left
            let n = pooled_n.saturating_sub(left) as f64;
            self.fill_beats = self.fill_beats.min(n / (self.cap as f64).max(1.0) * FILL_BARS * 1.13 * 4.0);
        }
        self.drops.retain(|p| p.out < 2 || (p.y < CY + R * 2.2 && p.age < 600));
        if chart.is_none() { self.wake(balls); }
        // then relax twice, contain against the walls, the density grid: Goo::work, now or spread over the blocks
    }

    /// A ball moving through the goo shoves it aside and drags a little of it along (`gooWake`).
    fn wake(&mut self, balls: &[Ball]) {
        let reach = BR + PR + 6.0;
        for b in balls {
            let vz = b.vz * BOXD;
            for p in self.drops.iter_mut() {
                if !p.pooled { continue; }
                let dx = p.x - b.x; if dx > reach || dx < -reach { continue; }
                let dy = p.y - b.y; if dy > reach || dy < -reach { continue; }
                let dz = (p.z - b.z) * BOXD; if dz > reach || dz < -reach { continue; }
                let d = { let d = (dx * dx + dy * dy + dz * dz).sqrt(); if d == 0.0 { 1.0 } else { d } };
                if d >= reach { continue; }
                let f = 1.0 - (d / reach) * (d / reach);
                p.vx += b.vx * 0.22 * f + dx / d * f * 1.2;
                p.vy += b.vy * 0.22 * f + dy / d * f * 1.2;
                p.vz += vz * 0.22 * f + dz / d * f * 1.2;
            }
        }
    }

    /// Drops push apart and trade a little speed, so the goo slumps like a liquid (`relax3D`), twice a tick. A pass
    /// bins every drop in the neighbour grid once, then [`Goo::pairs_of`] meets each pair once (in `Goo::work`).
    fn bin(&mut self) {
        let n = self.drops.len();
        let g = self.rg;
        self.head.fill(-1);
        for i in 0..n {
            let p = self.drops[i];
            let c = g.cell_of(p.x, p.y, p.z);
            let k = g.key(c[0], c[1], c[2]);
            self.next[i] = self.head[k];
            self.head[k] = i as i32;
            self.cells[i] = c; // binned once: drops move as pairs are pushed, the grid is not rebuilt mid-pass
        }
    }

    /// Drop i meets the drops after it in its own cell and in the 13 cells after its own.
    fn pairs_of(&mut self, i: usize) {
        let g = self.rg;
        {
            let [ca, cb, cc] = self.cells[i];
            let mut j = self.next[i];
            while j != -1 { self.pair(i, j as usize); j = self.next[j as usize]; }
            for o in HALF_SHELL {
                let (gx, gy, gz) = (ca as i32 + o[0], cb as i32 + o[1], cc as i32 + o[2]);
                if gx < 0 || gy < 0 || gz < 0 || gx >= g.nx as i32 || gy >= g.nx as i32 || gz >= g.nz as i32 { continue; }
                let mut j = self.head[g.key(gx as usize, gy as usize, gz as usize)];
                while j != -1 { self.pair(i, j as usize); j = self.next[j as usize]; }
            }
        }
    }

    fn pair(&mut self, i: usize, j: usize) {
        let (mut p, mut q) = (self.drops[i], self.drops[j]);
        if (p.out == 2) != (q.out == 2) { return; } // (the glass is between them)
        let (mut dx, mut dy, mut dz) = (q.x - p.x, q.y - p.y, (q.z - p.z) * BOXD);
        let d2 = dx * dx + dy * dy + dz * dz;
        let min = p.r + q.r;
        if d2 < min * min && d2 > 1e-8 {
            let d = d2.sqrt();
            let push = (min - d) / 2.0;
            dx /= d; dy /= d; dz /= d;
            p.x -= dx * push; p.y -= dy * push; p.z -= dz * push / BOXD;
            q.x += dx * push; q.y += dy * push; q.z += dz * push / BOXD;
            let (rvx, rvy, rvz) = ((p.vx - q.vx) * 0.25, (p.vy - q.vy) * 0.25, (p.vz - q.vz) * 0.25);
            p.vx -= rvx; p.vy -= rvy; p.vz -= rvz;
            q.vx += rvx; q.vy += rvy; q.vz += rvz;
            self.drops[i] = p;
            self.drops[j] = q;
        }
    }

    /// The density grid the balls feel: each pooled drop's volume added to its cell (`buildGooHash`).
    fn build_density(&mut self) {
        self.dens.fill(0.0);
        self.dens_n = 0;
        let g = self.gd;
        for p in &self.drops {
            if !p.pooled { continue; }
            let a = ((p.x - g.ox) / GOOC).floor();
            let b = ((p.y - g.oy) / GOOC).floor();
            let c = (((p.z - 0.5) * BOXD - g.oz) / GOOC).floor();
            if a < 0.0 || b < 0.0 || c < 0.0 || a >= g.nx as f64 || b >= g.nx as f64 || c >= g.nz as f64 { continue; }
            self.dens[g.key(a as usize, b as usize, c as usize)] += p.r * p.r * p.r;
            self.dens_n += 1;
        }
    }
}

/// Keep one drop in: an impossible shape's chart, a solid's own faces, or the prism.
fn hold(p: &mut Drop, walls: &[Wall], planes: &[([f64; 3], f64)], chart: Option<([f64; 4], f64)>, skin: Option<&Drawing>) {
    if let Some(d) = skin { d.hold(&mut p.x, &mut p.y, &mut p.vx, &mut p.vy, p.r); return; }
    if let Some((b, hole)) = chart {
        let m = p.r;
        if p.x < b[0] + m { p.x = b[0] + m; if p.vx < 0.0 { p.vx *= -0.7; } } else if p.x > b[2] - m { p.x = b[2] - m; if p.vx > 0.0 { p.vx *= -0.7; } }
        if p.y < b[1] + m { p.y = b[1] + m; if p.vy < 0.0 { p.vy *= -0.7; } } else if p.y > b[3] - m { p.y = b[3] - m; if p.vy > 0.0 { p.vy *= -0.7; } }
        let (ih, dx, dy) = (hole + m, p.x - CX, p.y - CY);
        if hole > 0.0 && dx.abs() < ih && dy.abs() < ih {
            if dx.abs() > dy.abs() { p.x = CX + ih.copysign(dx); p.vx *= -0.5; } else { p.y = CY + ih.copysign(dy); p.vy *= -0.5; }
        }
        return;
    }
    if planes.is_empty() { return contain(p, walls); }
    let r = p.r + GOO_IN;
    // most of the slime sits in the middle, clear of every face: it skips them (an orb has up to 124)
    let near = planes.iter().fold(f64::INFINITY, |m, q| m.min(q.1)) - r;
    let (qx, qy, qz) = (p.x - CX, p.y - CY, (p.z - 0.5) * BOXD);
    if near > 0.0 && qx * qx + qy * qy + qz * qz < near * near { return; }
    for _ in 0..6 {
        // (a sharp corner can take a few rounds to settle)
        let mut moved = false;
        for (n, d) in planes {
            let dist = n[0] * (p.x - CX) + n[1] * (p.y - CY) + n[2] * (p.z - 0.5) * BOXD - (d - r);
            if dist > 1e-6 {
                moved = true;
                p.x -= dist * n[0]; p.y -= dist * n[1]; p.z -= dist * n[2] / BOXD;
                let vn = p.vx * n[0] + p.vy * n[1] + p.vz * n[2];
                if vn > 0.0 { p.vx -= 1.5 * vn * n[0]; p.vy -= 1.5 * vn * n[1]; p.vz -= 1.5 * vn * n[2]; }
            }
        }
        if !moved { break; }
    }
}

/// Keep one drop inside the prism, GOO_IN in from the glass (`gooContain3D` + `bounceInside`): its walls (again only
/// if it moved: in a corner, leaving one wall can mean entering the next), then its two panes. An open wall
/// holds it too: what pours out is chosen by [`Goo::spill_tick`].
fn contain(p: &mut Drop, walls: &[Wall]) {
    let r = p.r + GOO_IN;
    for _ in 0..3 {
        let (x, y) = (p.x, p.y);
        for e in walls {
            let dist = (p.x - e.ax) * e.nx + (p.y - e.ay) * e.ny;
            if dist < r {
                p.x += (r - dist) * e.nx;
                p.y += (r - dist) * e.ny;
                let vn = p.vx * e.nx + p.vy * e.ny;
                if vn < 0.0 { p.vx -= 1.7 * vn * e.nx; p.vy -= 1.7 * vn * e.ny; }
            }
        }
        if p.x == x && p.y == y { break; }
    }
    let m = r / BOXD;
    if p.z < m { p.z = m; if p.vz < 0.0 { p.vz *= -0.4; } } else if p.z > 1.0 - m { p.z = 1.0 - m; if p.vz > 0.0 { p.vz *= -0.4; } }
}
