//! The whole mix as people hear it, to wav, with no window: for measuring and for listening.
//!   cargo run --release -p slimehedron-core --example clips -- <folder> [grid]
//! The seven moods' bands, the rest at the plugin's start settings (15 s after 4 s of running in); `grid`: every key and nine scales, 8 s each.
use slimehedron_core::{music::scales::SCALES, studio::{Settings, Studio, Transport}};
use std::io::Write;
const SR: f64 = 48000.0;
fn go(secs: f64, bpm: f64, seed: u64, set: &dyn Fn(&mut Settings)) -> Vec<f32> {
    let mut st = Studio::new(SR, seed);
    set(&mut st.s);
    st.changed();
    let (mut l, mut r, mut all) = (vec![0f32; 512], vec![0f32; 512], vec![]);
    for b in 0..((secs + 4.0) * SR / 512.0) as usize {
        let beat = b as f64 * 512.0 / SR * bpm / 60.0;
        st.process(&Transport { playing: true, bpm, beat, ..Default::default() }, &[], &mut l, &mut r, &mut vec![]);
        if b as f64 * 512.0 / SR >= 4.0 { for i in 0..512 { all.push(l[i]); all.push(r[i]); } }
    }
    all
}
fn wav(path: &str, x: &[f32]) {
    let mut f = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let n = (x.len() * 4) as u32;
    f.write_all(b"RIFF").unwrap(); f.write_all(&(36 + n).to_le_bytes()).unwrap(); f.write_all(b"WAVEfmt \x10\0\0\0\x03\0\x02\0").unwrap();
    f.write_all(&(SR as u32).to_le_bytes()).unwrap(); f.write_all(&(SR as u32 * 8).to_le_bytes()).unwrap(); f.write_all(&[8, 0, 32, 0]).unwrap();
    f.write_all(b"data").unwrap(); f.write_all(&n.to_le_bytes()).unwrap();
    for v in x { f.write_all(&v.to_le_bytes()).unwrap(); }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sc = |id: &str| SCALES.iter().position(|s| s.id == id).unwrap_or_else(|| panic!("no scale {id}"));
    if a.get(2).is_some() {
        std::thread::scope(|t| for id in ["major", "minor", "dorian", "phrygian", "lydian", "mixolydian", "harmMin", "pentaMaj", "pentaMin"] {
            let (a, k) = (&a, SCALES.iter().position(|s| s.id == id));
            let Some(k) = k else { println!("no scale {id}"); continue };
            t.spawn(move || for root in 0..12 { wav(&format!("{}/{id}-{root:02}.wav", a[1]), &go(8.0, 100.0, 3, &|s| { s.scale = k; s.root = 60.0 + root as f64; })); });
        });
        return;
    }
    // SOLO=0..3: the melody, drums, bass or chords alone
    let solo = std::env::var("SOLO").ok().and_then(|v| v.parse::<usize>().ok());
    // (the vibes screen's moods: scale, kit, wave, how busy)
    for (name, scale, kit, wave, x, bpm) in [("sunny", "major", 0, 1, 0.5, 100.0), ("sleepy", "pentaMaj", 3, 0, 0.15, 84.0), ("party", "mixolydian", 2, 2, 0.8, 120.0), ("spooky", "harmMin", 7, 3, 0.35, 96.0),
        ("space", "lydian", 9, 0, 0.3, 90.0), ("rainy", "dorian", 4, 1, 0.3, 88.0), ("game", "pentaMin", 8, 3, 0.75, 128.0)] {
        let k = sc(scale);
        wav(&format!("{}/{name}.wav", a[1]), &go(15.0, bpm, 7, &|s| { s.kit = kit; s.scale = k; s.lead.wave = wave; s.pad_x = x; if let Some(p) = solo { for k in 0..4 { if k != p { s.mix[k].m = true; } } } }));
    }
}
