//! A file dragged out of the window into the DAW (Windows' own drag and drop). The page says "drag" while the mouse button is
//! down; the drag itself starts a moment later from the host's message loop, never from inside the browser's own callback
//! (WebView2 forbids a nested message loop there).

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use windows::core::{Result, HSTRING};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::IDataObject;
use windows::Win32::System::Ole::{OleInitialize, OleUninitialize, DROPEFFECT_COPY};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::Shell::{BHID_DataObject, IShellItem, SHCreateItemFromParsingName, SHDoDragDrop};
use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, KillTimer, SetTimer, SM_SWAPBUTTON};

thread_local! { static NEXT: RefCell<Option<(PathBuf, isize)>> = const { RefCell::new(None) }; }

/// The file as Explorer would hand it over (a drop target reads it as a dropped file).
pub fn data(path: &Path) -> Result<IDataObject> {
    // SAFETY: plain shell calls on a path we wrote; COM is initialised by the caller
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
        item.BindToHandler(None, &BHID_DataObject)
    }
}

fn button_down() -> bool {
    // SAFETY: reads the mouse's state
    unsafe {
        let k = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
        GetAsyncKeyState(k.0 as i32) < 0
    }
}

unsafe extern "system" fn go(_h: HWND, _m: u32, id: usize, _t: u32) {
    let _ = KillTimer(None, id);
    let Some((path, hwnd)) = NEXT.with(|n| n.borrow_mut().take()) else { return };
    // let go before the drag began: nothing to drop (Windows would drop it right where the mouse is)
    if !button_down() || OleInitialize(None).is_err() {
        return;
    }
    if let Ok(d) = data(&path) {
        let _ = SHDoDragDrop(Some(HWND(hwnd as *mut _)), &d, None, DROPEFFECT_COPY);
    }
    OleUninitialize();
}

/// Drag this file, from the window `hwnd`, as soon as the message loop comes round.
pub fn start(path: PathBuf, hwnd: isize) {
    NEXT.with(|n| *n.borrow_mut() = Some((path, hwnd)));
    // SAFETY: a one-shot timer on this thread; `go` ends it
    unsafe { SetTimer(None, 0, 1, Some(go)) };
}

/// Explorer, with the file picked out (for a DAW that takes no drops from here).
pub fn show(path: &Path) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", path.display())).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::{DVASPECT_CONTENT, FORMATETC, TYMED_HGLOBAL};
    use windows::Win32::System::Ole::{ReleaseStgMedium, CF_HDROP};
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};

    /// What a DAW reads from the drop: one file, ours.
    #[test]
    fn a_drop_carries_the_file() {
        let f = std::env::temp_dir().join(format!("slime drag {}.mid", std::process::id()));
        std::fs::write(&f, b"MThd").unwrap();
        unsafe {
            OleInitialize(None).unwrap();
            {
                let d = data(&f).unwrap();
                let want = FORMATETC { cfFormat: CF_HDROP.0, ptd: std::ptr::null_mut(), dwAspect: DVASPECT_CONTENT.0, lindex: -1, tymed: TYMED_HGLOBAL.0 as u32 };
                let mut m = d.GetData(&want).unwrap();
                let h = HDROP(m.u.hGlobal.0);
                let mut buf = [0u16; 512];
                assert_eq!(DragQueryFileW(h, u32::MAX, None), 1);
                let n = DragQueryFileW(h, 0, Some(&mut buf)) as usize;
                assert_eq!(std::fs::canonicalize(String::from_utf16_lossy(&buf[..n])).unwrap(), std::fs::canonicalize(&f).unwrap());
                ReleaseStgMedium(&mut m);
            }
            OleUninitialize();
        }
        std::fs::remove_file(f).unwrap();
    }
}
