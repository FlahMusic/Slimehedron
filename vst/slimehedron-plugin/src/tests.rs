//! The test plays host: loads the plugin through clap_entry, as a DAW does, and listens to what comes back.
use super::*;
use clap_sys::audio_buffer::clap_audio_buffer;

const SR: f64 = 48000.0;
const N: usize = 512;

struct Events(Vec<clap_event_note>, Vec<clap_event_param_value>);
unsafe extern "C" fn ev_size(l: *const clap_input_events) -> u32 {
    let e: &Events = &*((*l).ctx as *const Events);
    (e.0.len() + e.1.len()) as u32
}
unsafe extern "C" fn ev_get(l: *const clap_input_events, i: u32) -> *const clap_event_header {
    let e: &Events = &*((*l).ctx as *const Events);
    let i = i as usize;
    if i < e.0.len() {
        &e.0[i].header
    } else {
        &e.1[i - e.0.len()].header
    }
}
struct Out(Vec<(u32, [u8; 3])>, Vec<(u16, u32)>);
unsafe extern "C" fn out_push(l: *const clap_output_events, e: *const clap_event_header) -> bool {
    let o: &mut Out = &mut *((*l).ctx as *mut Out);
    if (*e).type_ == CLAP_EVENT_MIDI {
        let m = &*(e as *const clap_event_midi);
        o.0.push(((*e).time, m.data));
    } else if (*e).type_ == CLAP_EVENT_PARAM_VALUE {
        o.1.push(((*e).type_, (*(e as *const clap_event_param_value)).param_id));
    } else {
        o.1.push(((*e).type_, (*(e as *const clap_event_param_gesture)).param_id));
    }
    true
}
fn note_on(time: u32, key: i16) -> clap_event_note {
    clap_event_note {
        header: clap_event_header { size: std::mem::size_of::<clap_event_note>() as u32, time, space_id: CLAP_CORE_EVENT_SPACE_ID, type_: CLAP_EVENT_NOTE_ON, flags: 0 },
        note_id: -1,
        port_index: 0,
        channel: 0,
        key,
        velocity: 0.8,
    }
}
fn param(id: u32, value: f64) -> clap_event_param_value {
    clap_event_param_value {
        header: clap_event_header { size: std::mem::size_of::<clap_event_param_value>() as u32, time: 0, space_id: CLAP_CORE_EVENT_SPACE_ID, type_: CLAP_EVENT_PARAM_VALUE, flags: 0 },
        param_id: id,
        cookie: ptr::null_mut(),
        note_id: -1,
        port_index: -1,
        channel: -1,
        key: -1,
        value,
    }
}

struct Host {
    p: *const clap_plugin,
}
impl Host {
    fn new() -> Host {
        unsafe {
            let entry = &clap_entry;
            assert!((entry.init.unwrap())(c"".as_ptr()));
            let f = (entry.get_factory.unwrap())(CLAP_PLUGIN_FACTORY_ID.as_ptr()) as *const clap_plugin_factory;
            assert!(!f.is_null());
            assert_eq!(((*f).get_plugin_count.unwrap())(f), 1);
            let d = ((*f).get_plugin_descriptor.unwrap())(f, 0);
            let p = ((*f).create_plugin.unwrap())(f, ptr::null(), (*d).id);
            assert!(!p.is_null());
            assert!(((*p).init.unwrap())(p));
            assert!(((*p).activate.unwrap())(p, SR, 1, N as u32));
            assert!(((*p).start_processing.unwrap())(p));
            Host { p }
        }
    }
    fn ext<T>(&self, id: &CStr) -> &T {
        unsafe { &*(((*self.p).get_extension.unwrap())(self.p, id.as_ptr()) as *const T) }
    }
    /// one block: (left, right, midi out)
    fn block(&self, notes: Vec<clap_event_note>, params: Vec<clap_event_param_value>, tr: Option<clap_event_transport>) -> (Vec<f32>, Vec<f32>, Vec<(u32, [u8; 3])>) {
        unsafe {
            let mut l = vec![0f32; N];
            let mut r = vec![0f32; N];
            let mut evs = Events(notes, params);
            let mut out = Out(vec![], vec![]);
            let in_ev = clap_input_events { ctx: &mut evs as *mut _ as *mut c_void, size: Some(ev_size), get: Some(ev_get) };
            let out_ev = clap_output_events { ctx: &mut out as *mut _ as *mut c_void, try_push: Some(out_push) };
            let mut ch = [l.as_mut_ptr(), r.as_mut_ptr()];
            let mut ab = clap_audio_buffer { data32: ch.as_mut_ptr(), data64: ptr::null_mut(), channel_count: 2, latency: 0, constant_mask: 0 };
            let trp = tr.as_ref().map_or(ptr::null(), |t| t as *const _);
            let pr = clap_process { steady_time: -1, frames_count: N as u32, transport: trp, audio_inputs: ptr::null(), audio_outputs: &mut ab,
                audio_inputs_count: 0, audio_outputs_count: 1, in_events: &in_ev, out_events: &out_ev };
            assert_eq!(((*self.p).process.unwrap())(self.p, &pr), CLAP_PROCESS_CONTINUE);
            (l, r, out.0)
        }
    }
}
impl Drop for Host {
    fn drop(&mut self) {
        unsafe {
            ((*self.p).stop_processing.unwrap())(self.p);
            ((*self.p).deactivate.unwrap())(self.p);
            ((*self.p).destroy.unwrap())(self.p);
        }
    }
}

fn transport(beat: f64, bpm: f64) -> clap_event_transport {
    clap_event_transport {
        header: clap_event_header { size: std::mem::size_of::<clap_event_transport>() as u32, time: 0, space_id: CLAP_CORE_EVENT_SPACE_ID, type_: CLAP_EVENT_TRANSPORT, flags: 0 },
        flags: CLAP_TRANSPORT_HAS_TEMPO | CLAP_TRANSPORT_HAS_BEATS_TIMELINE | CLAP_TRANSPORT_IS_PLAYING | CLAP_TRANSPORT_HAS_TIME_SIGNATURE,
        song_pos_beats: (beat * CLAP_BEATTIME_FACTOR as f64) as i64,
        song_pos_seconds: 0,
        tempo: bpm,
        tempo_inc: 0.0,
        loop_start_beats: 0,
        loop_end_beats: 0,
        loop_start_seconds: 0,
        loop_end_seconds: 0,
        bar_start: 0,
        bar_number: 0,
        tsig_num: 4,
        tsig_denom: 4,
    }
}

fn goertzel(x: &[f32], hz: f64) -> f64 {
    let w = 2.0 * std::f64::consts::PI * hz / SR;
    let c = 2.0 * w.cos();
    let (mut s1, mut s2) = (0.0, 0.0);
    for &v in x {
        let s0 = v as f64 + c * s1 - s2;
        s2 = s1;
        s1 = s0;
    }
    s1 * s1 + s2 * s2 - c * s1 * s2
}

#[test]
fn stopped_with_no_notes_is_silent() {
    let h = Host::new();
    for _ in 0..20 {
        let (l, r, m) = h.block(vec![], vec![], None);
        assert!(l.iter().chain(r.iter()).all(|&v| v == 0.0));
        assert!(m.is_empty());
    }
}

#[test]
fn a_key_sounds_after_the_reported_latency_at_its_pitch() {
    let h = Host::new();
    let lat: &clap_plugin_latency = h.ext(CLAP_EXT_LATENCY);
    let latency = unsafe { (lat.get.unwrap())(h.p) } as usize;
    assert!(latency > 0 && latency < 2000, "latency {}", latency);
    let mut out = vec![];
    for b in 0..40 {
        let (l, _, _) = h.block(if b == 0 { vec![note_on(100, 69)] } else { vec![] }, vec![], None);
        out.extend(l);
    }
    let first = out.iter().position(|v| v.abs() > 1e-6).unwrap();
    assert!(first + 4 >= 100 + latency && first <= 100 + latency + 200, "first sound at {} (note 100, latency {})", first, latency);
    let body = &out[first + 2400..first + 12000];
    let p = goertzel(body, 440.0);
    for other in [415.3, 466.2, 660.0, 220.0] {
        assert!(p > goertzel(body, other) * 10.0, "440 Hz not the strongest against {}", other);
    }
}

#[test]
fn it_plays_on_the_hosts_clock_with_every_part_on_its_channel() {
    let h = Host::new();
    let bpm = 100.0;
    let mut beat = 0.0;
    let (mut l, mut midi) = (vec![], vec![]);
    for b in 0..(8.0 * SR / N as f64) as usize {
        let (x, _, m) = h.block(vec![], vec![], Some(transport(beat, bpm)));
        for (t, d) in m {
            midi.push((b * N + t as usize, d));
        }
        l.extend(x);
        beat += N as f64 / SR * bpm / 60.0;
    }
    let pk = l.iter().fold(0f32, |a, v| a.max(v.abs()));
    assert!(pk > 0.05 && pk <= 0.8915, "peak {}", pk);
    for ch in 0..4u8 {
        assert!(midi.iter().any(|(_, d)| d[0] == 0x90 | ch), "no notes on channel {}", ch + 1);
    }
    // the first kick (channel 2, key 36) on the first beat, at frame 0
    let k = midi.iter().find(|(_, d)| d[0] == 0x91 && d[1] == 36).unwrap();
    assert!(k.0 < 16, "first kick at frame {}", k.0);
    // the second bar's kick 2.4 s later (4 beats at 100 bpm)
    let bar2 = midi.iter().find(|(t, d)| d[0] == 0x91 && d[1] == 36 && *t > (2.0 * SR) as usize).unwrap();
    assert!((bar2.0 as f64 - 2.4 * SR).abs() < 2.0, "bar 2's kick at {} s", bar2.0 as f64 / SR);
}

#[test]
fn parameters_work_and_a_song_reloads() {
    let h = Host::new();
    let pa: &clap_plugin_params = h.ext(CLAP_EXT_PARAMS);
    unsafe {
        let n = (pa.count.unwrap())(h.p);
        assert!(n >= 50, "{} params", n);
        let mut v = 0.0;
        assert!((pa.get_value.unwrap())(h.p, 42, &mut v));
        assert_eq!(v, 0.0);
        let mut buf = [0 as c_char; 64];
        assert!((pa.value_to_text.unwrap())(h.p, 42, 2.0, buf.as_mut_ptr(), 64));
        assert_eq!(CStr::from_ptr(buf.as_ptr()).to_str().unwrap(), "disco");
        assert!((pa.value_to_text.unwrap())(h.p, 1, 61.0, buf.as_mut_ptr(), 64));
        assert_eq!(CStr::from_ptr(buf.as_ptr()).to_str().unwrap(), "C#4");
    }
    // automate the kit to rock and the key to D in a block, then save, load into a fresh instance
    h.block(vec![], vec![param(42, 1.0), param(1, 62.0)], None);
    let st: &clap_plugin_state = h.ext(CLAP_EXT_STATE);
    let mut saved: Vec<u8> = vec![];
    unsafe extern "C" fn w(s: *const clap_ostream, b: *const c_void, n: u64) -> i64 {
        let v: &mut Vec<u8> = &mut *((*s).ctx as *mut Vec<u8>);
        v.extend_from_slice(std::slice::from_raw_parts(b as *const u8, n as usize));
        n as i64
    }
    let os = clap_ostream { ctx: &mut saved as *mut _ as *mut c_void, write: Some(w) };
    assert!(unsafe { (st.save.unwrap())(h.p, &os) });
    let text = String::from_utf8(saved.clone()).unwrap();
    assert!(text.contains("p 42 1") && text.contains("p 1 62"), "{}", &text[..200.min(text.len())]);
    let h2 = Host::new();
    struct Rd(Vec<u8>, usize);
    unsafe extern "C" fn r(s: *const clap_istream, b: *mut c_void, n: u64) -> i64 {
        let v: &mut Rd = &mut *((*s).ctx as *mut Rd);
        let k = (v.0.len() - v.1).min(n as usize);
        std::ptr::copy_nonoverlapping(v.0[v.1..].as_ptr(), b as *mut u8, k);
        v.1 += k;
        k as i64
    }
    let mut rd = Rd(saved, 0);
    let is = clap_istream { ctx: &mut rd as *mut _ as *mut c_void, read: Some(r) };
    let st2: &clap_plugin_state = h2.ext(CLAP_EXT_STATE);
    assert!(unsafe { (st2.load.unwrap())(h2.p, &is) });
    let pa2: &clap_plugin_params = h2.ext(CLAP_EXT_PARAMS);
    let (mut kit, mut key) = (0.0, 0.0);
    unsafe {
        (pa2.get_value.unwrap())(h2.p, 42, &mut kit);
        (pa2.get_value.unwrap())(h2.p, 1, &mut key);
    }
    assert_eq!((kit, key), (1.0, 62.0));
    // garbage is refused, not loaded
    let mut bad = Rd(b"not a song at all".to_vec(), 0);
    let is = clap_istream { ctx: &mut bad as *mut _ as *mut c_void, read: Some(r) };
    assert!(!unsafe { (st2.load.unwrap())(h2.p, &is) });
}

#[test]
fn the_ports_are_what_a_daw_expects() {
    let h = Host::new();
    let a: &clap_plugin_audio_ports = h.ext(CLAP_EXT_AUDIO_PORTS);
    let n: &clap_plugin_note_ports = h.ext(CLAP_EXT_NOTE_PORTS);
    unsafe {
        assert_eq!((a.count.unwrap())(h.p, false), 5);
        assert_eq!((a.count.unwrap())(h.p, true), 0);
        assert_eq!((n.count.unwrap())(h.p, true), 1);
        assert_eq!((n.count.unwrap())(h.p, false), 1);
        let mut info: clap_audio_port_info = std::mem::zeroed();
        assert!((a.get.unwrap())(h.p, 0, false, &mut info));
        assert_eq!(info.channel_count, 2);
        for (k, name) in ["Mix", "Melody", "Drums", "Bass", "Chords"].iter().enumerate() {
            assert!((a.get.unwrap())(h.p, k as u32, false, &mut info));
            assert_eq!((CStr::from_ptr(info.name.as_ptr()).to_str().unwrap(), info.id, info.channel_count), (*name, k as u32, 2));
            assert_eq!(info.flags & CLAP_AUDIO_PORT_IS_MAIN != 0, k == 0);
        }
        assert!(!(a.get.unwrap())(h.p, 5, false, &mut info));
        assert!(((*h.p).get_extension.unwrap())(h.p, c"clap.nonsense".as_ptr()).is_null());
    }
}

#[test]
fn the_band_lands_on_the_hosts_bar_lines_after_a_meter_change() {
    // the host: 4/4 for 4 bars, then 3/4 from beat 16 (bar 5), telling where each bar starts (CLAP bar_start/bar_number)
    let h = Host::new();
    h.block(vec![], vec![param(41, 0.0)], None); // band off: the kit alone
    let (mut beat, mut kicks) = (0.0f64, vec![]);
    for b in 0..(14.0 * SR / N as f64) as usize {
        let mut t = transport(beat, 120.0);
        let (num, bar_beat, bar_no) = if beat < 16.0 - 1e-9 { (4, (beat / 4.0).floor() * 4.0, (beat / 4.0).floor()) } else {
            let k = ((beat - 16.0) / 3.0).floor();
            (3, 16.0 + k * 3.0, 4.0 + k)
        };
        t.tsig_num = num;
        t.bar_start = (bar_beat * CLAP_BEATTIME_FACTOR as f64) as i64;
        t.bar_number = bar_no as i32;
        let (_, _, m) = h.block(vec![], vec![], Some(t));
        for (at, d) in m {
            if d == [0x91, 36, d[2]] && d[2] > 0 {
                kicks.push(((b * N + at as usize) as f64 / SR * 2.0 * 100.0).round() / 100.0);
            }
        }
        beat += N as f64 / SR * 2.0;
    }
    for b0 in [16.0, 19.0, 22.0, 25.0] {
        assert!(kicks.iter().any(|&k| (k - b0).abs() < 0.03), "no kick on the host's 3/4 bar line {}: {:?}", b0, kicks);
    }
    assert!(!kicks.iter().any(|&k| (k - 18.0).abs() < 0.03), "3/4 counted from beat 0: {:?}", kicks);
}

/// a scale with notes between the piano's keys (its index, for the "scale" parameter)
fn micro_scale() -> f64 {
    slimehedron_core::music::scales::SCALES.iter().position(|s| s.cents.iter().any(|c| (*c as f64).rem_euclid(100.0) > 0.5)).unwrap() as f64
}

fn play(h: &Host, secs: f64) -> Vec<(u32, [u8; 3])> {
    let mut m = vec![];
    let mut beat = 0.0;
    for _ in 0..(secs * SR / N as f64) as usize {
        let (_, _, o) = h.block(vec![], vec![], Some(transport(beat, 110.0)));
        m.extend(o);
        beat += N as f64 / SR * 110.0 / 60.0;
    }
    m
}

#[test]
fn mpe_out_bends_each_note_on_its_own_channel() {
    let h = Host::new();
    h.block(vec![], vec![param(params::ID_MIDI_TUNE, 1.0), param(2, micro_scale())], None);
    let m = play(&h, 8.0);
    // the zone went out: MCM (RPN 6) on channel 1
    assert!(m.windows(3).any(|w| w[0].1 == [0xB0, 101, 0] && w[1].1 == [0xB0, 100, 6] && w[2].1[0] == 0xB0 && w[2].1[1] == 6), "no MPE zone message");
    let ons: Vec<[u8; 3]> = m.iter().map(|e| e.1).filter(|d| d[0] & 0xF0 == 0x90 && d[2] > 0).collect();
    let bends = m.iter().filter(|e| e.1[0] & 0xF0 == 0xE0 && (e.1[1], e.1[2]) != (0, 64)).count();
    assert!(ons.iter().any(|d| (1..=14).contains(&(d[0] & 0x0F))), "no notes on member channels");
    assert!(ons.iter().any(|d| d[0] == 0x9F), "the drums are not on channel 16");
    assert!(ons.iter().all(|d| d[0] & 0x0F != 0), "a note on the manager channel");
    assert!(bends > 0, "no note between the keys was bent");
}

/// Loads ODDSound's LIBMTS.dll (a downloaded binary), so it runs only when asked for:
/// `cargo test --release -p slimehedron-plugin -- --ignored mts_esp`
#[test]
#[ignore]
fn mts_esp_master_tunes_the_keys_it_sends() {
    // ODDSound's own library: the copy the installer ships (vst/installer/mts), as a DAW's machine would have it
    let lib = mts::lib_at(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../installer/mts/LIBMTS.dll")).expect("LIBMTS.dll did not load");
    let h = Host::new();
    h.block(vec![], vec![param(params::ID_MIDI_TUNE, 2.0), param(2, micro_scale())], None);
    // the host answers the plugin's request_callback on its main thread
    unsafe { ((*h.p).on_main_thread.unwrap())(h.p) };
    assert_eq!(mts::STATUS.load(Ordering::Relaxed), 1, "not the master");
    let m = play(&h, 8.0);
    // what a client synth reads for the melody's channel: every key the melody played, tuned; some between the keys
    let table = unsafe { std::slice::from_raw_parts((lib.multi_table.unwrap())(0), 128) };
    let (mut n, mut off) = (0, 0);
    for d in m.iter().map(|e| e.1).filter(|d| d[0] == 0x90 && d[2] > 0) {
        let k = d[1] as usize;
        let cents = 1200.0 * (table[k] / (440.0 * 2f64.powf((k as f64 - 69.0) / 12.0))).log2();
        assert!(cents.abs() < 100.0, "key {} tuned {} cents away", k, cents);
        n += 1;
        if cents.abs() > 1.0 {
            off += 1;
        }
    }
    assert!(n > 10 && off > 0, "{} melody notes, {} tuned between the keys", n, off);
    // switched off: the link is let go
    h.block(vec![], vec![param(params::ID_MIDI_TUNE, 0.0)], None);
    unsafe { ((*h.p).on_main_thread.unwrap())(h.p) };
    assert_eq!(mts::STATUS.load(Ordering::Relaxed), 0);
}

/// plays `secs` with all five outputs connected (`missing`: one the host leaves without buffers); each output's left side, and
/// what the plugin told the host about its parameters
fn five(h: &Host, secs: f64, missing: usize) -> ([Vec<f32>; 5], Vec<(u16, u32)>) {
    let mut got: [Vec<f32>; 5] = Default::default();
    let mut said = vec![];
    let mut beat = 0.0;
    for _ in 0..(secs * SR / N as f64) as usize {
        unsafe {
            let mut bufs = vec![[vec![9f32; N], vec![9f32; N]]; 5];
            let mut ptrs: Vec<[*mut f32; 2]> = bufs.iter_mut().map(|b| [b[0].as_mut_ptr(), b[1].as_mut_ptr()]).collect();
            let mut abs: Vec<clap_audio_buffer> = ptrs.iter_mut().enumerate().map(|(k, p)| clap_audio_buffer {
                data32: if k == missing { ptr::null_mut() } else { p.as_mut_ptr() }, data64: ptr::null_mut(), channel_count: 2, latency: 0, constant_mask: 0 }).collect();
            let mut evs = Events(vec![], vec![]);
            let mut out = Out(vec![], vec![]);
            let in_ev = clap_input_events { ctx: &mut evs as *mut _ as *mut c_void, size: Some(ev_size), get: Some(ev_get) };
            let out_ev = clap_output_events { ctx: &mut out as *mut _ as *mut c_void, try_push: Some(out_push) };
            let tr = transport(beat, 100.0);
            let pr = clap_process { steady_time: -1, frames_count: N as u32, transport: &tr, audio_inputs: ptr::null(), audio_outputs: abs.as_mut_ptr(),
                audio_inputs_count: 0, audio_outputs_count: 5, in_events: &in_ev, out_events: &out_ev };
            assert_eq!(((*h.p).process.unwrap())(h.p, &pr), CLAP_PROCESS_CONTINUE);
            for (g, b) in got.iter_mut().zip(&bufs) { g.extend(&b[0]); }
            said.extend(out.1);
        }
        beat += N as f64 / SR * 100.0 / 60.0;
    }
    (got, said)
}

#[test]
fn separate_parts_leave_on_their_own_outputs() {
    let loud = |x: &[f32]| (x[48000..].iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / (x.len() - 48000) as f64).sqrt();
    let h = Host::new();
    let (one, _) = five(&h, 6.0, 9);
    assert!(loud(&one[0]) > 0.02 && one[1..].iter().all(|p| p.iter().all(|v| *v == 0.0)), "one mix: the parts are not silent");
    let h = Host::new();
    h.block(vec![], vec![param(86, 1.0)], None);
    let (sep, _) = five(&h, 6.0, 3);
    for k in [1, 2, 4] { assert!(loud(&sep[k]) > 2e-3, "output {k} is silent"); }
    assert!(sep[3].iter().all(|v| *v == 9.0), "wrote to an output with no buffers");
    assert!(loud(&sep[0]) < loud(&one[0]) * 0.2, "the parts are still on the main output");
}

#[test]
fn a_hand_on_the_window_is_a_touch_the_host_can_record() {
    let h = Host::new();
    let sh = unsafe { inst(h.p) }.shared.clone();
    for v in ["0.2", "0.3"] { gui::command(&sh, &format!("p 51 {v}")); }
    let (_, said) = five(&h, 1.0, 9);
    assert_eq!(said, vec![(CLAP_EVENT_PARAM_GESTURE_BEGIN, 51), (CLAP_EVENT_PARAM_VALUE, 51), (CLAP_EVENT_PARAM_GESTURE_END, 51)]);
}

#[test]
fn what_was_played_can_be_taken_as_midi() {
    let h = Host::new();
    let m = play(&h, 10.0);
    let sh = unsafe { inst(h.p) }.shared.clone();
    let t = sh.take.lock().unwrap();
    // the file's bass is the bass that went out: the same keys in the same order
    let sent: Vec<u8> = m.iter().map(|e| e.1).filter(|d| d[0] == 0x92 && d[2] > 0).map(|d| d[1]).collect();
    let file: Vec<u8> = t.notes(3).iter().map(|n| n.2).collect();
    assert!(file.len() >= 4 && sent.starts_with(&file), "file {file:?} sent {sent:?}");
    assert_eq!(t.span(), (0.0, 16.0)); // 10 s at 110 bpm: four whole bars
    for p in ["melody", "drums", "bass", "chords"] { assert!(t.midi(Some(p)).is_some(), "no {p}"); }
}
