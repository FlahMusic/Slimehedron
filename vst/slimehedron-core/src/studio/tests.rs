use super::*;

const SR: f64 = 48000.0;
const BLOCK: usize = 512;

/// Render `secs` of the engine on a host clock (playing from `beat`), returning (left, right, midi out)
fn render(st: &mut Studio, secs: f64, playing: bool, bpm: f64, beat: &mut f64, input: &[(usize, InEv)]) -> (Vec<f32>, Vec<f32>, Vec<(usize, OutEv)>) {
    let n = (secs * SR) as usize / BLOCK;
    let (mut l, mut r, mut m) = (vec![], vec![], vec![]);
    let mut bl = vec![0f32; BLOCK];
    let mut br = vec![0f32; BLOCK];
    let mut out = Vec::with_capacity(256);
    for b in 0..n {
        let ev: Vec<InEv> = input.iter().filter(|(blk, _)| *blk == b).map(|(_, e)| *e).collect();
        let tr = Transport { playing, bpm, beat: *beat, tsig_num: 4, tsig_den: 4 };
        out.clear();
        st.process(&tr, &ev, &mut bl, &mut br, &mut out);
        for e in &out {
            m.push((b * BLOCK + e.at, *e));
        }
        l.extend_from_slice(&bl);
        r.extend_from_slice(&br);
        if playing {
            *beat += BLOCK as f64 / SR * bpm / 60.0;
        }
    }
    (l, r, m)
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0f32, |a, v| a.max(v.abs()))
}
fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() / x.len().max(1) as f64).sqrt()
}

#[test]
fn stopped_and_untouched_is_silent() {
    let mut st = Studio::new(SR, 1);
    let mut beat = 0.0;
    let (l, r, m) = render(&mut st, 1.0, false, 100.0, &mut beat, &[]);
    assert_eq!(peak(&l), 0.0);
    assert_eq!(peak(&r), 0.0);
    assert!(m.is_empty());
}

#[test]
fn playing_studio_sounds_every_part_under_the_ceiling() {
    let mut st = Studio::new(SR, 2);
    let mut beat = 0.0;
    let mut lv = [0f32; 4];
    let (mut l, mut r) = (vec![], vec![]);
    for _ in 0..16 {
        let (a, b, _) = render(&mut st, 1.0, true, 100.0, &mut beat, &[]);
        for k in 0..4 {
            lv[k] = lv[k].max(st.level[k]);
        }
        l.extend(a);
        r.extend(b);
    }
    assert!(l.iter().chain(r.iter()).all(|v| v.is_finite()));
    let pk = peak(&l).max(peak(&r));
    assert!(pk > 0.05, "too quiet: {}", pk);
    assert!(pk <= 0.8915, "over the ceiling: {}", pk);
    for (k, name) in ["melody", "drums", "bass", "chords"].iter().enumerate() {
        assert!(lv[k] > 0.003, "{} silent: {:?}", name, lv);
    }
    // left and right differ (the stage: pans, the ping-pong, the room)
    let d: f64 = l.iter().zip(&r).map(|(a, b)| ((a - b) as f64).abs()).sum();
    assert!(d > 1.0, "mono");
}

#[test]
fn the_same_song_renders_the_same_twice() {
    let go = || {
        let mut st = Studio::new(SR, 7);
        let mut beat = 0.0;
        render(&mut st, 6.0, true, 110.0, &mut beat, &[]).0
    };
    let (a, b) = (go(), go());
    assert_eq!(a.len(), b.len());
    assert!(a.iter().zip(&b).all(|(x, y)| x == y), "two renders differ");
    // and playing from 0 again after a while resets to the seed
    let mut st = Studio::new(SR, 7);
    let mut beat = 0.0;
    render(&mut st, 3.0, true, 110.0, &mut beat, &[]);
    render(&mut st, 0.5, false, 110.0, &mut beat, &[]);
    render(&mut st, 4.0, false, 110.0, &mut beat, &[]); // let every tail die
    let mut beat = 0.0;
    let (c, _, _) = render(&mut st, 6.0, true, 110.0, &mut beat, &[]);
    // the first 2 s of drums and band match the fresh render (the tank's own clock differs, so compare loosely: rms)
    let (ra, rc) = (rms(&a[..96000]), rms(&c[..96000]));
    assert!((ra - rc).abs() / ra < 0.35, "{} vs {}", ra, rc);
}

#[test]
fn stop_lets_the_tails_ring_out_then_silence() {
    let mut st = Studio::new(SR, 3);
    let mut beat = 0.0;
    render(&mut st, 4.0, true, 100.0, &mut beat, &[]);
    let (l, _, m) = render(&mut st, 5.0, false, 100.0, &mut beat, &[]);
    assert!(peak(&l[..4800]) > 0.0, "cut dead at stop");
    assert!(peak(&l[l.len() - 4800..]) < 1e-4, "still sounding 5 s after stop: {}", peak(&l[l.len() - 4800..]));
    // every note that went out came back off
    let on = m.iter().filter(|(_, e)| e.on).count();
    assert_eq!(on, 0, "notes started after stop");
}

#[test]
fn a_midi_key_plays_its_pitch_at_once() {
    let mut st = Studio::new(SR, 4);
    st.s.slime = false;
    st.s.auto_notes = false;
    st.changed();
    let mut beat = 0.0;
    let at = 100;
    let (l, _, _) = render(&mut st, 1.0, false, 100.0, &mut beat, &[(2, InEv::NoteOn { at, key: 69, vel: 0.8 })]);
    let start = 2 * BLOCK + at;
    assert!(peak(&l[..start]) == 0.0, "sound before the key");
    let first = l.iter().position(|v| v.abs() > 1e-5).unwrap_or(usize::MAX);
    // the site's own path: two compressors' 6 ms look-ahead (slime, limiter) and the ceiling's oversampling; the plugin
    // reports exactly this to the host as latency, so the DAW lines it up
    let lat = st.latency();
    assert!(first >= start + lat - 2 && first < start + lat + (0.004 * SR) as usize, "starts {} samples after the key (latency {})", first as i64 - start as i64, lat);
    // count rising zero crossings over 150 ms after the pitch settles
    let a = start + 4800;
    let zc = l[a..a + 7200].windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f64 / 0.15;
    assert!((zc - 440.0).abs() < 20.0, "{} Hz", zc);
}

#[test]
fn midi_out_puts_each_part_on_its_channel() {
    let mut st = Studio::new(SR, 5);
    let mut beat = 0.0;
    let (_, _, m) = render(&mut st, 8.0, true, 100.0, &mut beat, &[]);
    for ch in [CH_MEL, CH_DRUM, CH_BASS, CH_CHORD] {
        assert!(m.iter().any(|(_, e)| e.ch == ch && e.on), "nothing on channel {}", ch);
    }
    // drums: a kick on the first downbeat, at sample 0
    assert!(m.iter().any(|(t, e)| e.ch == CH_DRUM && e.on && e.key == 36 && *t < 48), "no kick on the 1");
    // every on has its off
    for ch in [CH_DRUM, CH_BASS, CH_CHORD] {
        let on = m.iter().filter(|(_, e)| e.ch == ch && e.on).count() as i64;
        let off = m.iter().filter(|(_, e)| e.ch == ch && !e.on).count() as i64;
        assert!((on - off).abs() <= 6, "ch {} on {} off {}", ch, on, off);
    }
}

#[test]
fn the_key_travels_with_the_slime_and_stays_when_picked() {
    let mut st = Studio::new(SR, 6);
    let mut beat = 0.0;
    let r0 = st.root();
    // 80 bars at 240 bpm is 80 s
    render(&mut st, 82.0, true, 240.0, &mut beat, &[]);
    assert_ne!(st.root(), r0, "the key never moved");
    assert!((52.0..=64.0).contains(&st.root()));
    let mut st = Studio::new(SR, 6);
    st.pin_key(62.0);
    let mut beat = 0.0;
    render(&mut st, 82.0, true, 240.0, &mut beat, &[]);
    assert_eq!(st.root(), 62.0, "a picked key moved");
}

#[test]
fn solo_and_mute_follow_the_mixer() {
    let mut st = Studio::new(SR, 8);
    st.s.mix[DRUMS].s = true;
    st.changed();
    let mut beat = 0.0;
    let mut lv = [0f32; 4];
    for _ in 0..6 {
        render(&mut st, 1.0, true, 100.0, &mut beat, &[]);
        for k in 0..4 {
            lv[k] = lv[k].max(st.level[k]);
        }
    }
    assert!(lv[DRUMS] > 0.01, "{:?}", lv);
    assert!(lv[BASS] < 1e-4 && lv[CHORDS] < 1e-4, "soloed drums let others through: {:?}", lv);
}

#[test]
fn the_sequencer_plays_its_steps() {
    let mut st = Studio::new(SR, 9);
    st.s.slime = false;
    st.s.auto_notes = false;
    st.s.band_on = false;
    st.s.drums_on = false;
    st.s.seq.on = true;
    st.changed();
    let mut beat = 0.0;
    let (l, _, m) = render(&mut st, 4.0, true, 120.0, &mut beat, &[]);
    let notes: Vec<u8> = m.iter().filter(|(_, e)| e.ch == CH_MEL && e.on).map(|(_, e)| e.key).collect();
    // 120 bpm, a step every 8th: 8 steps in 2 s, so ~16 in 4 s; the pattern climbs from the key note (60) to 67
    assert!(notes.len() >= 14, "{} notes", notes.len());
    assert_eq!(&notes[..5], &[60, 64, 67, 64, 69], "the default pattern A (degrees 7 9 11 9 12 in C major: C E G E A): {:?}", &notes[..notes.len().min(12)]);
    assert!(peak(&l) > 0.01);
}

#[test]
fn a_brimming_tank_bursts_and_reforms_into_a_new_shape() {
    let mut st = Studio::new(SR, 12);
    let mut beat = 0.0;
    render(&mut st, 1.0, true, 100.0, &mut beat, &[]);
    let w0 = (st.walls_now(), st.solid_now(), st.cur_imp);
    st.start_burst(st.now);
    assert!(st.tank.walls().iter().all(|w| w.broken), "the walls did not open");
    let mut v = View::default();
    render(&mut st, 3.0, true, 100.0, &mut beat, &[]);
    st.view(&mut v);
    assert!(v.burst > 0.3 && v.burst < 0.8, "wreckage {}", v.burst);
    render(&mut st, 3.5, true, 100.0, &mut beat, &[]);
    assert!(st.burst_at.is_none(), "never reformed");
    assert_ne!((st.walls_now(), st.solid_now(), st.cur_imp), w0, "the same shape came back with the slime on");
    assert!(st.tank.walls().iter().all(|w| !w.broken));
    assert!(st.tank.goo().fill() < 0.05, "the goo stayed");
    // a shape picked by hand stays through a burst
    st.s.walls = 5;
    st.s.solid = 0;
    st.s.imp = 0;
    st.changed();
    render(&mut st, 0.2, true, 100.0, &mut beat, &[]);
    st.start_burst(st.now);
    render(&mut st, 6.5, true, 100.0, &mut beat, &[]);
    assert_eq!(st.walls_now(), 5);
    assert_eq!(st.tank.walls().len(), 5);
}

#[test]
fn every_solid_holds_its_balls_and_plays_its_faces() {
    use crate::tank::{solid::SOLID_R, BOXD, CX, CY, SOLIDS};
    for k in 1..=SOLIDS.len() as u8 {
        let mut st = Studio::new(SR, 40 + k as u64);
        st.s.solid = k;
        st.s.octs = 2;
        st.changed();
        let mut beat = 0.0;
        let mut notes = std::collections::BTreeSet::new();
        let mut hits = 0;
        let mut worst: f64 = 0.0;
        for _ in 0..12 {
            let (_, _, m) = render(&mut st, 1.0, true, 110.0, &mut beat, &[]);
            for (_, e) in m.iter().filter(|(_, e)| e.ch == CH_MEL && e.on) {
                notes.insert(e.key);
                hits += 1;
            }
            for b in st.tank.balls() {
                let r = (b.x - CX).hypot(b.y - CY).hypot((b.z - 0.5) * BOXD);
                worst = worst.max(r);
            }
        }
        let (faces, deg, _) = st.tank.solid_faces();
        assert!(!faces.is_empty() && faces.len() == deg.len(), "{}: no faces", SOLIDS[k as usize - 1]);
        assert!(st.tank.walls().len() >= 3, "{}: no slice", SOLIDS[k as usize - 1]);
        assert!(hits >= 8 && notes.len() >= 3, "{}: {} hits on {} notes", SOLIDS[k as usize - 1], hits, notes.len());
        assert!(worst < SOLID_R * 1.1, "{}: a ball {} px out (the solid is {})", SOLIDS[k as usize - 1], worst, SOLID_R);
    }
}

#[test]
fn a_strum_rings_the_walls_it_crosses_in_order_and_a_flick_turns_the_shape() {
    let mut st = Studio::new(SR, 21);
    st.s.auto_notes = false;
    st.changed();
    let mut beat = 0.0;
    render(&mut st, 0.2, false, 100.0, &mut beat, &[]);
    // straight across the hexagon, left to right through the middle: two walls (left side, right side)
    let n = st.strum(20.0, 360.0, 700.0, 360.0);
    assert_eq!(n, 2, "a stroke through the middle crosses two walls");
    let (_, _, m) = render(&mut st, 0.5, false, 100.0, &mut beat, &[]);
    let on: Vec<_> = m.iter().filter(|(_, e)| e.ch == CH_MEL && e.on).collect();
    assert_eq!(on.len(), 2, "both walls sound");
    assert!(on[1].0 > on[0].0, "in the order the stroke crossed them");
    // a stroke inside the shape that crosses nothing plays nothing
    assert_eq!(st.strum(340.0, 340.0, 380.0, 380.0), 0);
    // a flick turns the shape, then eases off (while playing: play from bar 1 resets everything to the seed)
    render(&mut st, 0.2, true, 100.0, &mut beat, &[]);
    let r0 = st.tank.rot();
    st.flick(0.05);
    render(&mut st, 0.5, true, 100.0, &mut beat, &[]);
    let r1 = st.tank.rot();
    assert!(r1 - r0 > 0.5, "the flick did not turn it: {}", r1 - r0);
    render(&mut st, 8.0, true, 100.0, &mut beat, &[]);
    let r2 = st.tank.rot();
    render(&mut st, 1.0, true, 100.0, &mut beat, &[]);
    assert!((st.tank.rot() - r2).abs() < 0.01, "it never slowed down");
}

#[test]
fn a_seed_rings_its_spot_once_a_bar() {
    let mut st = Studio::new(SR, 33);
    st.s.auto_notes = false;
    st.s.drums_on = false;
    st.s.band_on = false;
    st.changed();
    let mut beat = 0.0;
    render(&mut st, 0.6, true, 120.0, &mut beat, &[]);   // a little past beat 1 (beat 1.2)
    assert!(st.seed(360.0, 250.0), "not planted");
    assert_eq!(st.seeds[0].2, 1.0, "planted on the half beat it was held on");
    // 8 bars at 120 bpm: 16 s; one note a bar from the seed
    let (_, _, m) = render(&mut st, 16.0, true, 120.0, &mut beat, &[]);
    let notes: Vec<usize> = m.iter().filter(|(_, e)| e.ch == CH_MEL && e.on).map(|(t, _)| *t).collect();
    // each bar: the seed's strike, then the ball it drops rings walls too: count only the strikes, 2 s apart
    let strikes = notes.iter().filter(|t| ((**t as f64 / SR + 0.6 - 0.5) / 2.0).fract().abs() < 0.01).count();
    assert!(strikes >= 7, "{} strikes on the seed's beat in 8 bars ({} notes)", strikes, notes.len());
    // tapping it again takes it away
    assert!(!st.seed(362.0, 252.0));
    assert!(st.seeds.is_empty());
    // six at most: the oldest goes
    for i in 0..8 {
        st.seed(300.0 + i as f64 * 30.0, 360.0);
    }
    assert_eq!(st.seeds.len(), SEED_MAX);
}

#[test]
fn portal_space_carries_balls_through_its_wormholes() {
    let mut st = Studio::new(SR, 51);
    st.s.space = 2;
    st.changed();
    let mut beat = 0.0;
    let mut went_in = 0;
    let mut v = View::default();
    let mut worm_moved = false;
    let mut first: Option<(f32, f32)> = None;
    for _ in 0..20 {
        render(&mut st, 0.5, true, 100.0, &mut beat, &[]);
        went_in += st.tank.balls().iter().filter(|b| b.warp).count();
        st.view(&mut v);
        assert_eq!(v.worms.len(), 2, "two wormholes");
        if let Some(f) = first {
            if (f.0 - v.worms[0][0]).abs() > 5.0 || (f.1 - v.worms[0][1]).abs() > 5.0 { worm_moved = true; }
        } else {
            first = Some((v.worms[0][0], v.worms[0][1]));
        }
        for w in &v.worms {
            assert!(w[2] > 5.0 && w[2] < 90.0, "a hole's radius {}", w[2]);
        }
    }
    assert!(worm_moved, "the holes never glided");
    assert!(went_in >= 1, "no ball ever went through a wormhole in 10 s");
    // normal space: no holes, nothing ever in one
    let mut st = Studio::new(SR, 51);
    st.s.space = 1;
    st.changed();
    let mut beat = 0.0;
    render(&mut st, 5.0, true, 100.0, &mut beat, &[]);
    st.view(&mut v);
    assert!(v.worms.is_empty());
    assert!(st.tank.balls().iter().all(|b| !b.warp));
}

#[test]
fn triplets_and_the_drums_speed() {
    let kick_times = |triplet: bool, feel: u8| {
        let mut st = Studio::new(SR, 61);
        st.s.triplet = triplet;
        st.s.feel = feel;
        st.s.auto_notes = false;
        st.changed();
        let mut beat = 0.0;
        let (_, _, m) = render(&mut st, 9.6, true, 100.0, &mut beat, &[]);
        let hats = m.iter().filter(|(_, e)| e.ch == CH_DRUM && e.on && e.key == 42).count();
        let kicks: Vec<f64> = m.iter().filter(|(_, e)| e.ch == CH_DRUM && e.on && e.key == 36).map(|(t, _)| *t as f64 / SR).collect();
        (hats, kicks)
    };
    // 100 bpm: a bar is 2.4 s; 9.6 s is 4 bars
    let (_, normal) = kick_times(false, 0);
    let (th, trip) = kick_times(true, 0);
    // the shuffle: kicks on 1 and 3 of every bar (8 in 4 bars), hats on the triplet's 1st and 3rd (8 a bar)
    assert_eq!(trip.len(), 8, "triplet kicks {:?}", trip);
    assert!((trip[1] - trip[0] - 1.2).abs() < 0.02, "kick on 3: {}", trip[1] - trip[0]);
    assert!(th >= 28 && th <= 34, "{} triplet hats in 4 bars", th);
    // half time: the band's bar spans two of the host's: half the kicks of normal time
    let (_, half) = kick_times(false, 2);
    let (_, double) = kick_times(false, 1);
    assert!(half.len() * 2 <= normal.len() + 2, "half {} normal {}", half.len(), normal.len());
    assert!(double.len() >= normal.len() * 2 - 2, "double {} normal {}", double.len(), normal.len());
}

#[test]
fn curved_space_bends_the_walls_and_keeps_the_balls_in_the_disk() {
    use crate::tank::{HYP_RD, CX, CY};
    let mut st = Studio::new(SR, 71);
    st.s.space = 3;
    st.changed();
    let mut beat = 0.0;
    let mut notes = 0;
    let mut worst: f64 = 0.0;
    for _ in 0..10 {
        let (_, _, m) = render(&mut st, 1.0, true, 100.0, &mut beat, &[]);
        notes += m.iter().filter(|(_, e)| e.ch == CH_MEL && e.on).count();
        for b in st.tank.balls() {
            worst = worst.max((b.x - CX).hypot(b.y - CY));
        }
    }
    let mut v = View::default();
    st.view(&mut v);
    assert!(v.disk > 0.0);
    // the walls bow in: each arc's middle is nearer the centre than its chord's middle
    for (w, m) in v.walls.iter().zip(&v.mids) {
        let chord = (((w[0] + w[2]) / 2.0 - CX as f32).hypot((w[1] + w[3]) / 2.0 - CY as f32)) as f64;
        let arc = ((m[0] - CX as f32).hypot(m[1] - CY as f32)) as f64;
        assert!(arc < chord - 5.0, "a wall that does not bow: chord {} arc {}", chord, arc);
    }
    assert!(notes >= 8, "{} notes in 10 s", notes);
    assert!(worst < HYP_RD, "a ball outside the disk: {}", worst);
}

#[test]
fn the_impossible_shapes_glue_their_sides_and_the_stairs_climb_in_shepard_tones() {
    use crate::tank::IMPS;
    for k in 1..=4u8 {
        let mut st = Studio::new(SR, 80 + k as u64);
        st.s.imp = k;
        st.changed();
        let mut beat = 0.0;
        let mut notes = std::collections::BTreeSet::new();
        let mut count = 0;
        let mut chords = 0;
        for _ in 0..12 {
            let (_, _, m) = render(&mut st, 1.0, true, 100.0, &mut beat, &[]);
            let on: Vec<_> = m.iter().filter(|(_, e)| e.ch == CH_MEL && e.on).collect();
            count += on.len();
            for (_, e) in &on { notes.insert(e.key); }
            // a Shepard tone: several melody notes at the same moment, octaves apart
            for w in on.windows(2) { if w[0].0 == w[1].0 && (w[1].1.key as i32 - w[0].1.key as i32).abs() % 12 == 0 { chords += 1; } }
            let bx = st.tank.walls().iter().fold((f64::MAX, f64::MIN), |a, w| (a.0.min(w.ax.min(w.bx)), a.1.max(w.ax.max(w.bx))));
            for b in st.tank.balls() {
                assert!(b.x.is_finite() && b.y.is_finite());
                assert!(b.x > bx.0 - 40.0 && b.x < bx.1 + 40.0 || IMPS[k as usize - 1] != "mobius", "{} ball at {}", IMPS[k as usize - 1], b.x);
            }
        }
        assert!(count >= 8 && notes.len() >= 3, "{}: {} notes on {} keys", IMPS[k as usize - 1], count, notes.len());
        if IMPS[k as usize - 1] == "penrose" {
            assert!(chords >= 3, "the stairs never sounded a Shepard tone ({} octave stacks)", chords);
        }
        let mut v = View::default();
        st.view(&mut v);
        assert_eq!(v.imp, k);
        let want = match IMPS[k as usize - 1] { "mobius" => 2, "penrose" => 0, _ => 4 };
        assert_eq!(v.seams.len(), want, "{} seams", IMPS[k as usize - 1]);
    }
}

#[test]
fn the_mobius_seam_mirrors_and_the_torus_does_not() {
    use crate::tank::{Clock, Tank, TankSettings, CX, CY, R};
    for (imp, mirrored) in [(1u8, true), (3u8, false)] {
        let ts = TankSettings { imp, auto_notes: false, quantize: false, chaos: 0.0, ..TankSettings::default() };
        let mut t = Tank::new(ts, 1);
        t.start(0.0);
        let w = if imp == 1 { R * 1.02 } else { R * 0.8 };
        // just inside the right side, 50 px above the middle, flying right
        t.add_ball_at(CX + w - 12.0, CY - 50.0, 0.5, 3.0, 0.0, 0.0);
        let mut now = 0.0;
        for _ in 0..12 {
            now += 1000.0 / 60.0;
            t.tick(&Clock { now_ms: now, bpm: 80.0, playing: true });
        }
        let b = t.balls()[0];
        assert!(b.x < CX - w + 60.0, "imp {}: did not come in on the left ({})", imp, b.x);
        if mirrored {
            assert!((b.y - (CY + 50.0)).abs() < 6.0, "Mobius: not upside down: y {}", b.y);
        } else {
            assert!((b.y - (CY - 50.0)).abs() < 6.0, "torus: moved off its line: y {}", b.y);
        }
        assert!(b.vx > 0.0, "it keeps going right");
    }
}
