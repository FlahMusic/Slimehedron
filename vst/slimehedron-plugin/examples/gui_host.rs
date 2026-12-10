//! A tiny host for the window: opens a Win32 window, puts the plugin's window in it (the CLAP gui calls a DAW makes),
//! runs the audio on its own thread with the transport playing, and after a few seconds says whether the page is
//! up and polling, and saves a picture of the window. cargo run --release --example gui_host -- <out.bmp> [seconds]
use slimehedron_plugin::{clap_entry, Instance};
use std::ffi::c_void;
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use clap_sys::audio_buffer::clap_audio_buffer;
use clap_sys::events::*;
use clap_sys::ext::gui::*;
use clap_sys::factory::plugin_factory::*;
use clap_sys::fixedpoint::CLAP_BEATTIME_FACTOR;
use clap_sys::plugin::clap_plugin;
use clap_sys::process::clap_process;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

unsafe extern "system" fn wndproc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    DefWindowProcW(h, m, w, l)
}

struct SendPtr(*const clap_plugin);
unsafe impl Send for SendPtr {}

unsafe extern "C" fn ev_size(_l: *const clap_input_events) -> u32 {
    0
}
unsafe extern "C" fn ev_get(_l: *const clap_input_events, _i: u32) -> *const clap_event_header {
    ptr::null()
}
unsafe extern "C" fn out_push(_l: *const clap_output_events, _e: *const clap_event_header) -> bool {
    true
}

fn main() {
    let out = std::env::args().nth(1).unwrap_or_else(|| "gui.bmp".into());
    let secs: f64 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(6.0);
    unsafe {
        let entry = &clap_entry;
        (entry.init.unwrap())(c"".as_ptr());
        let f = (entry.get_factory.unwrap())(CLAP_PLUGIN_FACTORY_ID.as_ptr()) as *const clap_plugin_factory;
        let d = ((*f).get_plugin_descriptor.unwrap())(f, 0);
        let p = ((*f).create_plugin.unwrap())(f, ptr::null(), (*d).id);
        ((*p).init.unwrap())(p);
        ((*p).activate.unwrap())(p, 48000.0, 1, 512);
        ((*p).start_processing.unwrap())(p);
        let shared = (*((*p).plugin_data as *const Instance)).shared.clone();
        // SLIME_SET="80=1,9=2": parameters to set first (id=value), as a hand on the window would
        for kv in std::env::var("SLIME_SET").unwrap_or_default().split(',') {
            if let Some((k, v)) = kv.split_once('=') {
                if let (Ok(id), Ok(v)) = (k.trim().parse::<u32>(), v.trim().parse::<f64>()) {
                    if let Some((i, _)) = slimehedron_plugin::params::by_id(id) {
                        shared.set_from_ui(i, v);
                    }
                }
            }
        }

        // the window a DAW would give us
        let hinst = GetModuleHandleW(ptr::null());
        let cls: Vec<u16> = "SlimeHost\0".encode_utf16().collect();
        let wc = WNDCLASSW { style: 0, lpfnWndProc: Some(wndproc), cbClsExtra: 0, cbWndExtra: 0, hInstance: hinst, hIcon: ptr::null_mut(),
            hCursor: ptr::null_mut(), hbrBackground: ptr::null_mut(), lpszMenuName: ptr::null(), lpszClassName: cls.as_ptr() };
        RegisterClassW(&wc);
        let gui = &*(((*p).get_extension.unwrap())(p, CLAP_EXT_GUI.as_ptr()) as *const clap_plugin_gui);
        assert!((gui.is_api_supported.unwrap())(p, CLAP_WINDOW_API_WIN32.as_ptr(), false));
        assert!((gui.create.unwrap())(p, CLAP_WINDOW_API_WIN32.as_ptr(), false));
        (gui.set_scale.unwrap())(p, 1.0);
        let (mut w, mut h) = (0u32, 0u32);
        (gui.get_size.unwrap())(p, &mut w, &mut h);
        let title: Vec<u16> = "Slimehedron (test host)\0".encode_utf16().collect();
        let mut r = RECT { left: 0, top: 0, right: w as i32, bottom: h as i32 };
        AdjustWindowRect(&mut r, WS_OVERLAPPEDWINDOW, 0);
        let hwnd = CreateWindowExW(0, cls.as_ptr(), title.as_ptr(), WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN, 40, 40,
            r.right - r.left, r.bottom - r.top, ptr::null_mut(), ptr::null_mut(), hinst, ptr::null());
        let win = clap_window { api: CLAP_WINDOW_API_WIN32.as_ptr(), specific: clap_window_handle { win32: hwnd as *mut c_void } };
        let t_open = Instant::now();
        let attached = (gui.set_parent.unwrap())(p, &win);
        let attach_ms = t_open.elapsed().as_secs_f64() * 1000.0;
        (gui.show.unwrap())(p);
        println!("window {}x{}, view attached: {} (set_parent took {:.0} ms)", w, h, attached, attach_ms);

        // the audio thread, playing at 100 bpm
        let stop = Arc::new(AtomicBool::new(false));
        let st2 = stop.clone();
        let sp = SendPtr(p);
        let audio = std::thread::spawn(move || {
            let sp = sp;
            let p = sp.0;
            let (mut l, mut r) = (vec![0f32; 512], vec![0f32; 512]);
            let mut beat = 0.0;
            let t0 = Instant::now();
            let mut n = 0u64;
            while !st2.load(Ordering::Relaxed) {
                let tr = clap_event_transport {
                    header: clap_event_header { size: std::mem::size_of::<clap_event_transport>() as u32, time: 0, space_id: CLAP_CORE_EVENT_SPACE_ID, type_: CLAP_EVENT_TRANSPORT, flags: 0 },
                    flags: CLAP_TRANSPORT_HAS_TEMPO | CLAP_TRANSPORT_HAS_BEATS_TIMELINE | CLAP_TRANSPORT_IS_PLAYING,
                    song_pos_beats: (beat * CLAP_BEATTIME_FACTOR as f64) as i64, song_pos_seconds: 0, tempo: 100.0, tempo_inc: 0.0,
                    loop_start_beats: 0, loop_end_beats: 0, loop_start_seconds: 0, loop_end_seconds: 0, bar_start: 0, bar_number: 0, tsig_num: 4, tsig_denom: 4 };
                let ie = clap_input_events { ctx: ptr::null_mut(), size: Some(ev_size), get: Some(ev_get) };
                let oe = clap_output_events { ctx: ptr::null_mut(), try_push: Some(out_push) };
                let mut ch = [l.as_mut_ptr(), r.as_mut_ptr()];
                let mut ab = clap_audio_buffer { data32: ch.as_mut_ptr(), data64: ptr::null_mut(), channel_count: 2, latency: 0, constant_mask: 0 };
                let pr = clap_process { steady_time: -1, frames_count: 512, transport: &tr, audio_inputs: ptr::null(), audio_outputs: &mut ab,
                    audio_inputs_count: 0, audio_outputs_count: 1, in_events: &ie, out_events: &oe };
                ((*p).process.unwrap())(p, &pr);
                beat += 512.0 / 48000.0 * 100.0 / 60.0;
                n += 1;
                // keep real time
                let due = Duration::from_secs_f64(n as f64 * 512.0 / 48000.0);
                let el = t0.elapsed();
                if due > el {
                    std::thread::sleep(due - el);
                }
            }
        });

        // pump the window's messages, as a DAW's UI thread does
        let t0 = Instant::now();
        let mut msg: MSG = std::mem::zeroed();
        let (mut first, mut at2, mut polls2) = (None, 0.0, 0);
        while t0.elapsed().as_secs_f64() < secs {
            let n = shared.page_polls.load(Ordering::Relaxed);
            if first.is_none() && n > 0 {
                first = Some(t_open.elapsed().as_secs_f64() * 1000.0);
            }
            if at2 == 0.0 && t0.elapsed().as_secs_f64() > secs - 3.0 {
                at2 = t0.elapsed().as_secs_f64();
                polls2 = n;
            }
            while PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let n = shared.page_polls.load(Ordering::Relaxed);
        println!("page polls in {:.0} s: {}; first picture asked {:.0} ms after opening; the last {:.1} s: {:.0} pictures a second", secs, n,
            first.unwrap_or(f64::NAN), t0.elapsed().as_secs_f64() - at2, (n - polls2) as f64 / (t0.elapsed().as_secs_f64() - at2).max(0.1));

        // a picture of the window, its web content included
        let hdc = GetDC(hwnd);
        let mem = CreateCompatibleDC(hdc);
        let mut cr: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut cr);
        let (cw, chh) = (cr.right - cr.left, cr.bottom - cr.top);
        let bmp = CreateCompatibleBitmap(hdc, cw, chh);
        SelectObject(mem, bmp as HGDIOBJ);
        let ok = PrintWindow(hwnd, mem, 3 as PRINT_WINDOW_FLAGS); // PW_CLIENTONLY | PW_RENDERFULLCONTENT
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = cw;
        bi.bmiHeader.biHeight = -chh;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        let mut px = vec![0u8; (cw * chh * 4) as usize];
        GetDIBits(mem, bmp, 0, chh as u32, px.as_mut_ptr() as *mut c_void, &mut bi, DIB_RGB_COLORS);
        // a BMP file
        let mut f = Vec::new();
        let data = (cw * chh * 4) as u32;
        f.extend_from_slice(b"BM");
        f.extend_from_slice(&(54 + data).to_le_bytes());
        f.extend_from_slice(&[0, 0, 0, 0]);
        f.extend_from_slice(&54u32.to_le_bytes());
        f.extend_from_slice(&40u32.to_le_bytes());
        f.extend_from_slice(&cw.to_le_bytes());
        f.extend_from_slice(&(-chh).to_le_bytes());
        f.extend_from_slice(&1u16.to_le_bytes());
        f.extend_from_slice(&32u16.to_le_bytes());
        f.extend_from_slice(&[0u8; 24]);
        f.extend_from_slice(&px);
        std::fs::write(&out, f).unwrap();
        let lit = px.chunks(4).filter(|c| c[0] as u32 + c[1] as u32 + c[2] as u32 > 60).count();
        println!("picture: printwindow {} ; {} of {} pixels not black -> {}", ok, lit, cw * chh, out);

        stop.store(true, Ordering::Relaxed);
        audio.join().unwrap();
        (gui.hide.unwrap())(p);
        (gui.destroy.unwrap())(p);
        DestroyWindow(hwnd);
        ((*p).stop_processing.unwrap())(p);
        ((*p).deactivate.unwrap())(p);
        ((*p).destroy.unwrap())(p);
        println!("closed cleanly");
    }
}
