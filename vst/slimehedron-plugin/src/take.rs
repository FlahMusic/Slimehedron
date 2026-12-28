//! What was just played, as MIDI a person can drag into the DAW (ADR 0024): the audio thread leaves every note here, and the
//! last bars of one part, or of all four, become a standard MIDI file when the window asks.

use slimehedron_core::studio::{Played, CH_BASS, CH_CHORD, CH_DRUM, CH_MEL};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

/// the bars a file holds at most
pub const BARS: f64 = 8.0;
const PPQ: f64 = 480.0;
/// notes kept: the busiest song is about 60 events a bar and part, so this is far past eight bars
const KEEP: usize = 8192;
/// a drummer's early hit belongs to the bar it leads into (beats)
const EARLY: f64 = 0.07;

/// (name, the part's channel in the engine, its channel in the file: drums on 10, where every drum kit listens)
pub const PARTS: [(&str, u8, u8); 4] = [("melody", CH_MEL, 0), ("drums", CH_DRUM, 9), ("bass", CH_BASS, 1), ("chords", CH_CHORD, 2)];

#[derive(Debug)]
pub struct Take {
    notes: VecDeque<Played>,
    pub now: f64,
    pub bpm: f64,
    pub meter: (u32, u32),
}
impl Default for Take {
    fn default() -> Take {
        Take { notes: VecDeque::with_capacity(KEEP), now: 0.0, bpm: 120.0, meter: (4, 4) }
    }
}

fn varlen(mut v: u32, o: &mut Vec<u8>) {
    let mut b = [0u8; 5];
    let mut n = 0;
    loop {
        b[n] = (v & 0x7F) as u8;
        n += 1;
        v >>= 7;
        if v == 0 { break; }
    }
    for i in (0..n).rev() { o.push(b[i] | if i > 0 { 0x80 } else { 0 }); }
}
fn track(name: &str, mut ev: Vec<(u32, u8, Vec<u8>)>, end: u32) -> Vec<u8> {
    ev.sort_by_key(|e| (e.0, e.1)); // at one tick: the settings, then the note-offs, then the note-ons
    let mut b = vec![0, 0xFF, 3, name.len() as u8];
    b.extend_from_slice(name.as_bytes());
    let mut at = 0;
    for (t, _, m) in ev {
        varlen(t - at, &mut b);
        b.extend(m);
        at = t;
    }
    varlen(end.saturating_sub(at), &mut b);
    b.extend([0xFF, 0x2F, 0]);
    let mut o = b"MTrk".to_vec();
    o.extend((b.len() as u32).to_be_bytes());
    o.extend(b);
    o
}

impl Take {
    /// The audio thread's hand-over after a block (never allocates: the oldest go).
    pub fn add(&mut self, notes: impl Iterator<Item = Played>, now: f64, bpm: f64, meter: (u32, u32)) {
        if now < self.now - 1.0 { self.notes.clear(); } // the engine started over: its count did too
        for n in notes {
            if self.notes.len() == KEEP { self.notes.pop_front(); }
            self.notes.push_back(n);
        }
        (self.now, self.bpm, self.meter) = (now, bpm, meter);
    }
    fn bar(&self) -> f64 { (self.meter.0.max(1) as f64 * 4.0 / self.meter.1.max(1) as f64).max(0.25) }
    /// The beats a file covers: the last whole bars, eight at most (the first bar, unfinished, when there is no other).
    pub fn span(&self) -> (f64, f64) {
        let len = self.bar();
        let whole = (self.now / len + 1e-6).floor() * len;
        let end = if whole < len { len } else { whole };
        ((end - BARS * len).max(0.0), end)
    }
    /// One part's notes in the span: (start, length, key, loudness), beats from the span's start.
    pub fn notes(&self, part: u8) -> Vec<(f64, f64, u8, u8)> {
        let (from, to) = self.span();
        let mut out: Vec<(f64, f64, u8, u8)> = vec![];
        let mut open: Vec<(f64, usize)> = vec![]; // (exact key, its note in `out`)
        for n in self.notes.iter().filter(|n| n.part == part) {
            let close = |open: &mut Vec<(f64, usize)>, out: &mut Vec<(f64, f64, u8, u8)>| {
                if let Some(i) = open.iter().position(|o| o.0 == n.key) {
                    let k = open.remove(i).1;
                    out[k].1 = (n.take.min(to) - from - out[k].0).max(0.02);
                }
            };
            if n.on {
                if n.take < from - EARLY || n.take >= to - EARLY { continue; }
                close(&mut open, &mut out); // the same key again before it ended
                open.push((n.key, out.len()));
                out.push(((n.take - from).max(0.0), to - n.take, n.key.round().clamp(0.0, 127.0) as u8, n.vel.clamp(1, 127)));
            } else {
                close(&mut open, &mut out);
            }
        }
        out
    }
    /// A standard MIDI file of one part, or of all four on a track each. None: nothing was played.
    pub fn midi(&self, part: Option<&str>) -> Option<Vec<u8>> {
        let (from, to) = self.span();
        let end = ((to - from) * PPQ).round() as u32;
        let us = (60e6 / self.bpm.clamp(20.0, 400.0)).round() as u32;
        let den = (self.meter.1.max(1) as f64).log2().round() as u8;
        let head: Vec<(u32, u8, Vec<u8>)> = vec![
            (0, 0, vec![0xFF, 0x51, 3, (us >> 16) as u8, (us >> 8) as u8, us as u8]),
            (0, 0, vec![0xFF, 0x58, 4, self.meter.0.clamp(1, 255) as u8, den, 24, 8]),
        ];
        let mut tracks: Vec<Vec<u8>> = vec![];
        for (name, ch, out) in PARTS.iter().filter(|p| part.is_none_or(|w| w == p.0)) {
            let notes = self.notes(*ch);
            if notes.is_empty() { continue; }
            // one part is a file with one track: the tempo sits in it (a DAW drops it as one clip)
            let mut ev = if part.is_some() { head.clone() } else { vec![] };
            for (t, d, k, v) in notes {
                let a = (t * PPQ).round() as u32;
                let b = (((t + d) * PPQ).round() as u32).clamp(a + 1, end.max(a + 1));
                ev.push((a, 2, vec![0x90 | out, k, v]));
                ev.push((b, 1, vec![0x80 | out, k, 0]));
            }
            tracks.push(track(name, ev, end));
        }
        if tracks.is_empty() { return None; }
        if part.is_none() { tracks.insert(0, track("Slimehedron", head, end)); }
        let mut o = b"MThd\0\0\0\x06".to_vec();
        o.extend((if part.is_some() { 0u16 } else { 1 }).to_be_bytes());
        o.extend((tracks.len() as u16).to_be_bytes());
        o.extend((PPQ as u16).to_be_bytes());
        for t in tracks { o.extend(t); }
        Some(o)
    }
    /// The file on disk, named for what it is. The newest 60 are kept.
    pub fn write(&self, part: Option<&str>, dir: &Path) -> Option<PathBuf> {
        let bytes = self.midi(part)?;
        std::fs::create_dir_all(dir).ok()?;
        let mut old: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(dir).ok()?.flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "mid"))
            .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
        old.sort();
        for (_, p) in old.iter().take(old.len().saturating_sub(59)) { let _ = std::fs::remove_file(p); }
        let stem = format!("slimehedron {} {} bpm", part.unwrap_or("band"), self.bpm.round());
        let path = (1..10000).map(|k| dir.join(format!("{stem} {k}.mid"))).find(|p| !p.exists())?;
        std::fs::write(&path, bytes).ok()?;
        Some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(take: f64, part: u8, key: f64, vel: u8) -> Played { Played { take, part, key, vel, on: vel > 0 } }

    /// reads a file back: (name, [(tick, status, key, vel)]) a track
    fn read(b: &[u8]) -> Vec<(String, Vec<(u32, u8, u8, u8)>, u32)> {
        assert_eq!(&b[..8], b"MThd\0\0\0\x06");
        let mut out = vec![];
        let mut i = 14;
        while i < b.len() {
            assert_eq!(&b[i..i + 4], b"MTrk");
            let len = u32::from_be_bytes(b[i + 4..i + 8].try_into().unwrap()) as usize;
            let (mut j, stop) = (i + 8, i + 8 + len);
            let (mut t, mut name, mut ev) = (0u32, String::new(), vec![]);
            while j < stop {
                let mut d = 0u32;
                loop { let x = b[j]; j += 1; d = d << 7 | (x & 0x7F) as u32; if x < 0x80 { break; } }
                t += d;
                if b[j] == 0xFF {
                    let n = b[j + 2] as usize;
                    if b[j + 1] == 3 { name = String::from_utf8(b[j + 3..j + 3 + n].to_vec()).unwrap(); }
                    j += 3 + n;
                } else { ev.push((t, b[j], b[j + 1], b[j + 2])); j += 3; }
            }
            assert_eq!(j, stop, "a track's length is wrong");
            out.push((name, ev, t));
            i = stop;
        }
        assert_eq!(out.len(), u16::from_be_bytes([b[10], b[11]]) as usize);
        out
    }

    #[test]
    fn the_last_eight_bars_come_out_as_a_midi_file() {
        let mut k = Take::default();
        let mut n = vec![];
        for bar in 0..11 {
            let t = bar as f64 * 4.0;
            n.push(p(t - if bar > 0 { 0.03 } else { 0.0 }, CH_DRUM, 36.0, 100)); // the kick, a hair early
            n.push(p(t + 0.2, CH_DRUM, 36.0, 0));
            n.push(p(t + 1.0, CH_BASS, 40.4, 90));
            n.push(p(t + 3.0, CH_BASS, 40.4, 0));
        }
        n.push(p(39.0, CH_MEL, 72.0, 80)); // still held when the bar ends
        n.push(p(43.5, CH_MEL, 74.0, 80)); // in the unfinished bar
        k.add(n.into_iter(), 43.7, 100.0, (4, 4));
        assert_eq!(k.span(), (8.0, 40.0));
        let drums = read(&k.midi(Some("drums")).unwrap());
        assert_eq!(drums.len(), 1);
        let on: Vec<_> = drums[0].1.iter().filter(|e| e.1 & 0xF0 == 0x90).collect();
        assert_eq!(on.len(), 8, "{on:?}");
        assert_eq!((on[0].0, on[0].1, on[0].2), (0, 0x99, 36), "the first kick is on beat 1, on the drum channel");
        assert!((on[1].0 as f64 - (4.0 - 0.03) * 480.0).abs() < 2.0, "the drummer's own timing is gone");
        assert_eq!(drums[0].2, 8 * 4 * 480, "the clip is not eight bars long");
        let all = read(&k.midi(None).unwrap());
        assert_eq!(all.iter().map(|t| t.0.as_str()).collect::<Vec<_>>(), ["Slimehedron", "melody", "drums", "bass"], "chords played nothing: no empty track");
        assert_eq!(all[1].1, vec![(31 * 480, 0x90, 72, 80), (32 * 480, 0x80, 72, 0)], "a held note ends with the clip");
        assert_eq!(all[3].1[0], (480, 0x91, 40, 90));
        // every note that starts ends
        for t in &all { assert_eq!(t.1.iter().filter(|e| e.1 & 0xF0 == 0x90).count(), t.1.iter().filter(|e| e.1 & 0xF0 == 0x80).count()); }
        assert!(k.midi(Some("chords")).is_none());
        assert!(Take::default().midi(None).is_none());
    }

    #[test]
    fn a_file_is_written_and_old_ones_go() {
        let dir = std::env::temp_dir().join(format!("slime-take-{}", std::process::id()));
        let mut k = Take::default();
        k.add([p(0.0, CH_BASS, 40.0, 90), p(1.0, CH_BASS, 40.0, 0)].into_iter(), 2.0, 97.6, (6, 8));
        assert_eq!(k.span(), (0.0, 3.0));
        for _ in 0..70 { assert!(k.write(Some("bass"), &dir).unwrap().exists()); }
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 60);
        assert!(k.write(None, &dir).unwrap().file_name().unwrap().to_str().unwrap().starts_with("slimehedron band 98 bpm"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
