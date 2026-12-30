//! The window: WebView2 (through wry) as a child of the host's window (CLAP gui; clap-wrapper makes it the VST3
//! IPlugView). The page (ui/index.html) is studio's screen; the site's own art and font are served beside it.
//!
//! The page asks `slime://localhost/state` for the engine's picture (the tank, the chord, the levels, every parameter)
//! about 30 times a second, and sends what a person does as one line of text each (`p <id> <value>`, `tap <x> <y>`,
//! `clear`, `note <key>`, `seq <a|b> <k> <on> <deg> <vel> <dr>`, `pat <lane> <bits>`). Everything goes through
//! `Shared`, so closing the window never touches the music.

use crate::params::{table, Kind};
use crate::shared::{Cmd, Shared};
use clap_sys::ext::gui::*;
use clap_sys::plugin::clap_plugin;
use raw_window_handle::{HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle};
use std::borrow::Cow;
use std::ffi::{c_char, c_void, CStr};
use std::fmt::Write;
use std::num::NonZeroIsize;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use wry::http::{Request, Response};
use wry::{dpi, Rect, WebContext, WebView, WebViewBuilder};

pub const W: u32 = 1440;
pub const H: u32 = 900;

pub struct Gui {
    webview: Option<WebView>,
    ctx: Option<WebContext>,
    w: u32,
    h: u32,
    scale: f64,
}

struct Parent(isize);
impl HasWindowHandle for Parent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let h = NonZeroIsize::new(self.0).ok_or(HandleError::Unavailable)?;
        let raw = RawWindowHandle::Win32(Win32WindowHandle::new(h));
        // SAFETY: the host keeps its window alive while our view is attached to it (CLAP gui contract)
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

static PAGE: &str = include_str!("../ui/index.html");
static FILES: &[(&str, &str, &[u8])] = &[
    ("/doodle.js", "text/javascript", include_bytes!("../../../doodle.js")),
    ("/rings.js", "text/javascript", include_bytes!("../ui/rings.js")),
    ("/draw.js", "text/javascript", include_bytes!("../ui/draw.js")),
    ("/goo.js", "text/javascript", include_bytes!("../ui/goo.js")),
    ("/bg.webp", "image/webp", include_bytes!("../../../bg-desktop.webp")),
    ("/logo.png", "image/png", include_bytes!("../../../slimelogo.png")),
    ("/mix-bass.png", "image/png", include_bytes!("../../../mixslime_bass.png")),
    ("/mix-drum.png", "image/png", include_bytes!("../../../mixslime_drum.png")),
    ("/mix-keys.png", "image/png", include_bytes!("../../../mixslime_keys.png")),
    ("/kit-pop.png", "image/png", include_bytes!("../../../kits/kit-pop.png")),
    ("/kit-rock.png", "image/png", include_bytes!("../../../kits/kit-rock.png")),
    ("/kit-disco.png", "image/png", include_bytes!("../../../kits/kit-disco.png")),
    ("/kit-bossa.png", "image/png", include_bytes!("../../../kits/kit-bossa.png")),
    ("/kit-jazz.png", "image/png", include_bytes!("../../../kits/kit-jazz.png")),
    ("/mini-pink.png", "image/png", include_bytes!("../../../minis/pink1.png")),
    ("/mini-grn.png", "image/png", include_bytes!("../../../minis/grn.png")),
    ("/mini-teal.png", "image/png", include_bytes!("../../../minis/teal.png")),
    ("/mini-violet.png", "image/png", include_bytes!("../../../minis/violet.png")),
    ("/mini-orange.png", "image/png", include_bytes!("../../../minis/orange.png")),
    ("/mini-pear.png", "image/png", include_bytes!("../../../minis/pear1.png")),
    ("/mini-blue.png", "image/png", include_bytes!("../../../minis/blue1.png")),
    ("/mini-bo.png", "image/png", include_bytes!("../../../minis/bo.png")),
    ("/quicksand.woff2", "font/woff2", include_bytes!("../../../fonts/quicksand-latin.woff2")),
];

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// the parameter table, once: ids, names, ranges, kinds, choices
pub fn meta_json() -> String {
    let mut o = String::from("[");
    for (i, p) in table().iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        let (kind, opts) = match p.kind {
            Kind::Float => ("float", String::new()),
            Kind::Int => ("int", String::new()),
            Kind::Bool => ("bool", String::new()),
            Kind::Enum(n) => ("enum", n.iter().map(|s| format!("\"{}\"", esc(s))).collect::<Vec<_>>().join(",")),
        };
        let _ = write!(o, "{{\"id\":{},\"name\":\"{}\",\"module\":\"{}\",\"min\":{},\"max\":{},\"def\":{},\"kind\":\"{}\",\"opts\":[{}]}}",
            p.id, esc(p.name), esc(p.module), p.min, p.max, p.def, kind, opts);
    }
    o.push(']');
    o
}

/// each rhythm's first bar as a drum pattern (the "start from the rhythm" button): 8 lanes of 16 bits a kit
pub fn kits_json() -> String {
    use slimehedron_core::band::{tables::{KIT_NAME, KIT_STEPS}, PLANE_NAME, PLANE_V};
    let mut o = String::from("{\"lanes\":[");
    o.push_str(&PLANE_NAME.iter().map(|n| format!("\"{}\"", n)).collect::<Vec<_>>().join(","));
    o.push_str("],\"kits\":[");
    for (k, name) in KIT_NAME.iter().enumerate() {
        if k > 0 {
            o.push(',');
        }
        let bits: Vec<String> = PLANE_V.iter().map(|&v| ((KIT_STEPS[k][v] & 0xFFFF) as u16).to_string()).collect();
        let _ = write!(o, "{{\"name\":\"{}\",\"pat\":[{}]}}", name, bits.join(","));
    }
    o.push_str("]}");
    o
}

/// every scale's notes in cents (the page names the sequencer's notes with them)
pub fn scales_json() -> String {
    let v: Vec<String> = slimehedron_core::music::scales::SCALES.iter()
        .map(|s| format!("[{}]", s.cents.iter().map(|c| format!("{}", c)).collect::<Vec<_>>().join(","))).collect();
    format!("[{}]", v.join(","))
}

/// every parameter's value: "p":{id:value,...}
fn write_params(o: &mut String, sh: &Shared) {
    o.push_str("\"p\":{");
    for (i, p) in table().iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        let _ = write!(o, "\"{}\":{}", p.id, sh.get(i));
    }
    o.push('}');
}

/// the engine's picture now (the tank, the chord, the bar, the levels, the MIDI link), without the braces
fn write_view(o: &mut String, sh: &Shared) {
    let _ = write!(o, "\"mts\":{},\"mtsc\":{}", crate::mts::STATUS.load(Ordering::Relaxed), crate::mts::clients_now());
    if let Ok(v) = sh.view.lock() {
        let _ = write!(o, ",\"src\":[{:.3},{:.3},{:.3},{:.3}]", v.src[0], v.src[1], v.src[2], v.src[3]);
        let f = |x: f32| (x * 10.0).round() / 10.0;
        o.push_str(",\"walls\":[");
        for (i, w) in v.walls.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(o, "[{},{},{},{},{:.2},{:.2}]", f(w[0]), f(w[1]), f(w[2]), f(w[3]), w[4], w[5]);
        }
        o.push_str("],\"mids\":[");
        for (i, m) in v.mids.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(o, "[{},{}]", f(m[0]), f(m[1]));
        }
        let _ = write!(o, "],\"disk\":{},\"imp\":{},\"seams\":[", f(v.disk), v.imp);
        for (i, q) in v.seams.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(o, "[{},{},{},{},{},{}]", f(q[0]), f(q[1]), f(q[2]), f(q[3]), q[4], q[5]);
        }
        o.push_str("],\"faces\":[");
        for (i, (pts, deg, fl)) in v.faces.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(o, "[{},{:.2},[", deg, fl);
            for (j, q) in pts.iter().enumerate() {
                if j > 0 {
                    o.push(',');
                }
                let _ = write!(o, "{},{},{}", f(q[0]), f(q[1]), f(q[2]));
            }
            o.push_str("]]");
        }
        o.push_str("],\"worms\":[");
        for (i, q) in v.worms.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(o, "[{},{},{:.1},{:.3},{:.3},{:.3},{:.3}]", f(q[0]), f(q[1]), q[2], q[3], q[4], q[5], q[6]);
        }
        let _ = write!(o, "],\"td\":{},\"seeds\":[", v.td);
        for (i, q) in v.seeds.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(o, "[{},{}]", f(q[0]), f(q[1]));
        }
        o.push_str("],\"balls\":[");
        for (i, b) in v.balls.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(o, "[{},{},{:.3}]", f(b[0]), f(b[1]), b[2]);
        }
        o.push_str("],\"drops\":[");
        for (i, d) in v.drops.iter().take(1200).enumerate() {
            if i > 0 {
                o.push(',');
            }
            let _ = write!(o, "[{},{},{:.2}]", f(d[0]), f(d[1]), d[2]);
        }
        let _ = write!(o, "],\"fill\":{:.3},\"rot\":{:.4},\"root\":{},\"chord\":{},\"next\":{},\"pc\":{},\"minor\":{},\"npc\":{},\"bar\":{},\"step\":{},\"playing\":{},\"burst\":{:.3},\"lit\":{},\"level\":[{:.4},{:.4},{:.4},{:.4}]",
            v.fill, v.rot, v.root, v.chord, v.next, v.chord_pc, v.chord_minor, v.next_pc, v.bar, v.step, v.playing, v.burst, v.seq_lit, v.level[0], v.level[1], v.level[2], v.level[3]);
        let _ = write!(o, ",\"inbar\":{},\"spb\":{},\"meter\":[{},{}],\"bpm\":{:.2},\"asleep\":{},\"free\":{},\"keys\":[{},{},{},{}]", v.in_bar, v.spb, v.meter[0], v.meter[1], v.bpm, v.asleep, v.free,
            v.keys[0] as u32, (v.keys[0] >> 32) as u32, v.keys[1] as u32, (v.keys[1] >> 32) as u32);
    }
}

/// the song's parts that are not parameters: the sequencer's steps, the step grid, the pattern
fn write_extra(o: &mut String, sh: &Shared) {
    let e = sh.extra.lock().map(|e| e.clone()).unwrap_or_else(|e| e.into_inner().clone());
    let _ = write!(o, "\"draw\":{},\"seq\":[", sh.draw_gen.load(Ordering::Acquire));
    for (r, row) in [e.a, e.b].iter().enumerate() {
        if r > 0 {
            o.push(',');
        }
        o.push('[');
        for (k, s) in row.iter().enumerate() {
            if k > 0 {
                o.push(',');
            }
            let _ = write!(o, "[{},{},{:.3},{}]", s.on as u8, s.deg, s.vel, s.dr);
        }
        o.push(']');
    }
    let _ = write!(o, "],\"grid\":{{\"bars\":{},\"steps\":[", e.grid.bars);
    for (i, b) in e.grid.steps.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        let _ = write!(o, "\"{}\"", b);
    }
    o.push_str("],\"vel\":[");
    let mut first = true;
    for r in 0..slimehedron_core::band::NGRID {
        for i in 0..64 {
            let (v, p) = (e.grid.vel[r][i], e.grid.prob[r][i]);
            if v != 100 || p != 100 {
                if !first {
                    o.push(',');
                }
                first = false;
                let _ = write!(o, "[{},{},{},{}]", r, i, v, p);
            }
        }
    }
    o.push_str("]},\"rings\":[");
    let mut first = true;
    for (k, id) in crate::params::RING_KNOBS.iter().enumerate() {
        for q in 0..slimehedron_core::studio::ring::NSRC {
            let d = e.rings.get(k, q);
            if d != 0.0 {
                let _ = write!(o, "{}[{},{},{:.4}]", if first { "" } else { "," }, id, q, d);
                first = false;
            }
        }
    }
    o.push_str("],\"pat\":[");
    for (l, b) in e.pat.iter().enumerate() {
        if l > 0 {
            o.push(',');
        }
        let _ = write!(o, "{}", b);
    }
    o.push(']');
}

/// everything at once: the parameters, the picture, the steps and the pattern
pub fn state_json(sh: &Shared) -> String {
    let mut o = String::with_capacity(16384);
    o.push('{');
    write_params(&mut o, sh);
    o.push(',');
    write_view(&mut o, sh);
    o.push(',');
    write_extra(&mut o, sh);
    o.push('}');
    o
}

/// the picture alone, for the page's animation (asked for every frame)
pub fn frame_json(sh: &Shared) -> String {
    let mut o = String::with_capacity(12288);
    o.push('{');
    write_view(&mut o, sh);
    o.push('}');
    o
}

/// the controls' values alone (asked for a few times a second, and after the page changes one)
pub fn params_json(sh: &Shared) -> String {
    let mut o = String::with_capacity(4096);
    o.push('{');
    write_params(&mut o, sh);
    o.push(',');
    write_extra(&mut o, sh);
    o.push('}');
    o
}

/// one line from the page
pub fn command(sh: &Shared, line: &str) {
    let w: Vec<&str> = line.split_whitespace().collect();
    match w.as_slice() {
        ["p", id, v] => {
            if let (Ok(id), Ok(v)) = (id.parse::<u32>(), v.parse::<f64>()) {
                if let Some((i, _)) = crate::params::by_id(id) {
                    sh.set_from_ui(i, v);
                }
            }
        }
        ["tap", x, y] => {
            if let (Ok(x), Ok(y)) = (x.parse::<f64>(), y.parse::<f64>()) {
                if x.is_finite() && y.is_finite() {
                    if let Ok(mut c) = sh.cmds.lock() {
                        if c.len() < 64 {
                            c.push(Cmd::Tap(x, y));
                        }
                    }
                }
            }
        }
        ["strum", a, b, c, d] => {
            if let (Ok(a), Ok(b), Ok(c), Ok(d)) = (a.parse::<f64>(), b.parse::<f64>(), c.parse::<f64>(), d.parse::<f64>()) {
                if a.is_finite() && b.is_finite() && c.is_finite() && d.is_finite() {
                    if let Ok(mut q) = sh.cmds.lock() {
                        if q.len() < 64 {
                            q.push(Cmd::Strum(a, b, c, d));
                        }
                    }
                }
            }
        }
        ["seed", x, y] => {
            if let (Ok(x), Ok(y)) = (x.parse::<f64>(), y.parse::<f64>()) {
                if x.is_finite() && y.is_finite() {
                    if let Ok(mut q) = sh.cmds.lock() {
                        if q.len() < 64 {
                            q.push(Cmd::Seed(x, y));
                        }
                    }
                }
            }
        }
        ["flick", w] => {
            if let Ok(w) = w.parse::<f64>() {
                if w.is_finite() {
                    if let Ok(mut q) = sh.cmds.lock() {
                        q.push(Cmd::Flick(w.clamp(-0.08, 0.08)));
                    }
                }
            }
        }
        ["clear"] => {
            if let Ok(mut c) = sh.cmds.lock() {
                c.push(Cmd::Clear);
            }
        }
        ["note", k] => {
            if let Ok(k) = k.parse::<u8>() {
                if let Ok(mut c) = sh.cmds.lock() {
                    if c.len() < 64 && k < 128 {
                        c.push(Cmd::Note(k));
                    }
                }
            }
        }
        ["noteoff", k] => {
            if let Ok(k) = k.parse::<u8>() {
                if let Ok(mut c) = sh.cmds.lock() {
                    // never dropped for a full queue: a lost one would leave the note on
                    if k < 128 { c.push(Cmd::NoteOff(k)); }
                }
            }
        }
        // the last bars as MIDI: dragged into the DAW, or shown in Explorer ("band": all four parts)
        [how @ ("drag" | "midifile"), part] => {
            let part = (*part != "band").then_some(*part);
            let file = data_dir().and_then(|d| sh.take.lock().ok()?.write(part, &d.with_file_name("MIDI")));
            match (file, *how) {
                (Some(f), "drag") => crate::drag::start(f, sh.hwnd.load(Ordering::Relaxed)),
                (Some(f), _) => crate::drag::show(&f),
                _ => {}
            }
        }
        ["ring", id, q, v] => {
            if let Ok(mut e) = sh.extra.lock() { crate::shared::ring_line(&mut e.rings, id, q, v); }
            sh.extra_gen.fetch_add(1, Ordering::Release);
            sh.gen.fetch_add(1, Ordering::Release);
        }
        ["seq", row, k, on, deg, vel, dr] => {
            if let (Ok(k), Ok(on), Ok(deg), Ok(vel), Ok(dr)) = (k.parse::<usize>(), on.parse::<u8>(), deg.parse::<i32>(), vel.parse::<f64>(), dr.parse::<u8>()) {
                if k < 8 && vel.is_finite() {
                    if let Ok(mut e) = sh.extra.lock() {
                        let s = slimehedron_core::studio::seq::Step { on: on != 0, deg: deg.clamp(0, 14), vel: vel.clamp(0.0, 1.0), dr: dr % 8 };
                        if *row == "b" {
                            e.b[k] = s;
                        } else {
                            e.a[k] = s;
                        }
                    }
                    sh.extra_gen.fetch_add(1, Ordering::Release);
                    sh.gen.fetch_add(1, Ordering::Release);
                }
            }
        }
        [k @ ("grid" | "gridvel" | "gridprob" | "gridbars"), ..] => {
            let _ = k;
            let ok = match sh.extra.lock() {
                Ok(mut e) => crate::shared::grid_line(&mut e.grid, line),
                Err(_) => false,
            };
            if ok {
                sh.extra_gen.fetch_add(1, Ordering::Release);
                sh.gen.fetch_add(1, Ordering::Release);
            }
        }
        ["gridfrom", kit] => {
            if let Ok(k) = kit.parse::<usize>() {
                if let Ok(mut e) = sh.extra.lock() {
                    e.grid = slimehedron_core::band::Grid::from_kit(k);
                }
                sh.extra_gen.fetch_add(1, Ordering::Release);
                sh.gen.fetch_add(1, Ordering::Release);
            }
        }
        ["draw", t] => {
            if let Some(d) = sh.take_drawing(t) {
                if let Ok(mut e) = sh.extra.lock() {
                    e.drawing = Some(d);
                }
                sh.draw_gen.fetch_add(1, Ordering::Release);
                sh.extra_gen.fetch_add(1, Ordering::Release);
                sh.gen.fetch_add(1, Ordering::Release);
            }
        }
        ["pat", l, bits] => {
            if let (Ok(l), Ok(bits)) = (l.parse::<usize>(), bits.parse::<u16>()) {
                if l < 8 {
                    if let Ok(mut e) = sh.extra.lock() {
                        e.pat[l] = bits;
                    }
                    sh.extra_gen.fetch_add(1, Ordering::Release);
                    sh.gen.fetch_add(1, Ordering::Release);
                }
            }
        }
        _ => {}
    }
}

fn respond(sh: &Shared, path: &str) -> Response<Cow<'static, [u8]>> {
    let ok = |ct: &str, body: Cow<'static, [u8]>| {
        Response::builder().header("Content-Type", ct).header("Cache-Control", "no-store").body(body).unwrap()
    };
    match path {
        "/" | "/index.html" => ok("text/html; charset=utf-8", Cow::Borrowed(PAGE.as_bytes())),
        "/state" => {
            sh.page_polls.fetch_add(1, Ordering::Relaxed);
            ok("application/json", Cow::Owned(state_json(sh).into_bytes()))
        }
        "/frame" => {
            sh.page_polls.fetch_add(1, Ordering::Relaxed);
            ok("application/json", Cow::Owned(frame_json(sh).into_bytes()))
        }
        "/params" => ok("application/json", Cow::Owned(params_json(sh).into_bytes())),
        "/draw" => {
            let t = sh.extra.lock().ok().and_then(|e| e.drawing.as_ref().map(|d| d.text.clone())).unwrap_or_default();
            ok("text/plain", Cow::Owned(t.into_bytes()))
        }
        "/meta" => ok("application/json", Cow::Owned(meta_json().into_bytes())),
        "/kits" => ok("application/json", Cow::Owned(kits_json().into_bytes())),
        "/scales" => ok("application/json", Cow::Owned(scales_json().into_bytes())),
        _ => match FILES.iter().find(|(p, _, _)| *p == path) {
            Some((_, ct, b)) => ok(ct, Cow::Borrowed(b)),
            None => Response::builder().status(404).body(Cow::Borrowed(&b""[..])).unwrap(),
        },
    }
}

fn data_dir() -> Option<std::path::PathBuf> {
    // WebView2 needs a folder it may write to; next to the host's .exe (its default) is often Program Files
    std::env::var_os("LOCALAPPDATA").map(|d| std::path::PathBuf::from(d).join("Slimehedron").join("WebView2"))
}

fn build(sh: Arc<Shared>, parent: isize, w: u32, h: u32, ctx: &mut WebContext) -> Option<WebView> {
    let s1 = sh.clone();
    let s2 = sh;
    WebViewBuilder::new_with_web_context(ctx)
        .with_custom_protocol("slime".into(), move |_id, req: Request<Vec<u8>>| respond(&s1, req.uri().path()))
        .with_ipc_handler(move |req: Request<String>| {
            for line in req.body().lines().take(256) {
                command(&s2, line);
            }
        })
        .with_url("slime://localhost/")
        .with_background_color((236, 228, 250, 255))
        .with_devtools(cfg!(debug_assertions))
        .with_bounds(Rect { position: dpi::PhysicalPosition::new(0, 0).into(), size: dpi::PhysicalSize::new(w, h).into() })
        .build_as_child(&Parent(parent))
        .ok()
}

unsafe fn gui<'a>(p: *const clap_plugin) -> Option<&'a mut Gui> {
    crate::inst(p).gui.as_mut()
}

unsafe extern "C" fn is_api_supported(_p: *const clap_plugin, api: *const c_char, floating: bool) -> bool {
    !floating && !api.is_null() && CStr::from_ptr(api) == CLAP_WINDOW_API_WIN32
}
unsafe extern "C" fn get_preferred_api(_p: *const clap_plugin, api: *mut *const c_char, floating: *mut bool) -> bool {
    *api = CLAP_WINDOW_API_WIN32.as_ptr();
    *floating = false;
    true
}
unsafe extern "C" fn create(p: *const clap_plugin, api: *const c_char, floating: bool) -> bool {
    if !is_api_supported(p, api, floating) {
        return false;
    }
    crate::inst(p).gui = Some(Gui { webview: None, ctx: None, w: W, h: H, scale: 1.0 });
    true
}
unsafe extern "C" fn destroy(p: *const clap_plugin) {
    crate::inst(p).shared.hwnd.store(0, Ordering::Relaxed);
    crate::inst(p).gui = None;
}
unsafe extern "C" fn set_scale(p: *const clap_plugin, scale: f64) -> bool {
    if let Some(g) = gui(p) {
        if scale.is_finite() && scale > 0.25 && scale < 8.0 {
            g.w = (W as f64 * scale).round() as u32;
            g.h = (H as f64 * scale).round() as u32;
            g.scale = scale;
        }
    }
    true
}
unsafe extern "C" fn get_size(p: *const clap_plugin, w: *mut u32, h: *mut u32) -> bool {
    match gui(p) {
        Some(g) => {
            *w = g.w;
            *h = g.h;
            true
        }
        None => false,
    }
}
unsafe extern "C" fn can_resize(_p: *const clap_plugin) -> bool {
    true
}
unsafe extern "C" fn get_resize_hints(_p: *const clap_plugin, hints: *mut clap_gui_resize_hints) -> bool {
    let h = &mut *hints;
    h.can_resize_horizontally = true;
    h.can_resize_vertically = true;
    h.preserve_aspect_ratio = false;
    h.aspect_ratio_width = W;
    h.aspect_ratio_height = H;
    true
}
unsafe extern "C" fn adjust_size(p: *const clap_plugin, w: *mut u32, h: *mut u32) -> bool {
    let s = gui(p).map_or(1.0, |g| g.scale);
    *w = (*w).max((960.0 * s) as u32);
    *h = (*h).max((620.0 * s) as u32);
    true
}
unsafe extern "C" fn set_size(p: *const clap_plugin, w: u32, h: u32) -> bool {
    if let Some(g) = gui(p) {
        g.w = w;
        g.h = h;
        if let Some(v) = g.webview.as_ref() {
            let _ = v.set_bounds(Rect { position: dpi::PhysicalPosition::new(0, 0).into(), size: dpi::PhysicalSize::new(w, h).into() });
        }
        return true;
    }
    false
}
unsafe extern "C" fn set_parent(p: *const clap_plugin, win: *const clap_window) -> bool {
    let i = crate::inst(p);
    let sh = i.shared.clone();
    let Some(g) = i.gui.as_mut() else { return false };
    if win.is_null() || (*win).api.is_null() || CStr::from_ptr((*win).api) != CLAP_WINDOW_API_WIN32 {
        return false;
    }
    let hwnd = (*win).specific.win32 as isize;
    sh.hwnd.store(hwnd, Ordering::Relaxed);
    if g.ctx.is_none() {
        g.ctx = Some(WebContext::new(data_dir()));
    }
    let (w, h) = (g.w, g.h);
    g.webview = build(sh, hwnd, w, h, g.ctx.as_mut().unwrap());
    g.webview.is_some()
}
unsafe extern "C" fn set_transient(_p: *const clap_plugin, _w: *const clap_window) -> bool {
    false
}
unsafe extern "C" fn suggest_title(_p: *const clap_plugin, _t: *const c_char) {}
unsafe extern "C" fn show(p: *const clap_plugin) -> bool {
    if let Some(v) = gui(p).and_then(|g| g.webview.as_ref()) {
        let _ = v.set_visible(true);
    }
    true
}
unsafe extern "C" fn hide(p: *const clap_plugin) -> bool {
    if let Some(v) = gui(p).and_then(|g| g.webview.as_ref()) {
        let _ = v.set_visible(false);
    }
    true
}

static GUI: clap_plugin_gui = clap_plugin_gui {
    is_api_supported: Some(is_api_supported),
    get_preferred_api: Some(get_preferred_api),
    create: Some(create),
    destroy: Some(destroy),
    set_scale: Some(set_scale),
    get_size: Some(get_size),
    can_resize: Some(can_resize),
    get_resize_hints: Some(get_resize_hints),
    adjust_size: Some(adjust_size),
    set_size: Some(set_size),
    set_parent: Some(set_parent),
    set_transient: Some(set_transient),
    suggest_title: Some(suggest_title),
    show: Some(show),
    hide: Some(hide),
};

pub fn extension(id: &CStr) -> Option<*const c_void> {
    if id == CLAP_EXT_GUI {
        Some(&GUI as *const _ as *const c_void)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_page_gets_json_and_commands_reach_the_engine() {
        let sh = Shared::new();
        let m = meta_json();
        assert!(m.starts_with('[') && m.contains("\"name\":\"rhythm\"") && m.contains("\"disco\""));
        let s = state_json(&sh);
        assert!(s.starts_with("{\"p\":{\"1\":60") && s.ends_with("]}"), "{}", &s[..80]);
        command(&sh, "p 42 3");
        assert_eq!(sh.get(crate::params::by_id(42).unwrap().0), 3.0);
        command(&sh, "p 42 999");
        assert_eq!(sh.get(crate::params::by_id(42).unwrap().0), 10.0, "clamped to the range");
        command(&sh, "seq b 2 0 9 0.5 3");
        assert_eq!(sh.extra.lock().unwrap().b[2].deg, 9);
        command(&sh, "pat 1 4369");
        assert_eq!(sh.extra.lock().unwrap().pat[1], 4369);
        command(&sh, "grid 6 18446744073709551615");
        command(&sh, "gridvel 6 3 50");
        command(&sh, "gridbars 2");
        {
            let e = sh.extra.lock().unwrap();
            assert_eq!((e.grid.steps[6], e.grid.vel[6][3], e.grid.bars), (u64::MAX, 50, 2));
        }
        command(&sh, "gridbars 3");
        assert_eq!(sh.extra.lock().unwrap().grid.bars, 2, "3 bars is not a grid length");
        assert!(state_json(&sh).contains("\"grid\":{\"bars\":2,\"steps\":[\"0\""));
        command(&sh, "tap 360 360");
        command(&sh, "note 300");
        command(&sh, "nonsense 1 2 3");
        assert_eq!(sh.cmds.lock().unwrap().len(), 1);
        // every file the page asks for is served
        assert!(frame_json(&sh).contains("\"spb\":") && !frame_json(&sh).contains("\"p\":{"), "the frame carries the picture, not the controls");
        // a wormhole on a solid's face goes out with its depth and how far its face turns (x y radius nx ny z nz)
        sh.view.lock().unwrap().worms.push([400.0, 300.0, 40.0, 0.6, 0.0, 0.8, -0.8]);
        assert!(frame_json(&sh).contains("\"worms\":[[400,300,40.0,0.600,0.000,0.800,-0.800]]"), "{}", frame_json(&sh));
        assert!(params_json(&sh).starts_with("{\"p\":{\"1\":60") && params_json(&sh).contains("\"seq\":["));
        for f in ["/", "/state", "/frame", "/params", "/meta", "/kits", "/scales", "/bg.webp", "/logo.png", "/kit-pop.png", "/quicksand.woff2", "/doodle.js", "/draw.js", "/draw"] {
            assert_eq!(respond(&sh, f).status(), 200, "{}", f);
        }
        assert_eq!(respond(&sh, "/../secret").status(), 404);
    }
}
