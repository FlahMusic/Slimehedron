//! Writes what the window would be served (meta, kits, a state after 6 s of play) into a folder, for checking the
//! page in a browser: cargo run --release --example dump_ui -- <folder>
use slimehedron_core::studio::{Studio, Transport, View};
use slimehedron_plugin::gui::{frame_json, kits_json, meta_json, params_json, scales_json, state_json};
use slimehedron_plugin::shared::Shared;
fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let sh = Shared::new();
    let mut st = Studio::new(48000.0, 3);
    if let Some(k) = std::env::args().nth(2).and_then(|v| v.parse::<u8>().ok()) {
        st.s.solid = k;
        st.changed();
    }
    if let Some(k) = std::env::args().nth(3).and_then(|v| v.parse::<u8>().ok()) {
        st.s.space = k;
        st.changed();
    }
    if let Some(k) = std::env::args().nth(4).and_then(|v| v.parse::<u8>().ok()) {
        st.s.imp = k;
        st.changed();
    }
    // DUMP_DRAW: a file with a drawing's line (doodle.js's sums, `poly/ratios/modes/scale/ink`)
    if let Some(d) = std::env::var("DUMP_DRAW").ok().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| sh.take_drawing(t.trim())) {
        sh.extra.lock().unwrap().drawing = Some(d.clone());
        sh.set(slimehedron_plugin::params::by_id(84).unwrap().0, 1.0);
        st.s.drawing = Some(d);
        st.s.draw_on = true;
        st.changed();
    }
    let (mut l, mut r) = (vec![0f32; 512], vec![0f32; 512]);
    let mut out = vec![];
    let mut beat = 0.0;
    let secs: f64 = std::env::var("DUMP_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(6.0);
    for _ in 0..(secs * 48000.0 / 512.0) as usize {
        out.clear();
        st.process(&Transport { playing: true, bpm: 100.0, beat, tsig_num: 4, tsig_den: 4, bar_beat: f64::NAN, bar_no: 0 }, &[], &mut l, &mut r, &mut out);
        beat += 512.0 / 48000.0 * 100.0 / 60.0;
    }
    let mut v = View::default();
    st.view(&mut v);
    *sh.view.lock().unwrap() = v;
    std::fs::write(format!("{}/state.json", dir), state_json(&sh)).unwrap();
    std::fs::write(format!("{}/meta.json", dir), meta_json()).unwrap();
    std::fs::write(format!("{}/frame.json", dir), frame_json(&sh)).unwrap();
    std::fs::write(format!("{}/params.json", dir), params_json(&sh)).unwrap();
    std::fs::write(format!("{}/kits.json", dir), kits_json()).unwrap();
    std::fs::write(format!("{}/scales.json", dir), scales_json()).unwrap();
    println!("wrote {}/state.json meta.json kits.json frame.json params.json scales.json", dir);
}
