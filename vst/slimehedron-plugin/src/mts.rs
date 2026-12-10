//! MTS-ESP, the microtuning link most synths that tune read (ODDSound, 0BSD: github.com/ODDSound/MTS-ESP): Slimehedron
//! is its MASTER while MIDI out's tuning is "MTS-ESP", so a client synth on another track plays each plain MIDI note at
//! the exact pitch Slimehedron meant. The link is ODDSound's own `LIBMTS.dll` in `Common Files\MTS-ESP` (the installer
//! puts it there when it is missing); this loads it the way their `libMTSMaster.cpp` does and calls the same functions.
//!
//! Register and deregister on the main thread (`on_main_thread`); the audio thread only writes notes' tunings.

use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::OnceLock;

type FnVoidPtr = unsafe extern "C" fn(*mut c_void);
type FnVoid = unsafe extern "C" fn();
type FnBool = unsafe extern "C" fn() -> bool;
type FnInt = unsafe extern "C" fn() -> i32;
type FnTunings = unsafe extern "C" fn(*const f64);
type FnTuning = unsafe extern "C" fn(f64, c_char);
type FnName = unsafe extern "C" fn(*const c_char);
type FnMulti = unsafe extern "C" fn(bool, i8);
type FnMultiTuning = unsafe extern "C" fn(f64, c_char, i8);
type FnMultiTunings = unsafe extern "C" fn(*const f64, i8);
type FnTable = unsafe extern "C" fn() -> *const f64;
type FnMultiTable = unsafe extern "C" fn(i8) -> *const f64;

pub struct Lib {
    register: FnVoidPtr,
    deregister: FnVoid,
    has_master: FnBool,
    clients: FnInt,
    set_all: FnTunings,
    set_one: FnTuning,
    set_name: FnName,
    multi: FnMulti,
    multi_one: FnMultiTuning,
    multi_all: FnMultiTunings,
    /// the client side, for the tests: what a synth reading the link would get
    pub table: Option<FnTable>,
    pub multi_table: Option<FnMultiTable>,
}

#[cfg(windows)]
mod sys {
    use std::ffi::c_void;
    #[link(name = "kernel32")]
    extern "system" {
        pub fn LoadLibraryW(name: *const u16) -> *mut c_void;
        pub fn GetProcAddress(m: *mut c_void, name: *const u8) -> *mut c_void;
    }
}

/// where ODDSound's installer puts the library (their libMTSMaster.cpp: FOLDERID_ProgramFilesCommon\MTS-ESP\LIBMTS.dll)
fn lib_path() -> Option<std::path::PathBuf> {
    let cf = std::env::var_os("CommonProgramW6432").or_else(|| std::env::var_os("CommonProgramFiles"))?;
    Some(std::path::Path::new(&cf).join("MTS-ESP").join("LIBMTS.dll"))
}

#[cfg(windows)]
fn load(path: Option<std::path::PathBuf>) -> Option<Lib> {
    use std::os::windows::ffi::OsStrExt;
    let path = path?;
    if !path.is_file() {
        return None;
    }
    let w: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    unsafe {
        let m = sys::LoadLibraryW(w.as_ptr());
        if m.is_null() {
            return None;
        }
        let f = |name: &str| -> *mut c_void {
            let mut n = name.as_bytes().to_vec();
            n.push(0);
            sys::GetProcAddress(m, n.as_ptr())
        };
        macro_rules! need {
            ($name:expr, $t:ty) => {{
                let p = f($name);
                if p.is_null() {
                    return None;
                }
                std::mem::transmute::<*mut c_void, $t>(p)
            }};
        }
        let table = f("MTS_GetTuningTable");
        let multi_table = f("MTS_GetMultiChannelTuningTable");
        Some(Lib {
            register: need!("MTS_RegisterMaster", FnVoidPtr),
            deregister: need!("MTS_DeregisterMaster", FnVoid),
            has_master: need!("MTS_HasMaster", FnBool),
            clients: need!("MTS_GetNumClients", FnInt),
            set_all: need!("MTS_SetNoteTunings", FnTunings),
            set_one: need!("MTS_SetNoteTuning", FnTuning),
            set_name: need!("MTS_SetScaleName", FnName),
            multi: need!("MTS_SetMultiChannel", FnMulti),
            multi_one: need!("MTS_SetMultiChannelNoteTuning", FnMultiTuning),
            multi_all: need!("MTS_SetMultiChannelNoteTunings", FnMultiTunings),
            table: if table.is_null() { None } else { Some(std::mem::transmute::<*mut c_void, FnTable>(table)) },
            multi_table: if multi_table.is_null() { None } else { Some(std::mem::transmute::<*mut c_void, FnMultiTable>(multi_table)) },
        })
    }
}
#[cfg(not(windows))]
fn load(_path: Option<std::path::PathBuf>) -> Option<Lib> {
    None
}

static L: OnceLock<Option<Lib>> = OnceLock::new();

/// the library, loaded once from where ODDSound puts it
pub fn lib() -> Option<&'static Lib> {
    L.get_or_init(|| load(lib_path())).as_ref()
}

/// the library from another file (the tests: the copy in vst/installer/mts), if none was loaded yet
#[cfg(test)]
pub fn lib_at(path: &std::path::Path) -> Option<&'static Lib> {
    L.get_or_init(|| load(Some(path.to_path_buf()))).as_ref()
}

/// The link's state, for the window: 0 off, 1 on (we are the master), 2 another master holds the link, 3 no LIBMTS.dll
pub static STATUS: AtomicU8 = AtomicU8::new(0);
/// how many synths are listening to the link (0 unless an instance is the master)
pub fn clients_now() -> i32 {
    if STATUS.load(Ordering::Relaxed) != 1 {
        return 0;
    }
    lib().map_or(0, |l| unsafe { (l.clients)() })
}

/// one instance at a time can be the master (the link has one)
static OWNER: AtomicBool = AtomicBool::new(false);

/// the parts' channels (0-based) that carry tunable notes: melody 1, bass 3, chords 4; the drums (2) keep the piano's
const PARTS: [i8; 3] = [0, 2, 3];

fn twelve() -> [f64; 128] {
    let mut t = [0.0; 128];
    for (k, v) in t.iter_mut().enumerate() {
        *v = 440.0 * 2f64.powf((k as f64 - 69.0) / 12.0);
    }
    t
}

pub struct Master {
    on: AtomicBool,
}

impl Master {
    pub fn is_on(&self) -> bool {
        self.on.load(Ordering::Acquire)
    }
    pub fn new() -> Master {
        Master { on: AtomicBool::new(false) }
    }
    /// Become the master (`want`) or stop being it. Main thread.
    pub fn want(&self, want: bool) {
        if want == self.is_on() {
            if !want && STATUS.load(Ordering::Relaxed) != 1 {
                STATUS.store(0, Ordering::Relaxed);
            }
            return;
        }
        if !want {
            if let Some(l) = lib() {
                unsafe {
                    for ch in PARTS {
                        (l.multi)(false, ch);
                    }
                    (l.deregister)();
                }
            }
            OWNER.store(false, Ordering::Release);
            self.on.store(false, Ordering::Release);
            STATUS.store(0, Ordering::Relaxed);
            return;
        }
        let Some(l) = lib() else {
            STATUS.store(3, Ordering::Relaxed);
            return;
        };
        unsafe {
            if (l.has_master)() || OWNER.swap(true, Ordering::AcqRel) {
                STATUS.store(2, Ordering::Relaxed);
                return;
            }
            (l.register)(std::ptr::null_mut());
            let t = twelve();
            (l.set_all)(t.as_ptr());
            for ch in PARTS {
                (l.multi)(true, ch);
                (l.multi_all)(t.as_ptr(), ch);
            }
            (l.set_name)(c"Slimehedron".as_ptr());
        }
        self.on.store(true, Ordering::Release);
        STATUS.store(1, Ordering::Relaxed);
    }
    /// A note-on is about to go out on `ch` (1-based) at `key`: tune that key to `hz`, on its part's own table and on the
    /// shared one (for a synth that reads only that). Audio thread; does nothing unless this instance is the master.
    #[inline]
    pub fn tune(&self, ch: u8, key: u8, hz: f64) {
        if !self.is_on() || !(hz > 0.0) || key > 127 {
            return;
        }
        if let Some(l) = lib() {
            unsafe {
                (l.set_one)(hz, key as c_char);
                (l.multi_one)(hz, key as c_char, (ch as i8 - 1).clamp(0, 15));
            }
        }
    }
    pub fn clients(&self) -> i32 {
        if !self.is_on() {
            return 0;
        }
        lib().map_or(0, |l| unsafe { (l.clients)() })
    }
}

impl Drop for Master {
    fn drop(&mut self) {
        self.want(false);
    }
}
