//! Slimehedron's studio as a plugin (ADR 0015: shipped as a VST3; clap-wrapper turns this CLAP into it).
//!
//! This file is plumbing: it answers the host (who are we, what ports, what parameters, our state, our latency), reads
//! its clock and notes each block, and hands them to `slimehedron_core::studio::Studio`, which makes the music.
//! Parameters live in `shared` as atomics, so the host's threads, the window and the audio thread never wait on each
//! other; the audio thread carries changes into the engine at the top of each block.

pub mod drag;
pub mod gui;
pub mod mts;
pub mod params;
pub mod shared;
pub mod take;

use std::ffi::{c_char, c_void, CStr};
use std::ptr;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use clap_sys::entry::clap_plugin_entry;
use clap_sys::events::*;
use clap_sys::ext::audio_ports::*;
use clap_sys::ext::latency::*;
use clap_sys::ext::note_ports::*;
use clap_sys::ext::params::*;
use clap_sys::ext::state::*;
use clap_sys::ext::tail::*;
use clap_sys::factory::plugin_factory::*;
use clap_sys::fixedpoint::CLAP_BEATTIME_FACTOR;
use clap_sys::host::clap_host;
use clap_sys::id::{clap_id, CLAP_INVALID_ID};
use clap_sys::plugin::*;
use clap_sys::plugin_features::*;
use clap_sys::process::*;
use clap_sys::stream::{clap_istream, clap_ostream};
use clap_sys::version::CLAP_VERSION;

use params::table;
use shared::{Cmd, Shared};
use slimehedron_core::studio::{InEv, OutEv, Settings, Studio, Transport, View, MAXBLOCK};

// ---- who we are -------------------------------------------------------------------------------

/// samples between two moves of a ringed knob (1.3 ms)
const RING_BLOCK: usize = 64;
const ID: &CStr = c"com.flahmusic.slimehedron";

struct Features([*const c_char; 4]);
unsafe impl Sync for Features {}
static FEATURES: Features = Features([
    CLAP_PLUGIN_FEATURE_INSTRUMENT.as_ptr(),
    CLAP_PLUGIN_FEATURE_SYNTHESIZER.as_ptr(),
    CLAP_PLUGIN_FEATURE_STEREO.as_ptr(),
    ptr::null(),
]);

static DESCRIPTOR: clap_plugin_descriptor = clap_plugin_descriptor {
    clap_version: CLAP_VERSION,
    id: ID.as_ptr(),
    name: c"Slimehedron".as_ptr(),
    vendor: c"FlahMusic".as_ptr(),
    url: c"https://github.com/FlahMusic/Slimehedron".as_ptr(),
    manual_url: c"".as_ptr(),
    support_url: c"".as_ptr(),
    version: c"0.3.0".as_ptr(),
    description: c"Slimehedron's studio: the slime tank, the band and the sequencer, on your DAW's clock.".as_ptr(),
    features: &FEATURES.0 as *const _ as *const *const c_char,
};

// ---- one instance -----------------------------------------------------------------------------

pub struct Instance {
    clap: clap_plugin,
    #[allow(dead_code)]
    host: *const clap_host,
    pub shared: Arc<Shared>,
    studio: Option<Studio>,
    /// the engine's settings as the audio thread last applied them (kept across deactivate / activate)
    settings: Settings,
    seen_gen: u64,
    seen_extra: u64,
    sr: f64,
    inev: Vec<InEv>,
    chunk: Vec<InEv>,
    outev: Vec<OutEv>,
    view: View,
    view_n: u32,
    gui: Option<gui::Gui>,
    /// MTS-ESP: this instance as the tuning master (main thread switches it; the audio thread tunes notes)
    mts: mts::Master,
    mts_asked: std::sync::atomic::AtomicBool,
    mts_tried: bool,
    /// parameters a hand on the window is moving: samples left until the host is told it let go (0: still)
    moving: Vec<u32>,
    /// the key held on the window's keyboard, and whether the window was open last block
    win_key: Option<u8>,
    gui_was: bool,
}

/// # Safety
/// `p` must be a plugin pointer this library handed out.
pub(crate) unsafe fn inst<'a>(p: *const clap_plugin) -> &'a mut Instance {
    &mut *((*p).plugin_data as *mut Instance)
}

impl Instance {
    /// carry the shared values into the engine's settings (the audio thread, top of a block)
    fn pull(&mut self) {
        let g = self.shared.gen.load(Ordering::Acquire);
        if g == self.seen_gen {
            return;
        }
        self.seen_gen = g;
        let old = self.settings.clone();
        for (i, p) in table().iter().enumerate() {
            let v = self.shared.get(i);
            if ((p.get)(&self.settings) - v).abs() > 1e-9 {
                (p.set)(&mut self.settings, v);
                if self.settings.slime {
                    self.settings.touched |= p.mods;
                }
            }
        }
        let eg = self.shared.extra_gen.load(Ordering::Acquire);
        if eg != self.seen_extra {
            if let Ok(e) = self.shared.extra.try_lock() {
                e.apply_to(&mut self.settings);
                self.seen_extra = eg;
            } else {
                self.seen_gen = 0; // try again next block
            }
        }
        self.push_settings(&old);
    }
    fn push_settings(&mut self, old: &Settings) {
        if let Some(st) = self.studio.as_mut() {
            let seq_state = st.s.seq.clone();
            let touched = st.s.touched | self.settings.touched;
            st.s = self.settings.clone();
            // the sequencer's own place in its pattern carries on; only its settings change
            let mut q = seq_state;
            let n = &self.settings.seq;
            q.on = n.on;
            q.rows = n.rows;
            q.dir = n.dir;
            q.rate = n.rate;
            q.drums = n.drums;
            q.arp = n.arp;
            q.mac = n.mac;
            q.a = n.a;
            q.b = n.b;
            if n.on != old.seq.on {
                q.reset();
            }
            st.s.seq = q;
            st.s.touched = touched;
            if self.settings.root != old.root {
                st.pin_key(self.settings.root);
            }
            st.changed();
        }
    }
    /// a parameter event from the host, inside process
    fn param_event(&mut self, id: clap_id, v: f64) {
        if let Some((i, p)) = params::by_id(id) {
            self.shared.set(i, v);
            let old = self.settings.clone();
            (p.set)(&mut self.settings, self.shared.get(i));
            if self.settings.slime {
                self.settings.touched |= p.mods;
            }
            self.push_settings(&old);
        }
    }
}

unsafe extern "C" fn init(_p: *const clap_plugin) -> bool {
    true
}

unsafe extern "C" fn destroy(p: *const clap_plugin) {
    drop(Box::from_raw((*p).plugin_data as *mut Instance));
}

unsafe extern "C" fn activate(p: *const clap_plugin, sr: f64, _min: u32, _max: u32) -> bool {
    let i = inst(p);
    let mut st = Studio::new(sr, 0x5713);
    st.s = i.settings.clone();
    st.changed();
    i.studio = Some(st);
    i.sr = sr;
    i.seen_gen = 0;
    i.seen_extra = 0;
    // a song saved with MIDI out on MTS-ESP joins the link as it loads
    let want = mts_wanted(i);
    i.mts.want(want);
    true
}

unsafe extern "C" fn deactivate(p: *const clap_plugin) {
    inst(p).studio = None;
}

unsafe extern "C" fn start_processing(_p: *const clap_plugin) -> bool {
    true
}

unsafe extern "C" fn stop_processing(_p: *const clap_plugin) {}

unsafe extern "C" fn reset(p: *const clap_plugin) {
    let i = inst(p);
    if i.studio.is_some() {
        let mut st = Studio::new(i.sr, 0x5713);
        st.s = i.settings.clone();
        st.changed();
        i.studio = Some(st);
    }
}

unsafe fn read_transport(t: *const clap_event_transport, last_bpm: f64) -> Transport {
    if t.is_null() {
        return Transport { playing: false, bpm: last_bpm, beat: 0.0, tsig_num: 4, tsig_den: 4, bar_beat: f64::NAN, bar_no: 0 };
    }
    let t = &*t;
    let bpm = if t.flags & CLAP_TRANSPORT_HAS_TEMPO != 0 && t.tempo > 1.0 { t.tempo } else { last_bpm };
    let timeline = t.flags & CLAP_TRANSPORT_HAS_BEATS_TIMELINE != 0;
    let beat = if timeline { t.song_pos_beats as f64 / CLAP_BEATTIME_FACTOR as f64 } else { 0.0 };
    let (num, den) = if t.flags & CLAP_TRANSPORT_HAS_TIME_SIGNATURE != 0 && t.tsig_num > 0 && t.tsig_denom > 0 { (t.tsig_num as u32, t.tsig_denom as u32) } else { (4, 4) };
    // the DAW's own bar line (it knows where its bars start after a time signature change; beats / meter does not)
    let bar_beat = t.bar_start as f64 / CLAP_BEATTIME_FACTOR as f64;
    let bar_ok = timeline && bar_beat.is_finite() && bar_beat <= beat + 1e-6 && t.bar_number >= 0;
    Transport { playing: t.flags & CLAP_TRANSPORT_IS_PLAYING != 0, bpm, beat, tsig_num: num, tsig_den: den,
        bar_beat: if bar_ok { bar_beat } else { f64::NAN }, bar_no: if bar_ok { t.bar_number as i64 } else { 0 } }
}

unsafe extern "C" fn process(p: *const clap_plugin, pr: *const clap_process) -> clap_process_status {
    let i = inst(p);
    if i.studio.is_none() {
        return CLAP_PROCESS_ERROR;
    }
    let pr = &*pr;
    let n = pr.frames_count as usize;
    if pr.audio_outputs_count == 0 || pr.audio_outputs.is_null() {
        return CLAP_PROCESS_ERROR;
    }
    let out = &*pr.audio_outputs;
    if out.data32.is_null() || out.channel_count < 2 {
        return CLAP_PROCESS_ERROR;
    }
    let lp = *out.data32;
    let rp = *out.data32.add(1);
    if lp.is_null() || rp.is_null() {
        return CLAP_PROCESS_ERROR;
    }
    let left = std::slice::from_raw_parts_mut(lp, n);
    let right = std::slice::from_raw_parts_mut(rp, n);

    i.pull();
    // the host's events: parameters now, notes at their frames
    i.inev.clear();
    let ev = &*pr.in_events;
    let count = ev.size.map_or(0, |f| f(ev));
    for k in 0..count {
        let Some(get) = ev.get else { break };
        let h = get(ev, k);
        if h.is_null() || (*h).space_id != CLAP_CORE_EVENT_SPACE_ID {
            continue;
        }
        let at = ((*h).time as usize).min(n.saturating_sub(1));
        match (*h).type_ {
            CLAP_EVENT_NOTE_ON => {
                let e = &*(h as *const clap_event_note);
                if (0..128).contains(&e.key) && i.inev.len() < 1024 {
                    i.inev.push(InEv::NoteOn { at, key: e.key as u8, vel: e.velocity as f32 });
                }
            }
            CLAP_EVENT_NOTE_OFF => {
                let e = &*(h as *const clap_event_note);
                if (0..128).contains(&e.key) && i.inev.len() < 1024 {
                    i.inev.push(InEv::NoteOff { at, key: e.key as u8 });
                }
            }
            CLAP_EVENT_MIDI => {
                let m = &*(h as *const clap_event_midi);
                let st = m.data[0] & 0xF0;
                if i.inev.len() < 1024 {
                    if st == 0x90 && m.data[2] > 0 {
                        i.inev.push(InEv::NoteOn { at, key: m.data[1] & 0x7F, vel: m.data[2] as f32 / 127.0 });
                    } else if st == 0x80 || (st == 0x90 && m.data[2] == 0) {
                        i.inev.push(InEv::NoteOff { at, key: m.data[1] & 0x7F });
                    } else if st == 0xE0 {
                        let v = ((m.data[2] as i32 & 0x7F) << 7 | (m.data[1] as i32 & 0x7F)) - 8192;
                        i.inev.push(InEv::Bend((v as f32 / 8191.0).max(-1.0)));
                    } else if st == 0xB0 {
                        match m.data[1] {
                            1 => i.inev.push(InEv::Mod(m.data[2] as f32 / 127.0)),
                            64 => i.inev.push(InEv::Pedal { at, on: m.data[2] >= 64 }),
                            // all sound off, all notes off: the keys and the pedal come up
                            120 | 123 => i.inev.push(InEv::AllOff { at }),
                            _ => {}
                        }
                    }
                }
            }
            CLAP_EVENT_PARAM_VALUE => {
                let e = &*(h as *const clap_event_param_value);
                i.param_event(e.param_id, e.value);
            }
            _ => {}
        }
    }
    // the window's taps and keys
    let mut taps: [Option<Cmd>; 16] = [None; 16];
    if let Ok(mut c) = i.shared.cmds.try_lock() {
        let n = c.len().min(16); // the rest wait for the next block (a lost key-up would leave its note on)
        for (k, cmd) in c.drain(..n).enumerate() {
            taps[k] = Some(cmd);
        }
    }
    let tr = read_transport(pr.transport, i.studio.as_ref().map_or(120.0, |s| s.bpm()));
    let st = i.studio.as_mut().unwrap();
    for cmd in taps.iter().flatten() {
        match *cmd {
            Cmd::Tap(x, y) => {
                st.tap(x, y);
            }
            Cmd::Clear => st.clear_tank(),
            Cmd::Strum(a, b, c, d) => {
                st.strum(a, b, c, d);
            }
            Cmd::Flick(w) => st.flick(w),
            Cmd::Seed(x, y) => {
                st.seed(x, y);
            }
            Cmd::NoteOff(k) => {
                i.win_key = None;
                i.inev.push(InEv::NoteOff { at: 0, key: k });
            }
            Cmd::Note(k) => {
                if i.inev.len() < 1024 {
                    i.win_key = Some(k);
                    i.inev.push(InEv::NoteOn { at: 0, key: k, vel: 0.8 });
                }
            }
        }
    }
    // the window closed with a key of its keyboard down: nobody is left to let it go
    if i.shared.hwnd.load(Ordering::Relaxed) == 0 && i.gui_was {
        if let Some(k) = i.win_key.take() { i.inev.push(InEv::NoteOff { at: 0, key: k }); }
    }
    i.gui_was = i.shared.hwnd.load(Ordering::Relaxed) != 0;
    // render, MAXBLOCK at a time (the host's clock moves on inside a long block)
    i.outev.clear();
    let mut done = 0;
    let mut chunk_ev = std::mem::take(&mut i.chunk);
    let mut silent = true;
    let mut no_parts = true;
    while done < n {
        // (a ring moves its knob once a piece: short pieces, so a long buffer never steps)
        let m = (n - done).min(if i.settings.rings.any() { RING_BLOCK } else { MAXBLOCK });
        let mut t = tr;
        t.beat += done as f64 / i.sr * tr.bpm / 60.0;
        chunk_ev.clear();
        for e in i.inev.iter() {
            if (done..done + m).contains(&e.at()) {
                chunk_ev.push(e.sooner(done));
            }
        }
        let before = i.outev.len();
        st.process(&t, &chunk_ev, &mut left[done..done + m], &mut right[done..done + m], &mut i.outev);
        for e in i.outev[before..].iter_mut() {
            e.at += done;
        }
        silent &= st.asleep();
        no_parts &= i.settings.split || st.stems.iter().flatten().all(|s| s[..m].iter().all(|v| *v == 0.0));
        // the parts' own outputs, when the host gave us room for them (silence while "outputs" is on one mix)
        for (k, part) in st.stems.iter().enumerate() {
            if k + 1 >= pr.audio_outputs_count as usize { break; }
            let port = &*pr.audio_outputs.add(k + 1);
            if port.data32.is_null() { continue; }
            for c in 0..port.channel_count as usize {
                let ch = *port.data32.add(c);
                if ch.is_null() { continue; }
                let dst = std::slice::from_raw_parts_mut(ch.add(done), m);
                if c < 2 { dst.copy_from_slice(&part[c][..m]); } else { dst.fill(0.0); }
            }
        }
        done += m;
    }
    i.chunk = chunk_ev;
    // MTS-ESP wanted on or off: ask for the main thread (joining the link is not for the audio thread)
    let want_mts = i.settings.midi_tune == 2;
    if !want_mts {
        i.mts_tried = false;
    }
    if want_mts != i.mts.is_on() && !(want_mts && i.mts_tried) {
        i.mts_tried |= want_mts; // one try a switch-on (another master, or no LIBMTS.dll: the window says so)
        if !i.mts_asked.swap(true, Ordering::AcqRel) && !i.host.is_null() {
            if let Some(rc) = (*i.host).request_callback {
                rc(i.host);
            }
        }
    }
    // asleep (stopped, nothing ringing): tell the host the block is silence, so it can skip what comes after us
    let quiet_parts = silent || !i.settings.split && no_parts;
    for k in 0..pr.audio_outputs_count as usize {
        (*pr.audio_outputs.add(k)).constant_mask = if if k == 0 { silent } else { quiet_parts } { u64::MAX } else { 0 };
    }
    if let Ok(mut t) = i.shared.take.try_lock() {
        let (now, bpm, meter) = (st.take, st.bpm(), (st.meter.num, st.meter.den));
        t.add(st.played.drain(..), now, bpm, meter);
    }
    for c in 2..out.channel_count as usize {
        let ch = *out.data32.add(c);
        if !ch.is_null() {
            std::slice::from_raw_parts_mut(ch, n).fill(0.0);
        }
    }
    // MIDI out, each part on its channel; then the parameters the window changed, so the host records them
    let oe = &*pr.out_events;
    if let Some(push) = oe.try_push {
        for e in i.outev.iter() {
            let ch = (e.ch.clamp(1, 16) - 1) & 0x0F;
            // MTS-ESP: the key is tuned to the note's exact pitch before the note leaves
            if e.on && e.hz > 0.0 {
                i.mts.tune(e.ch, e.key, e.hz as f64);
            }
            let data = match e.raw {
                Some(m) => m,
                None if e.on => [0x90 | ch, e.key & 0x7F, e.vel.clamp(1, 127)],
                None => [0x80 | ch, e.key & 0x7F, 0],
            };
            let m = clap_event_midi {
                header: clap_event_header { size: std::mem::size_of::<clap_event_midi>() as u32, time: e.at.min(n.saturating_sub(1)) as u32,
                    space_id: CLAP_CORE_EVENT_SPACE_ID, type_: CLAP_EVENT_MIDI, flags: 0 },
                port_index: 0,
                data,
            };
            push(oe, &m.header);
        }
        // a hand on the window: touch, the values, let go a third of a second after the last (how a DAW records automation)
        let gesture = |type_: u16, id: u32| {
            let g = clap_event_param_gesture { header: clap_event_header { size: std::mem::size_of::<clap_event_param_gesture>() as u32, time: 0,
                space_id: CLAP_CORE_EVENT_SPACE_ID, type_, flags: 0 }, param_id: id };
            push(oe, &g.header);
        };
        let hold = (i.sr * 0.3) as u32; // samples: blocks can be any length
        for (k, p) in table().iter().enumerate() {
            if i.shared.to_host[k].swap(false, Ordering::Relaxed) {
                if i.moving[k] == 0 { gesture(CLAP_EVENT_PARAM_GESTURE_BEGIN, p.id); }
                i.moving[k] = hold;
                let e = clap_event_param_value {
                    header: clap_event_header { size: std::mem::size_of::<clap_event_param_value>() as u32, time: 0,
                        space_id: CLAP_CORE_EVENT_SPACE_ID, type_: CLAP_EVENT_PARAM_VALUE, flags: 0 },
                    param_id: p.id, cookie: ptr::null_mut(), note_id: -1, port_index: -1, channel: -1, key: -1, value: i.shared.get(k),
                };
                push(oe, &e.header);
            } else if i.moving[k] > 0 {
                i.moving[k] = i.moving[k].saturating_sub(n.max(1) as u32);
                if i.moving[k] == 0 { gesture(CLAP_EVENT_PARAM_GESTURE_END, p.id); }
            }
        }
    }
    // the window's picture, a few times a second is plenty for the audio thread to hand over (the window interpolates)
    i.view_n = i.view_n.wrapping_add(1);
    if i.gui.is_some() || i.view_n % 4 == 0 {
        st.view(&mut i.view);
        if let Ok(mut v) = i.shared.view.try_lock() {
            std::mem::swap(&mut *v, &mut i.view);
        }
    }
    CLAP_PROCESS_CONTINUE
}

// ---- ports: notes in and out, the mix and the four parts ------------------------------------------------

fn name_into(dst: &mut [c_char], s: &str) {
    for (d, b) in dst.iter_mut().zip(s.bytes().chain(std::iter::once(0))) {
        *d = b as c_char;
    }
}

/// The outputs, as the DAW lists them. The parts are silent until "outputs" is on separate parts; the first then keeps the echo and the room.
const PORTS: [&str; 5] = ["Mix", "Melody", "Drums", "Bass", "Chords"];

unsafe extern "C" fn audio_count(_p: *const clap_plugin, is_input: bool) -> u32 {
    if is_input {
        0
    } else {
        PORTS.len() as u32
    }
}

unsafe extern "C" fn audio_get(_p: *const clap_plugin, index: u32, is_input: bool, info: *mut clap_audio_port_info) -> bool {
    let Some(name) = PORTS.get(index as usize).filter(|_| !is_input) else { return false };
    let info = &mut *info;
    info.id = index;
    name_into(&mut info.name, name);
    info.flags = if index == 0 { CLAP_AUDIO_PORT_IS_MAIN } else { 0 };
    info.channel_count = 2;
    info.port_type = CLAP_PORT_STEREO.as_ptr();
    info.in_place_pair = CLAP_INVALID_ID;
    true
}

static AUDIO_PORTS: clap_plugin_audio_ports = clap_plugin_audio_ports { count: Some(audio_count), get: Some(audio_get) };

unsafe extern "C" fn note_count(_p: *const clap_plugin, _is_input: bool) -> u32 {
    1
}

unsafe extern "C" fn note_get(_p: *const clap_plugin, index: u32, is_input: bool, info: *mut clap_note_port_info) -> bool {
    if index != 0 {
        return false;
    }
    let info = &mut *info;
    if is_input {
        info.id = 0;
        info.supported_dialects = CLAP_NOTE_DIALECT_CLAP | CLAP_NOTE_DIALECT_MIDI;
        info.preferred_dialect = CLAP_NOTE_DIALECT_CLAP;
        name_into(&mut info.name, "Notes");
    } else {
        info.id = 1;
        info.supported_dialects = CLAP_NOTE_DIALECT_MIDI;
        info.preferred_dialect = CLAP_NOTE_DIALECT_MIDI;
        name_into(&mut info.name, "Parts out (1 melody, 2 drums, 3 bass, 4 chords)");
    }
    true
}

static NOTE_PORTS: clap_plugin_note_ports = clap_plugin_note_ports { count: Some(note_count), get: Some(note_get) };

// ---- parameters -------------------------------------------------------------------------------

unsafe extern "C" fn params_count(_p: *const clap_plugin) -> u32 {
    table().len() as u32
}
unsafe extern "C" fn params_info(_p: *const clap_plugin, idx: u32, info: *mut clap_param_info) -> bool {
    let Some(p) = table().get(idx as usize) else { return false };
    let info = &mut *info;
    info.id = p.id;
    info.flags = CLAP_PARAM_IS_AUTOMATABLE
        | match p.kind {
            params::Kind::Float => 0,
            params::Kind::Int | params::Kind::Bool => CLAP_PARAM_IS_STEPPED,
            params::Kind::Enum(_) => CLAP_PARAM_IS_STEPPED | CLAP_PARAM_IS_ENUM,
        };
    info.cookie = ptr::null_mut();
    name_into(&mut info.name, p.name);
    name_into(&mut info.module, p.module);
    info.min_value = p.min;
    info.max_value = p.max;
    info.default_value = p.def;
    true
}
unsafe extern "C" fn params_value(p: *const clap_plugin, id: clap_id, v: *mut f64) -> bool {
    let Some((idx, _)) = params::by_id(id) else { return false };
    *v = inst(p).shared.get(idx);
    true
}
unsafe extern "C" fn params_to_text(_p: *const clap_plugin, id: clap_id, v: f64, out: *mut c_char, n: u32) -> bool {
    let Some((_, p)) = params::by_id(id) else { return false };
    if out.is_null() || n == 0 {
        return false;
    }
    let t = params::text(p, v);
    let dst = std::slice::from_raw_parts_mut(out, n as usize);
    let bytes = t.as_bytes();
    let k = bytes.len().min(n as usize - 1);
    for j in 0..k {
        dst[j] = bytes[j] as c_char;
    }
    dst[k] = 0;
    true
}
unsafe extern "C" fn params_from_text(_p: *const clap_plugin, id: clap_id, t: *const c_char, v: *mut f64) -> bool {
    let Some((_, p)) = params::by_id(id) else { return false };
    if t.is_null() {
        return false;
    }
    match CStr::from_ptr(t).to_str().ok().and_then(|s| params::parse(p, s)) {
        Some(x) => {
            *v = x.clamp(p.min, p.max);
            true
        }
        None => false,
    }
}
unsafe extern "C" fn params_flush(p: *const clap_plugin, inp: *const clap_input_events, out: *const clap_output_events) {
    // the host changes parameters while we are not processing: just the values (the engine picks them up next block)
    let i = inst(p);
    // stopped with a control still "held": let go of it here
    if let Some(push) = out.as_ref().and_then(|o| o.try_push) {
        for (k, d) in table().iter().enumerate() {
            if std::mem::take(&mut i.moving[k]) > 0 {
                let g = clap_event_param_gesture { header: clap_event_header { size: std::mem::size_of::<clap_event_param_gesture>() as u32, time: 0,
                    space_id: CLAP_CORE_EVENT_SPACE_ID, type_: CLAP_EVENT_PARAM_GESTURE_END, flags: 0 }, param_id: d.id };
                push(out, &g.header);
            }
        }
    }
    if inp.is_null() {
        return;
    }
    let ev = &*inp;
    let count = ev.size.map_or(0, |f| f(ev));
    for k in 0..count {
        let Some(get) = ev.get else { break };
        let h = get(ev, k);
        if !h.is_null() && (*h).space_id == CLAP_CORE_EVENT_SPACE_ID && (*h).type_ == CLAP_EVENT_PARAM_VALUE {
            let e = &*(h as *const clap_event_param_value);
            if let Some((idx, _)) = params::by_id(e.param_id) {
                i.shared.set(idx, e.value);
                i.shared.gen.fetch_add(1, Ordering::Release);
            }
        }
    }
}

static PARAMS: clap_plugin_params = clap_plugin_params {
    count: Some(params_count),
    get_info: Some(params_info),
    get_value: Some(params_value),
    value_to_text: Some(params_to_text),
    text_to_value: Some(params_from_text),
    flush: Some(params_flush),
};

// ---- state, latency, tail ---------------------------------------------------------------------

unsafe extern "C" fn state_save(p: *const clap_plugin, s: *const clap_ostream) -> bool {
    let i = inst(p);
    let text = i.shared.save();
    let bytes = text.as_bytes();
    let mut off = 0usize;
    let Some(write) = (*s).write else { return false };
    while off < bytes.len() {
        let w = write(s, bytes[off..].as_ptr() as *const c_void, (bytes.len() - off) as u64);
        if w <= 0 {
            return false;
        }
        off += w as usize;
    }
    true
}
unsafe extern "C" fn state_load(p: *const clap_plugin, s: *const clap_istream) -> bool {
    let i = inst(p);
    let Some(read) = (*s).read else { return false };
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    loop {
        let r = read(s, tmp.as_mut_ptr() as *mut c_void, tmp.len() as u64);
        if r < 0 {
            return false;
        }
        if r == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..r as usize]);
        if buf.len() > 1 << 20 {
            return false; // a song is a few KB: a megabyte is not one
        }
    }
    let Ok(text) = std::str::from_utf8(&buf) else { return false };
    i.shared.load(text)
}
static STATE: clap_plugin_state = clap_plugin_state { save: Some(state_save), load: Some(state_load) };

unsafe extern "C" fn latency_get(p: *const clap_plugin) -> u32 {
    inst(p).studio.as_ref().map_or(0, |s| s.latency() as u32)
}
static LATENCY: clap_plugin_latency = clap_plugin_latency { get: Some(latency_get) };

unsafe extern "C" fn tail_get(p: *const clap_plugin) -> u32 {
    // the room (1.7 s) and the echo's repeats: let the host run us 4 s past the last note
    (inst(p).sr.max(1.0) * 4.0) as u32
}
static TAIL: clap_plugin_tail = clap_plugin_tail { get: Some(tail_get) };

unsafe extern "C" fn get_extension(_p: *const clap_plugin, id: *const c_char) -> *const c_void {
    let id = CStr::from_ptr(id);
    if id == CLAP_EXT_AUDIO_PORTS {
        &AUDIO_PORTS as *const _ as *const c_void
    } else if id == CLAP_EXT_NOTE_PORTS {
        &NOTE_PORTS as *const _ as *const c_void
    } else if id == CLAP_EXT_PARAMS {
        &PARAMS as *const _ as *const c_void
    } else if id == CLAP_EXT_STATE {
        &STATE as *const _ as *const c_void
    } else if id == CLAP_EXT_LATENCY {
        &LATENCY as *const _ as *const c_void
    } else if id == CLAP_EXT_TAIL {
        &TAIL as *const _ as *const c_void
    } else if let Some(g) = gui::extension(id) {
        g
    } else {
        ptr::null()
    }
}

/// MIDI out's tuning wants MTS-ESP on or off: the link is joined and left here, on the main thread (the audio thread asks)
fn mts_wanted(i: &Instance) -> bool {
    params::by_id(params::ID_MIDI_TUNE).is_some_and(|(k, _)| i.shared.get(k).round() as u8 == 2)
}
unsafe extern "C" fn on_main_thread(p: *const clap_plugin) {
    let i = inst(p);
    i.mts_asked.store(false, Ordering::Release);
    let want = mts_wanted(i);
    i.mts.want(want);
}

// ---- the factory and the entry point the host looks up by name --------------------------------

unsafe extern "C" fn factory_count(_f: *const clap_plugin_factory) -> u32 {
    1
}

unsafe extern "C" fn factory_desc(_f: *const clap_plugin_factory, index: u32) -> *const clap_plugin_descriptor {
    if index == 0 {
        &DESCRIPTOR
    } else {
        ptr::null()
    }
}

unsafe extern "C" fn factory_create(_f: *const clap_plugin_factory, host: *const clap_host, id: *const c_char) -> *const clap_plugin {
    if id.is_null() || CStr::from_ptr(id) != ID {
        return ptr::null();
    }
    let b = Box::into_raw(Box::new(Instance {
        clap: clap_plugin {
            desc: &DESCRIPTOR,
            plugin_data: ptr::null_mut(),
            init: Some(init),
            destroy: Some(destroy),
            activate: Some(activate),
            deactivate: Some(deactivate),
            start_processing: Some(start_processing),
            stop_processing: Some(stop_processing),
            reset: Some(reset),
            process: Some(process),
            get_extension: Some(get_extension),
            on_main_thread: Some(on_main_thread),
        },
        host,
        shared: Arc::new(Shared::new()),
        studio: None,
        settings: Settings::default(),
        seen_gen: 0,
        seen_extra: 0,
        sr: 48000.0,
        inev: Vec::with_capacity(1024),
        chunk: Vec::with_capacity(1024),
        outev: Vec::with_capacity(4096),
        view: View::default(),
        view_n: 0,
        gui: None,
        mts: mts::Master::new(),
        mts_asked: std::sync::atomic::AtomicBool::new(false),
        mts_tried: false,
        moving: vec![0; table().len()],
        win_key: None,
        gui_was: false,
    }));
    (*b).clap.plugin_data = b as *mut c_void;
    &(*b).clap
}

static FACTORY: clap_plugin_factory = clap_plugin_factory {
    get_plugin_count: Some(factory_count),
    get_plugin_descriptor: Some(factory_desc),
    create_plugin: Some(factory_create),
};

unsafe extern "C" fn entry_init(_path: *const c_char) -> bool {
    true
}

unsafe extern "C" fn entry_deinit() {}

unsafe extern "C" fn entry_get_factory(id: *const c_char) -> *const c_void {
    if !id.is_null() && CStr::from_ptr(id) == CLAP_PLUGIN_FACTORY_ID {
        &FACTORY as *const _ as *const c_void
    } else {
        ptr::null()
    }
}

#[allow(non_upper_case_globals)]
#[no_mangle]
pub static clap_entry: clap_plugin_entry = clap_plugin_entry {
    clap_version: CLAP_VERSION,
    init: Some(entry_init),
    deinit: Some(entry_deinit),
    get_factory: Some(entry_get_factory),
};

#[cfg(test)]
mod tests;
