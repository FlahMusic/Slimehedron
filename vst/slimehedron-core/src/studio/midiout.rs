//! MIDI out with every note's exact pitch. Three ways, picked by ``Settings::midi_tune``:
//!
//! - **rounded** (0): each note on its nearest key, every part on its own channel (melody 1, drums 2, bass 3, chords 4).
//!   Microtonal scales come out bent to the piano.
//! - **MPE** (1): MIDI Polyphonic Expression (MMA RP-053): a lower zone, manager channel 1, member channels 2..15; each
//!   pitched note gets a member channel to itself and a pitch bend ahead of its note-on, so an MPE synth plays it exact
//!   (+-48 semitones a bend by default, the spec's own default: 0.59 cents a step). The drums stay plain, on channel 16.
//!   The zone (RPN 6) and the bend range (RPN 0) are sent when MPE is switched on and every time the DAW starts playing,
//!   so a recording of it holds them.
//! - **MTS-ESP** (2): the notes stay plain on their part's channel; each note-on carries its exact frequency (`hz`) and
//!   the plugin tunes that key to it through ODDSound's MTS-ESP (the plugin is the tuning master), so any MTS-ESP synth
//!   (Surge XT, Vital, Pigments, u-he, ...) plays it exact. Keys are handed out per part so two different pitches never
//!   share one key at the same time (31-EDO has more notes than the piano has keys near them).

use super::OutEv;

pub const MODES: [&str; 3] = ["rounded", "MPE", "MTS-ESP"];
pub const MPE_FIRST: u8 = 2;
pub const MPE_LAST: u8 = 15;
pub const MPE_DRUMS: u8 = 16;
const NMEMBER: usize = (MPE_LAST - MPE_FIRST + 1) as usize;

#[derive(Clone, Copy, Debug)]
struct Member {
    on: bool,
    part: u8,
    keyf: f64,
    key: u8,
    last: u64,
}

#[derive(Clone, Copy, Debug)]
struct Key {
    keyf: f64,
    n: u16,
    last: u64,
}

#[derive(Clone, Debug)]
pub struct MidiOut {
    pub mode: u8,
    pub range: u8,
    mpe: [Member; NMEMBER],
    /// per pitched part (melody, bass, chords): what each key is tuned to and how many notes hold it
    mts: Vec<[Key; 128]>,
    clock: u64,
}

pub fn hz(keyf: f64) -> f64 {
    440.0 * 2f64.powf((keyf - 69.0) / 12.0)
}

fn ev(at: usize, ch: u8, key: u8, vel: u8, on: bool, hz: f32) -> OutEv {
    OutEv { at, ch, key, vel, on, hz, raw: None }
}
fn raw(at: usize, m: [u8; 3]) -> OutEv {
    OutEv { at, ch: (m[0] & 0x0F) + 1, key: 0, vel: 0, on: false, hz: 0.0, raw: Some(m) }
}

impl Default for MidiOut {
    fn default() -> Self {
        MidiOut {
            mode: 0,
            range: 48,
            mpe: [Member { on: false, part: 0, keyf: 0.0, key: 0, last: 0 }; NMEMBER],
            mts: vec![[Key { keyf: f64::NAN, n: 0, last: 0 }; 128]; 3],
            clock: 0,
        }
    }
}

impl MidiOut {
    fn part_index(ch: u8) -> Option<usize> {
        match ch {
            super::CH_MEL => Some(0),
            super::CH_BASS => Some(1),
            super::CH_CHORD => Some(2),
            _ => None,
        }
    }
    /// A new way (or a new bend range): every note off everywhere first, then the MPE zone if that is the new way.
    pub fn switch(&mut self, mode: u8, range: u8, at: usize, out: &mut Vec<OutEv>) {
        if mode == self.mode && range == self.range {
            return;
        }
        for ch in 0..16u8 {
            out.push(raw(at, [0xB0 | ch, 123, 0]));
        }
        let keep = (mode.min(2), range.clamp(1, 96));
        *self = MidiOut::default();
        self.mode = keep.0;
        self.range = keep.1;
        self.configure(at, out);
    }
    /// The MPE zone and bend range (MPE only): the manager's MCM, then each member's RPN 0, each closed with RPN null.
    pub fn configure(&mut self, at: usize, out: &mut Vec<OutEv>) {
        if self.mode != 1 {
            return;
        }
        let mgr = 0xB0;
        for m in [[mgr, 101, 0], [mgr, 100, 6], [mgr, 6, NMEMBER as u8], [mgr, 101, 127], [mgr, 100, 127]] {
            out.push(raw(at, m));
        }
        for ch in MPE_FIRST..=MPE_LAST {
            let c = 0xB0 | (ch - 1);
            for m in [[c, 101, 0], [c, 100, 0], [c, 6, self.range], [c, 38, 0], [c, 101, 127], [c, 100, 127]] {
                out.push(raw(at, m));
            }
        }
    }
    /// One note of a part (`ch`: 1 melody, 2 drums, 3 bass, 4 chords) at its exact key (69.0 = A440; 69.5 = a quarter
    /// tone up). A note-off is matched to its note-on by part and exact key.
    pub fn note(&mut self, at: usize, ch: u8, keyf: f64, vel: u8, on: bool, out: &mut Vec<OutEv>) {
        self.clock += 1;
        let keyf = keyf.clamp(0.0, 127.0);
        let near = keyf.round() as u8;
        let part = Self::part_index(ch);
        match (self.mode, part) {
            (1, Some(_)) => {
                if on {
                    // a member channel of its own: a free one, the one free longest; else the oldest note gives its up
                    let mut pick = 0;
                    let mut best = (true, u64::MAX);
                    for (i, m) in self.mpe.iter().enumerate() {
                        let k = (m.on, m.last);
                        if k < best {
                            best = k;
                            pick = i;
                        }
                    }
                    let mch = MPE_FIRST + pick as u8;
                    if self.mpe[pick].on {
                        out.push(ev(at, mch, self.mpe[pick].key, 0, false, 0.0));
                    }
                    let bend = (8192.0 + (keyf - near as f64) / self.range as f64 * 8192.0).round().clamp(0.0, 16383.0) as u16;
                    out.push(raw(at, [0xE0 | (mch - 1), (bend & 0x7F) as u8, (bend >> 7) as u8]));
                    out.push(ev(at, mch, near, vel, true, hz(keyf) as f32));
                    self.mpe[pick] = Member { on: true, part: ch, keyf, key: near, last: self.clock };
                } else if let Some(i) = self.mpe.iter().position(|m| m.on && m.part == ch && m.keyf == keyf) {
                    let m = &mut self.mpe[i];
                    m.on = false;
                    m.last = self.clock;
                    out.push(ev(at, MPE_FIRST + i as u8, m.key, 0, false, 0.0));
                }
            }
            (1, None) => out.push(ev(at, MPE_DRUMS, near, vel, on, 0.0)),
            (2, Some(p)) => {
                let keys = &mut self.mts[p];
                if on {
                    // the nearest key that is free or already tuned to this pitch; none within an octave: the nearest
                    let mut pick = None;
                    'search: for d in 0..=12i32 {
                        for k in [near as i32 + d, near as i32 - d] {
                            if !(0..128).contains(&k) {
                                continue;
                            }
                            let s = keys[k as usize];
                            if s.n == 0 || (s.keyf - keyf).abs() < 1e-9 {
                                pick = Some(k as usize);
                                break 'search;
                            }
                        }
                    }
                    let k = pick.unwrap_or(near as usize);
                    let s = &mut keys[k];
                    if (s.keyf - keyf).abs() >= 1e-9 {
                        s.n = 0;
                    }
                    s.keyf = keyf;
                    s.n += 1;
                    s.last = self.clock;
                    out.push(ev(at, ch, k as u8, vel, true, hz(keyf) as f32));
                } else if let Some(k) = (0..128).find(|&k| keys[k].n > 0 && keys[k].keyf == keyf) {
                    keys[k].n -= 1;
                    out.push(ev(at, ch, k as u8, 0, false, 0.0));
                }
            }
            _ => out.push(ev(at, ch, near, vel, on, if on && part.is_some() { hz(keyf) as f32 } else { 0.0 })),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// what a receiver hears: (channel, sounding pitch in keys) for each note-on, from the bends it was sent
    fn hear(evs: &[OutEv], range: f64) -> Vec<(u8, f64)> {
        let mut bend = [0.0f64; 17];
        let mut v = vec![];
        for e in evs {
            match e.raw {
                Some([s, l, m]) if s & 0xF0 == 0xE0 => bend[((s & 0x0F) + 1) as usize] = ((((m as u16) << 7) | l as u16) as f64 - 8192.0) / 8192.0 * range,
                Some(_) => {}
                None if e.on => v.push((e.ch, e.key as f64 + bend[e.ch as usize])),
                None => {}
            }
        }
        v
    }
    #[test]
    fn mpe_plays_quarter_tones_exact_each_on_its_own_channel() {
        let mut m = MidiOut::default();
        let mut out = vec![];
        m.switch(1, 48, 0, &mut out);
        // the zone: MCM on channel 1 (RPN 6 = 14 members), each member's bend range 48
        assert!(out.windows(3).any(|w| w[0].raw == Some([0xB0, 101, 0]) && w[1].raw == Some([0xB0, 100, 6]) && w[2].raw == Some([0xB0, 6, 14])));
        assert!(out.iter().any(|e| e.raw == Some([0xB0 | 14, 6, 48])), "member 15 bend range");
        out.clear();
        let chord = [60.0, 60.5, 61.0, 62.25, 55.13];
        for k in chord {
            m.note(0, super::super::CH_CHORD, k, 90, true, &mut out);
        }
        m.note(0, super::super::CH_DRUM, 36.0, 100, true, &mut out);
        let h = hear(&out, 48.0);
        let pitched: Vec<_> = h.iter().filter(|(c, _)| *c != MPE_DRUMS).collect();
        assert_eq!(pitched.len(), 5);
        for (k, (c, p)) in chord.iter().zip(&pitched) {
            assert!((p - k).abs() * 100.0 < 0.6, "{} came out {} ({} cents off)", k, p, (p - k) * 100.0);
            assert!((MPE_FIRST..=MPE_LAST).contains(c));
        }
        let chs: Vec<u8> = pitched.iter().map(|(c, _)| *c).collect();
        let mut uniq = chs.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(uniq.len(), 5, "two notes shared a member channel");
        assert!(h.iter().any(|&(c, p)| c == MPE_DRUMS && p == 36.0), "the kick is not plain on 16");
        // the note-offs land on the channels their notes went to
        out.clear();
        for k in chord {
            m.note(0, super::super::CH_CHORD, k, 0, false, &mut out);
        }
        let offs: Vec<u8> = out.iter().filter(|e| e.raw.is_none() && !e.on).map(|e| e.ch).collect();
        assert_eq!(offs, chs);
    }
    #[test]
    fn mts_gives_two_close_pitches_two_keys_and_their_exact_hz() {
        let mut m = MidiOut::default();
        let mut out = vec![];
        m.switch(2, 48, 0, &mut out);
        out.clear();
        // 31-EDO: 0 and 38.7 cents both round to the same key
        let (a, b) = (60.0, 60.387);
        m.note(0, super::super::CH_MEL, a, 90, true, &mut out);
        m.note(0, super::super::CH_MEL, b, 90, true, &mut out);
        let ons: Vec<OutEv> = out.iter().filter(|e| e.on).copied().collect();
        assert_eq!(ons.len(), 2);
        assert_ne!(ons[0].key, ons[1].key, "two pitches on one key");
        assert!((ons[0].hz as f64 - hz(a)).abs() < 1e-3 && (ons[1].hz as f64 - hz(b)).abs() < 1e-3);
        assert!(ons.iter().all(|e| e.ch == super::super::CH_MEL), "the part left its channel");
        // its note-off finds the key it was given
        out.clear();
        m.note(0, super::super::CH_MEL, b, 0, false, &mut out);
        assert_eq!(out[0].key, ons[1].key);
    }
    #[test]
    fn rounded_is_the_old_behaviour() {
        let mut m = MidiOut::default();
        let mut out = vec![];
        m.note(5, super::super::CH_BASS, 47.6, 80, true, &mut out);
        assert_eq!((out[0].at, out[0].ch, out[0].key, out[0].vel, out[0].on), (5, 3, 48, 80, true));
        assert!(out.iter().all(|e| e.raw.is_none()));
    }
}
