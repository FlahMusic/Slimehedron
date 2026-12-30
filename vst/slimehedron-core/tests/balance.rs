//! The mix's balance (mix pass 2026-12-30): the band is heard next to the melody, and the low mids do not pile up.
use slimehedron_core::studio::{Studio, Transport, BASS, DRUMS, MEL};
const SR: f64 = 48000.0;
fn go(solo: Option<usize>, kit: usize) -> Vec<f64> {
    let mut st = Studio::new(SR, 7);
    st.s.kit = kit;
    if let Some(p) = solo { for k in 0..4 { st.s.mix[k].m = k != p; } }
    st.changed();
    let (mut l, mut r, mut all) = (vec![0f32; 512], vec![0f32; 512], vec![]);
    for b in 0..(14.0 * SR / 512.0) as usize {
        let t = b as f64 * 512.0 / SR;
        st.process(&Transport { playing: true, bpm: 100.0, beat: t * 100.0 / 60.0, ..Default::default() }, &[], &mut l, &mut r, &mut vec![]);
        if t >= 4.0 { all.extend(l.iter().zip(&r).map(|(a, b)| (*a + *b) as f64 / 2.0)); }
    }
    all
}
/// how loud a band is (two gentle filters, each way)
fn band(x: &[f64], lo: f64, hi: f64) -> f64 {
    use slimehedron_core::web::{Biq, BqType};
    let mut f = [Biq::new(SR, BqType::Highpass, lo, -3.0), Biq::new(SR, BqType::Highpass, lo, -3.0), Biq::new(SR, BqType::Lowpass, hi, -3.0), Biq::new(SR, BqType::Lowpass, hi, -3.0)];
    let e: f64 = x.iter().map(|v| { let mut y = *v; for g in f.iter_mut() { y = g.tick(y, 0.0); } y * y }).sum();
    10.0 * (e / x.len() as f64).log10()
}
#[test]
fn the_band_is_heard_next_to_the_melody() {
    // (the least the drums may be: pop, disco, and jazz, which sits further under on purpose)
    for (kit, least) in [(0, -9.0), (2, -10.0), (4, -14.0)] {
        let (all, mel, bass, drums) = (go(None, kit), go(Some(MEL), kit), go(Some(BASS), kit), go(Some(DRUMS), kit));
        let full = |x: &[f64]| band(x, 30.0, 16000.0);
        let (b, d) = (full(&bass) - full(&mel), full(&drums) - full(&mel));
        let mud = band(&all, 200.0, 500.0) - band(&all, 2000.0, 5000.0);
        println!("kit {kit}: bass {b:+.1} dB and drums {d:+.1} dB against the melody; 200-500 Hz over 2-5 kHz {mud:+.1} dB");
        assert!(b > -7.0 && b < -2.0, "bass {b}");
        assert!(d > least && d < -5.0, "drums {d}");
        assert!(mud < LIMIT, "muddy: {mud}");
    }
}
const LIMIT: f64 = 19.0;
