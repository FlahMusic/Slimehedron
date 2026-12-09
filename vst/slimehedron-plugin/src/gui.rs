//! The window (CLAP gui -> VST3 IPlugView through clap-wrapper). Filled in by the window ticket.
use std::ffi::{c_void, CStr};

pub struct Gui;

pub fn extension(_id: &CStr) -> Option<*const c_void> {
    None
}
