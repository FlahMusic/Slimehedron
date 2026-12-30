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
        let tr = Transport { playing, bpm, beat: *beat, tsig_num: 4, tsig_den: 4, bar_beat: f64::NAN, bar_no: 0 };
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

/// Play `secs` with the transport the closure gives for each block's beat; the kicks' and snares' beats (MIDI out)
fn kicks_and_snares(st: &mut Studio, secs: f64, bpm: f64, tr: impl Fn(f64) -> Transport) -> (Vec<f64>, Vec<f64>) {
    let mut beat = 0.0;
    let (mut k, mut s) = (vec![], vec![]);
    let mut bl = vec![0f32; BLOCK];
    let mut br = vec![0f32; BLOCK];
    let mut out = Vec::with_capacity(256);
    for b in 0..(secs * SR) as usize / BLOCK {
        let mut t = tr(beat);
        t.beat = beat;
        t.bpm = bpm;
        t.playing = true;
        out.clear();
        st.process(&t, &[], &mut bl, &mut br, &mut out);
        for e in &out {
            if e.on && e.ch == CH_DRUM {
                let at = ((b * BLOCK + e.at) as f64 / SR * bpm / 60.0 * 1000.0).round() / 1000.0;
                if e.key == 36 {
                    k.push(at);
                } else if e.key == 38 || e.key == 37 {
                    s.push(at);
                }
            }
        }
        beat += BLOCK as f64 / SR * bpm / 60.0;
    }
    (k, s)
}

fn near(xs: &[f64], want: f64) -> bool {
    xs.iter().any(|&x| (x - want).abs() < 0.02)
}

#[test]
fn six_eight_is_not_a_waltz_and_odd_daw_meters_all_play() {
    // the DAW says 6/8: kick on 1, snare on the second dotted quarter (beat 1.5), never the waltz's 2 and 3
    let mut st = Studio::new(SR, 7);
    st.s.band_on = false;
    st.changed();
    let (k, s) = kicks_and_snares(&mut st, 6.0, 120.0, |_| Transport { tsig_num: 6, tsig_den: 8, ..Default::default() });
    for bar in 0..3 {
        let b0 = bar as f64 * 3.0;
        assert!(near(&k, b0), "6/8 bar {} no kick at {}: {:?}", bar, b0, k);
        assert!(near(&s, b0 + 1.5), "6/8 bar {} no snare at {}: {:?}", bar, b0 + 1.5, s);
        assert!(!near(&s, b0 + 1.0), "6/8 played as a waltz: {:?}", s);
    }
    // meters the site never had: 2/4, 12/8, 7/4 still get a drummer
    for (n, d, bar_beats) in [(2u32, 4u32, 2.0), (12, 8, 6.0), (7, 4, 7.0)] {
        let mut st = Studio::new(SR, 7);
        let (k, _) = kicks_and_snares(&mut st, 8.0, 120.0, |_| Transport { tsig_num: n, tsig_den: d, ..Default::default() });
        assert!(near(&k, bar_beats) && near(&k, 2.0 * bar_beats), "{}/{}: no kick on the bar lines: {:?}", n, d, k);
    }
}

#[test]
fn the_bars_follow_the_daws_bar_lines_through_a_meter_change() {
    // 4 bars of 4/4, then the DAW switches to 3/4 at bar 5 (beat 16): from there a bar is 3 beats long, starting AT
    // beat 16 (counting 3/4 bars from beat 0 would put them at 15, 18, 21: the old engine's mistake)
    let mut st = Studio::new(SR, 9);
    st.s.band_on = false;
    st.changed();
    let (k, s) = kicks_and_snares(&mut st, 14.0, 120.0, |b| {
        if b < 16.0 - 1e-9 {
            Transport { tsig_num: 4, tsig_den: 4, bar_beat: (b / 4.0).floor() * 4.0, bar_no: (b / 4.0).floor() as i64, ..Default::default() }
        } else {
            let bar = ((b - 16.0) / 3.0).floor();
            Transport { tsig_num: 3, tsig_den: 4, bar_beat: 16.0 + bar * 3.0, bar_no: 4 + bar as i64, ..Default::default() }
        }
    });
    for b0 in [16.0, 19.0, 22.0, 25.0] {
        assert!(near(&k, b0), "no kick on the 3/4 bar line {}: {:?}", b0, k);
        assert!(near(&s, b0 + 1.0) && near(&s, b0 + 2.0), "no waltz snares after {}: {:?}", b0, s);
    }
    assert!(!near(&k, 15.0) && !near(&k, 18.0), "3/4 bars counted from beat 0: {:?}", k);
    // playing in from the middle of the song lands on the same bar lines
    let mut st = Studio::new(SR, 9);
    st.s.band_on = false;
    st.changed();
    let mut beat: f64 = 20.0;
    let (mut k2, mut out) = (vec![], Vec::with_capacity(256));
    let (mut bl, mut br) = (vec![0f32; BLOCK], vec![0f32; BLOCK]);
    for b in 0..(4.0 * SR) as usize / BLOCK {
        let bar = ((beat - 16.0) / 3.0).floor();
        let t = Transport { playing: true, bpm: 120.0, beat, tsig_num: 3, tsig_den: 4, bar_beat: 16.0 + bar * 3.0, bar_no: 4 + bar as i64 };
        out.clear();
        st.process(&t, &[], &mut bl, &mut br, &mut out);
        for e in out.iter().filter(|e| e.on && e.ch == CH_DRUM && e.key == 36) {
            k2.push(20.0 + ((b * BLOCK + e.at) as f64 / SR * 2.0 * 1000.0).round() / 1000.0);
        }
        beat += BLOCK as f64 / SR * 2.0;
    }
    assert!(near(&k2, 22.0) && near(&k2, 25.0), "started mid-song: kicks off the bar lines: {:?}", k2);
}

#[test]
fn microtonal_songs_reach_midi_out_exact_in_mpe() {
    // a scale with notes between the piano's keys: in MPE every pitched note heard from the MIDI out is a note of the
    // scale to within a cent; rounded, they all sit on the piano (the old way)
    let idx = crate::music::scales::SCALES.iter().position(|s| s.cents.iter().any(|c| (*c as f64).rem_euclid(100.0) > 0.5)).expect("a microtonal scale");
    let sc = &crate::music::scales::SCALES[idx];
    for mode in [1u8, 0] {
        let mut st = Studio::new(SR, 11);
        st.s.scale = idx;
        st.s.midi_tune = mode;
        st.changed();
        let mut beat = 0.0;
        let (_, _, m) = render(&mut st, 10.0, true, 110.0, &mut beat, &[]);
        let root = st.root();
        let mut bend = [0.0f64; 17];
        let (mut n, mut off_piano) = (0, 0);
        for (_, e) in &m {
            match e.raw {
                Some([s, l, h]) if s & 0xF0 == 0xE0 => bend[((s & 0x0F) + 1) as usize] = ((((h as u16) << 7) | l as u16) as f64 - 8192.0) / 8192.0 * 48.0,
                None if e.on && e.ch != CH_DRUM && e.ch != midiout::MPE_DRUMS => {
                    let p = e.key as f64 + if mode == 1 { bend[e.ch as usize] } else { 0.0 };
                    let pc = ((p - root) * 100.0).rem_euclid(1200.0);
                    let d = sc.cents.iter().map(|&c| { let x = (pc - c as f64).rem_euclid(1200.0); x.min(1200.0 - x) }).fold(f64::INFINITY, f64::min);
                    if mode == 1 {
                        assert!(d < 1.0, "MPE note {} is {} cents off the scale", p, d);
                    }
                    n += 1;
                    if (p - p.round()).abs() > 0.05 {
                        off_piano += 1;
                    }
                }
                _ => {}
            }
        }
        assert!(n > 20, "mode {}: only {} notes", mode, n);
        if mode == 1 {
            assert!(off_piano > 0, "MPE sent no note between the keys");
        } else {
            assert_eq!(off_piano, 0);
        }
    }
}

#[test]
fn a_meter_picked_over_the_daws_holds() {
    // the DAW says 4/4; the meter is set to 3/4: bars of 3 beats from the song's start
    let mut st = Studio::new(SR, 3);
    st.s.meter = 2;
    st.s.band_on = false;
    st.changed();
    let (k, s) = kicks_and_snares(&mut st, 6.0, 120.0, |b| Transport { tsig_num: 4, tsig_den: 4, bar_beat: (b / 4.0).floor() * 4.0, bar_no: (b / 4.0).floor() as i64, ..Default::default() });
    for b0 in [0.0, 3.0, 6.0, 9.0] {
        assert!(near(&k, b0), "override 3/4: no kick at {}: {:?}", b0, k);
        assert!(near(&s, b0 + 1.0), "override 3/4: no snare at {}: {:?}", b0 + 1.0, s);
    }
}

#[test]
fn stopped_engine_sleeps_after_its_tail_and_a_note_wakes_it() {
    let mut st = Studio::new(SR, 5);
    let mut beat = 0.0;
    render(&mut st, 6.0, true, 100.0, &mut beat, &[]);
    assert!(!st.asleep(), "asleep while playing");
    // stop: the notes and the room ring out first (no sleeping through a tail)
    let (l, _, _) = render(&mut st, 0.3, false, 100.0, &mut beat, &[]);
    assert!(!st.asleep(), "slept through the tail");
    assert!(peak(&l) > 1e-4, "no tail after stop: {}", peak(&l));
    let (l, _, _) = render(&mut st, 8.0, false, 100.0, &mut beat, &[]);
    assert!(st.asleep(), "still awake 8 s after stop");
    // once asleep it is exact silence
    let tail = &l[l.len() - 48000..];
    assert_eq!(peak(tail), 0.0);
    // a key wakes it at once and sounds
    let (l, _, _) = render(&mut st, 0.2, false, 100.0, &mut beat, &[(0, InEv::NoteOn { at: 0, key: 60, vel: 0.8 }), (9, InEv::NoteOff { at: 0, key: 60 })]);
    assert!(!st.asleep());
    assert!(peak(&l) > 1e-3, "a note while asleep made no sound: {}", peak(&l));
    // and play wakes it
    render(&mut st, 8.0, false, 100.0, &mut beat, &[]);
    assert!(st.asleep());
    let (l, _, _) = render(&mut st, 2.0, true, 100.0, &mut beat, &[]);
    assert!(!st.asleep());
    assert!(peak(&l) > 1e-3);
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
    render(&mut st, 1.0, true, 100.0, &mut beat, &[]); // (the faders glide: a bass note already ringing is let down, not cut)
    for _ in 0..24 {
        render(&mut st, 0.25, true, 100.0, &mut beat, &[]); // (looked at once a second, the meter was read between the hits)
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
fn a_solid_in_portal_space_carries_notes_through_its_faces() {
    // the site's portal solids (wormPlace / wormFaces / solidSub's wormAt): the two holes sit ON the solid's faces and
    // glide face to face; a ball that meets one goes through and comes out of the other, still inside the solid
    use crate::tank::{solid::SOLID_R, BOXD, CX, CY, SOLIDS};
    for k in [2u8, 3, 5] {
        let name = SOLIDS[k as usize - 1];
        let mut st = Studio::new(SR, 170 + k as u64);
        st.s.solid = k;
        st.s.space = 2;
        st.changed();
        let mut beat = 0.0;
        let (mut notes, mut warps, mut off_face, mut open_ticks, mut worst): (usize, usize, f64, usize, f64) = (0, 0, 0.0, 0, 0.0);
        let mut was = std::collections::BTreeSet::new();
        // which hole each note went into (by its place in the list), and the trips that came out of the other one
        let (mut into, mut exits, mut other, mut nb) = (std::collections::BTreeMap::new(), 0usize, 0usize, 0usize);
        let nearest = |st: &Studio, b: &crate::tank::Ball| -> usize {
            let ws = st.tank.worms().unwrap();
            let d = |q: &crate::tank::Worm| (b.x - CX - q.x).hypot(b.y - CY - q.y).hypot((b.z - 0.5) * BOXD - q.z);
            if d(&ws[0]) <= d(&ws[1]) { 0 } else { 1 }
        };
        for _ in 0..2400 {
            let (_, _, m) = render(&mut st, 1.0 / 60.0, true, 110.0, &mut beat, &[]);
            if st.tank.balls().len() == nb && st.tank.worms().is_some() {
                for (i, b) in st.tank.balls().iter().enumerate() {
                    if b.warp && !was.contains(&i) { into.insert(i, nearest(&st, b)); }
                    if !b.warp && was.contains(&i) {
                        if let Some(&a) = into.get(&i) { exits += 1; if nearest(&st, b) != a { other += 1; } }
                    }
                }
            } else {
                into.clear();
            }
            nb = st.tank.balls().len();
            notes += m.iter().filter(|(_, e)| e.ch == CH_MEL && e.on).count();
            let (c, s) = (st.tank.rot().cos(), st.tank.rot().sin());
            if let Some(ws) = st.tank.worms() {
                for q in ws.iter().filter(|q| q.rad > 9.0 * 1.2) {
                    open_ticks += 1;
                    let d = st.tank.planes().iter().map(|p| {
                        let (nx, ny) = (p.n[0] * c - p.n[1] * s, p.n[0] * s + p.n[1] * c);
                        (nx * q.x + ny * q.y + p.n[2] * q.z - p.d).abs()
                    }).fold(f64::MAX, f64::min);
                    off_face = off_face.max(d);
                }
            }
            let now: std::collections::BTreeSet<usize> = st.tank.balls().iter().enumerate().filter(|(_, b)| b.warp).map(|(i, _)| i).collect();
            warps += now.difference(&was).count();
            was = now;
            let shut = st.tank.walls().iter().all(|w| !w.broken); // (an open face lets notes out: they fall away)
            for b in st.tank.balls().iter().filter(|b| !b.warp && shut) {
                worst = worst.max((b.x - CX).hypot(b.y - CY).hypot((b.z - 0.5) * BOXD));
            }
        }
        eprintln!("{name}: {warps} trips ({other} of {exits} seen out of the OTHER hole), holes open {open_ticks} looks, at most {off_face:.2} px off a face, {notes} notes, the farthest ball {worst:.0} px");
        assert!(exits >= 3 && other * 5 >= exits * 4, "{name}: {other} of {exits} trips came out of the other hole");
        assert!(st.tank.settings().portal, "{name}: a solid in portal space has no portals");
        assert!(open_ticks > 2000 && off_face < 1.0, "{name}: holes not on the faces ({open_ticks} open, {off_face:.2} px off)");
        assert!(warps >= 3 && notes >= 30, "{name}: {warps} trips through the holes, {notes} notes in 40 s");
        assert!(worst < SOLID_R * 1.1, "{name}: a ball {worst:.0} px out (the solid is {SOLID_R:.0})");
    }
}

#[test]
fn every_solid_curves_in_curved_space() {
    // the site's curved solids (hypSolidSub): the solid lives in hyperbolic 3-space, drawn as the Poincare ball; its
    // faces are flat planes in Klein coordinates (px / HKR), so a ball stays inside every one of them there, and on
    // screen its faces bow (drawn bent) and its middle slice's walls are arcs
    use crate::tank::{solid::SOLID_R, BOXD, CX, CY, HYP_RD, SOLIDS};
    let hkr = SOLID_R / 0.954;
    for k in 1..=SOLIDS.len() as u8 {
        let name = SOLIDS[k as usize - 1];
        let mut st = Studio::new(SR, 140 + k as u64);
        st.s.solid = k;
        st.s.octs = 2;
        st.s.space = 3;
        st.changed();
        let mut beat = 0.0;
        let mut notes = std::collections::BTreeSet::new();
        let (mut hits, mut worst_out, mut worst_r): (usize, f64, f64) = (0, f64::MIN, 0.0);
        for _ in 0..12 {
            let (_, _, m) = render(&mut st, 1.0, true, 110.0, &mut beat, &[]);
            for (_, e) in m.iter().filter(|(_, e)| e.ch == CH_MEL && e.on) {
                notes.insert(e.key);
                hits += 1;
            }
            let (c, s) = (st.tank.rot().cos(), st.tank.rot().sin());
            for b in st.tank.balls() {
                let u = [(b.x - CX) / HYP_RD, (b.y - CY) / HYP_RD, (b.z - 0.5) * BOXD / HYP_RD];
                let r2 = u[0] * u[0] + u[1] * u[1] + u[2] * u[2];
                worst_r = worst_r.max(r2.sqrt());
                let kk = [2.0 * u[0] / (1.0 + r2), 2.0 * u[1] / (1.0 + r2), 2.0 * u[2] / (1.0 + r2)];
                for p in st.tank.planes() {
                    let (nx, ny) = (p.n[0] * c - p.n[1] * s, p.n[0] * s + p.n[1] * c);
                    worst_out = worst_out.max(nx * kk[0] + ny * kk[1] + p.n[2] * kk[2] - p.d / hkr);
                }
            }
        }
        let mut v = View::default();
        st.view(&mut v);
        assert!(st.tank.settings().curved && v.disk > 0.0, "{name}: a solid in curved space stays normal");
        // a face on screen: its points in the Poincare ball, and bent (more points than the flat face's corners)
        let flat = st.tank.solid_faces().0.iter().map(|f| f.len()).sum::<usize>();
        let drawn = v.faces.iter().map(|f| f.0.len()).sum::<usize>();
        let far = v.faces.iter().flat_map(|f| f.0.iter()).map(|p| (p[0] as f64).hypot(p[1] as f64).hypot(p[2] as f64)).fold(0.0, f64::max);
        assert!(drawn >= flat * 4 && far < HYP_RD, "{name}: faces drawn flat ({drawn} points for {flat} corners) or outside the ball ({far:.0})");
        for (w, m) in v.walls.iter().zip(&v.mids) {
            let chord = (((w[0] + w[2]) / 2.0 - CX as f32).hypot((w[1] + w[3]) / 2.0 - CY as f32)) as f64;
            let arc = ((m[0] - CX as f32).hypot(m[1] - CY as f32)) as f64;
            assert!(arc < chord - 2.0, "{name}: a slice wall that does not bow: chord {chord:.1} arc {arc:.1}");
        }
        assert!(hits >= 8 && notes.len() >= 3, "{name}: {hits} hits on {} notes", notes.len());
        assert!(worst_out < 0.03 && worst_r < 0.99, "{name}: a ball outside the solid ({worst_out:.3} in Klein units) or the ball ({worst_r:.3})");
    }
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

/// THE TANK SINGS through the whole engine: the ear's beats are the song's beats at any tempo and drum speed (the
/// conductor plans 60 ms ahead, and that is more than the ear's "on the beat" from 130 BPM up).
#[test]
fn the_ear_counts_the_songs_own_beats() {
    for (bpm, feel, beats) in [(80.0, 0, 4.0), (140.0, 0, 4.0), (174.0, 0, 4.0), (120.0, 1, 2.0), (120.0, 2, 8.0)] {
        let mut st = Studio::new(SR, 4);
        st.s.feel = feel;
        st.changed();
        let (mut beat, mut lead) = (0.0, None);
        for _ in 0..40 {
            render(&mut st, 0.25, true, bpm, &mut beat, &[]);
            if beat < beats + 1.0 { continue; }
            let t = st.now * 1000.0;
            let (abs, at) = st.tank.sing().beat(t, bpm);
            let l: f64 = *lead.get_or_insert(abs - beat);
            assert!((abs - beat - l).abs() < 0.02, "{bpm} BPM, feel {feel}: the ear's bars are not the song's length");
            let off = (at - beat).rem_euclid(beats);
            assert!(off.min(beats - off) < 0.02, "{bpm} BPM, feel {feel}: the ear is at beat {at:.3}, the song at {:.3}", beat.rem_euclid(beats));
        }
    }
}

/// A drawing that only sits in the project holds no shape still; one that plays does; back to shapes, they move on again.
#[test]
fn only_a_drawing_that_plays_holds_the_shape() {
    let line = include_str!("../tank/drawn_golden.txt").split("\n\n").next().unwrap().lines().nth(1).unwrap().to_string();
    let d = Arc::new(Drawing::parse(&line).expect("the golden drawing"));
    let mut st = Studio::new(SR, 4);
    let mut beat = 0.0;
    let mut go = |st: &mut Studio| { st.changed(); render(st, 0.1, true, 100.0, &mut beat, &[]); };
    go(&mut st);
    assert!(!st.shape_pinned);
    st.s.drawing = Some(d);
    go(&mut st);
    assert!(!st.shape_pinned, "a drawing switched off holds the shape");
    st.s.draw_on = true;
    go(&mut st);
    assert!(st.shape_pinned && st.tank.drawn().is_some());
    st.s.draw_on = false;
    go(&mut st);
    assert!(!st.shape_pinned && st.tank.drawn().is_none(), "back to shapes, but they stand still");
    st.s.walls = if st.s.walls == 7 { 8 } else { 7 };
    go(&mut st);
    assert!(st.shape_pinned, "a shape picked by hand");
}

fn song(split: bool, set: impl Fn(&mut Studio), secs: f64) -> (Vec<f32>, [Vec<f32>; 4], Studio) {
    let mut st = Studio::new(SR, 7);
    st.s.split = split;
    set(&mut st);
    st.changed();
    let (mut l, mut r, mut out) = (vec![0f32; BLOCK], vec![0f32; BLOCK], vec![]);
    let (mut main, mut parts, mut beat) = (vec![], [vec![], vec![], vec![], vec![]], 0.0);
    for _ in 0..(secs * SR) as usize / BLOCK {
        out.clear();
        st.process(&Transport { playing: true, bpm: 100.0, beat, ..Transport::default() }, &[], &mut l, &mut r, &mut out);
        beat += BLOCK as f64 / SR * 100.0 / 60.0;
        main.extend_from_slice(&l);
        for (p, s) in parts.iter_mut().zip(&st.stems) { p.extend_from_slice(&s[0][..BLOCK]); }
    }
    (main, parts, st)
}
fn db(a: f64) -> f64 { 20.0 * a.max(1e-12).log10() }

#[test]
fn the_parts_alone_add_up_to_the_mix() {
    let (mix, none, _) = song(false, |_| {}, 24.0);
    assert!(none.iter().all(|p| p.iter().all(|v| *v == 0.0)), "one mix, and a part left on its own output");
    let (main, parts, _) = song(true, |_| {}, 24.0);
    let sum: Vec<f32> = (0..mix.len()).map(|i| main[i] + parts.iter().map(|p| p[i]).sum::<f32>()).collect();
    // lined up: the best match between the two is at no shift at all
    let corr = |d: i64| -> f64 { (48000..mix.len() as i64 - 48000).step_by(3).map(|i| mix[i as usize] as f64 * sum[(i + d) as usize] as f64).sum() };
    let best = (-24i64..=24).max_by(|a, b| corr(*a).partial_cmp(&corr(*b)).unwrap()).unwrap();
    let c = corr(0) / (rms(&mix) * rms(&sum) * ((mix.len() - 96000) / 3) as f64);
    println!("mix {:.1} dB, sum {:.1} dB, main left {:.1} dB, parts {:?}, like the mix {:.3}, best shift {}", db(rms(&mix)), db(rms(&sum)), db(rms(&main)),
        parts.iter().map(|p| ((db(rms(p)) * 10.0).round() / 10.0, p.iter().fold(0f32, |m, v| m.max(v.abs())))).collect::<Vec<_>>(), c, best);
    assert!(parts.iter().all(|p| rms(p) > 1e-3 && p.iter().all(|v| v.abs() < 1.0)), "a part is silent or over full scale");
    assert!((db(rms(&mix)) - db(rms(&sum)) - 3.0).abs() < 2.0, "the parts are not 3 dB under the mix");
    assert!(best.abs() <= 4, "the parts are {best} samples off the mix");
    assert!(c > 0.95, "the parts together are not the mix ({c:.3})");
}

#[test]
fn a_part_out_carries_that_part_and_nothing_else() {
    // solo one part: only its own output sounds
    for k in 0..4 {
        let (_, parts, _) = song(true, |s| s.s.mix[k].s = true, 6.0);
        for (j, p) in parts.iter().enumerate() {
            let loud = rms(&p[96000..]);
            assert!(if j == k { loud > 1e-3 } else { loud < 1e-5 }, "part {k} alone: output {j} is at {loud}");
        }
    }
}

#[test]
fn a_held_key_rings_until_it_is_let_go_and_the_pedal_holds_it() {
    let mut st = Studio::new(SR, 7);
    st.s.slime = false;
    st.s.lead.sus = 0.6;
    st.changed();
    let mut beat = 0.0;
    let on = |at: usize| (0, InEv::NoteOn { at, key: 69, vel: 0.9 });
    let late = |st: &mut Studio, ev: &[(usize, InEv)], beat: &mut f64| { let (l, _, _) = render(st, 3.0, false, 100.0, beat, ev); rms(&l[l.len() - 24000..]) };
    let half = (SR * 1.5) as usize / BLOCK;
    assert!(late(&mut st, &[on(0)], &mut beat) > 0.01, "a held key died");
    assert!(late(&mut st, &[(half, InEv::NoteOff { at: 7, key: 69 })], &mut beat) < 0.001, "a key let go rang on");
    assert!(late(&mut st, &[(0, InEv::Pedal { at: 0, on: true }), on(0), (half, InEv::NoteOff { at: 0, key: 69 })], &mut beat) > 0.01, "the pedal let it go");
    assert!(late(&mut st, &[(half, InEv::Pedal { at: 0, on: false })], &mut beat) < 0.001, "the pedal up, and it rang on");
    // letting go is smooth: no step bigger than the wave's own
    let (l, _, _) = render(&mut st, 1.0, false, 100.0, &mut beat, &[on(0), (40, InEv::NoteOff { at: 100, key: 69 })]);
    let step = |a: &[f32]| a.windows(2).fold(0f32, |m, w| m.max((w[1] - w[0]).abs()));
    let i = 40 * BLOCK + 100;
    assert!(step(&l[i..i + 4000]) <= step(&l[i - 8000..i]) * 1.1, "a click where the key came up");
}

#[test]
fn the_pitch_wheel_bends_two_semitones() {
    let mut st = Studio::new(SR, 7);
    st.s.slime = false;
    st.s.lead.sus = 0.8;
    st.changed();
    let mut beat = 0.0;
    let (l, _, _) = render(&mut st, 2.0, false, 100.0, &mut beat, &[(0, InEv::NoteOn { at: 0, key: 69, vel: 0.9 }), (60, InEv::Bend(1.0))]);
    let cross = |x: &[f32]| x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f64 / (x.len() as f64 / SR);
    let (a, b) = (cross(&l[12000..28000]), cross(&l[l.len() - 24000..]));
    assert!((a - 440.0).abs() < 5.0 && (b - 493.9).abs() < 5.0, "{a} Hz, bent {b} Hz");
}

#[test]
fn a_touch_with_the_daw_stopped_plays_for_a_while_and_then_sleeps() {
    let mut st = Studio::new(SR, 7);
    let mut beat = 0.0;
    render(&mut st, 0.5, false, 100.0, &mut beat, &[]);
    assert!(st.tap(CX, CY));
    let (l, _, m) = render(&mut st, 8.0, false, 100.0, &mut beat, &[]);
    let notes = m.iter().filter(|e| e.1.on).count();
    assert!(rms(&l) > 1e-3 && notes >= 2, "{notes} notes from a tap");
    assert!(m.iter().all(|e| e.1.ch == CH_MEL), "the band played with the DAW stopped");
    assert!(st.tank.balls().len() <= 1, "the slime added notes of its own");
    render(&mut st, 12.0, false, 100.0, &mut beat, &[]);
    assert!(st.asleep() && st.tank.balls().is_empty(), "still going long after the last touch");
}

#[test]
fn a_loop_in_the_daw_keeps_the_notes_in_order_and_in_the_bar() {
    let mut st = Studio::new(SR, 7);
    let mut beat = 0.0;
    render(&mut st, 6.0, true, 120.0, &mut beat, &[]);
    let a: Vec<Played> = st.played.drain(..).collect();
    let at = st.take;
    beat = 5.0; // the DAW loops back into bar 2
    render(&mut st, 3.0, true, 120.0, &mut beat, &[]);
    let b: Vec<Played> = st.played.drain(..).collect();
    assert!(a.len() > 20 && b.len() > 10);
    assert!(b[0].take >= at - 1e-6 && st.take > at, "the take went back in time");
    assert!(((st.take - beat) / 4.0 - ((st.take - beat) / 4.0).round()).abs() < 1e-6, "the take lost its place in the bar");
}

/// zero crossings a second
fn hz_of(x: &[f32]) -> f64 {
    x.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count() as f64 / (x.len() as f64 / SR)
}

#[test]
fn a_key_struck_with_the_wheel_held_is_bent_from_the_start() {
    let mut st = Studio::new(SR, 7);
    st.s.slime = false;
    st.s.lead.sus = 0.8;
    st.changed();
    let (l, _, _) = render(&mut st, 1.0, false, 100.0, &mut 0.0, &[(0, InEv::Bend(1.0)), (10, InEv::NoteOn { at: 0, key: 69, vel: 0.9 })]);
    let f = hz_of(&l[l.len() - 24000..]);
    assert!((f - 493.9).abs() < 5.0, "{f} Hz");
}

#[test]
fn a_pedal_full_of_notes_leaves_room_for_the_tank_and_keeps_the_newest() {
    let mut st = Studio::new(SR, 7);
    st.s.slime = false;
    st.s.lead.sus = 0.6;
    st.changed();
    let mut beat = 0.0;
    let mut ev = vec![(0, InEv::Pedal { at: 0, on: true })];
    for k in 0..NLEAD { ev.push((k, InEv::NoteOn { at: 0, key: 30 + k as u8, vel: 0.5 })); ev.push((k, InEv::NoteOff { at: 1, key: 30 + k as u8 })); }
    render(&mut st, 1.0, false, 100.0, &mut beat, &ev);
    st.wall_hit = None;
    st.play_lead(0.0, 100.0, 0.5, None, true, st.now, 0.0);
    assert!(st.midi_q.iter().any(|e| e.1 == CH_MEL && e.4), "the pedal silenced the tank");
    render(&mut st, 0.2, false, 100.0, &mut beat, &[(0, InEv::NoteOn { at: 0, key: 100, vel: 0.5 }), (3, InEv::NoteOn { at: 0, key: 101, vel: 0.5 })]);
    assert!(st.leads.iter().any(|v| v.on && v.key == 100) && st.leads.iter().any(|v| v.on && v.key == 101), "a new key cut the last one off");
    render(&mut st, 6.0, false, 100.0, &mut beat, &[(0, InEv::AllOff { at: 0 })]);
    assert!(st.asleep(), "all notes off left something on");
}

#[test]
fn a_loop_a_sample_off_the_bar_line_adds_no_empty_bar() {
    // (110 bpm: a block is no round part of a beat, so the DAW wraps mid-bar-line, as it does)
    let mut st = Studio::new(SR, 7);
    let mut beat = 0.0;
    let per = BLOCK as f64 / SR * 110.0 / 60.0;
    let blocks = (8.0 / per).ceil() as usize;
    for _ in 0..4 {
        render(&mut st, blocks as f64 * BLOCK as f64 / SR + 1e-9, true, 110.0, &mut beat, &[]);
        beat = 0.0;
    }
    render(&mut st, 0.1, true, 110.0, &mut beat, &[]);
    assert!((st.take - 32.0).abs() < 0.5, "four turns of a two-bar loop took {} beats", st.take);
}

#[test]
fn a_note_that_ends_after_the_stop_ends_in_the_take_and_the_tank_stops_with_the_daw() {
    let mut st = Studio::new(SR, 7);
    let mut beat = 0.0;
    render(&mut st, 0.3, false, 100.0, &mut beat, &[]);
    st.tap(CX, CY);
    render(&mut st, 4.0, true, 100.0, &mut beat, &[]);
    render(&mut st, 0.5, false, 100.0, &mut beat, &[]);
    assert!(!st.free_was, "a tap from before play kept the tank going after stop");
    let (on, off) = (st.played.iter().filter(|p| p.on).count(), st.played.iter().filter(|p| !p.on).count());
    assert!(on > 10 && on == off, "{on} notes began, {off} ended");
}

#[test]
fn no_part_goes_over_full_scale_whatever_the_song() {
    for seed in [3, 6, 7] {
        let mut st = Studio::new(SR, seed);
        st.s.split = true;
        st.changed();
        let (mut l, mut r, mut out, mut beat, mut pk) = (vec![0f32; BLOCK], vec![0f32; BLOCK], vec![], 0.0, 0f32);
        for _ in 0..(24.0 * SR) as usize / BLOCK {
            out.clear();
            st.process(&Transport { playing: true, bpm: 100.0, beat, ..Transport::default() }, &[], &mut l, &mut r, &mut out);
            beat += BLOCK as f64 / SR * 100.0 / 60.0;
            pk = st.stems.iter().flatten().flat_map(|s| s[..BLOCK].iter()).fold(pk, |m, v| m.max(v.abs()));
        }
        assert!(pk > 0.5 && pk < 1.0, "seed {seed}: a part peaks at {pk}");
    }
}
