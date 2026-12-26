//! Logging to stderr, which is the realm's console.

use std::ffi::{c_char, c_int, CStr, CString};

pub const INFO: c_int = 4;
pub const WARN: c_int = 5;
pub const ERROR: c_int = 6;

/// Writes a C string to the log.
///
/// # Safety
/// `text` must point to a valid NUL-terminated string.
pub unsafe fn write(priority: c_int, text: *const c_char) {
    eprintln!("[{priority}] {}", CStr::from_ptr(text).to_string_lossy());
}

pub fn message(priority: c_int, text: String) {
    if let Ok(text) = CString::new(text) {
        unsafe { write(priority, text.as_ptr()) };
    }
}

macro_rules! info {
    ($($arg:tt)*) => { $crate::log::message($crate::log::INFO, format!($($arg)*)) };
}

macro_rules! warn {
    ($($arg:tt)*) => { $crate::log::message($crate::log::WARN, format!($($arg)*)) };
}

macro_rules! error {
    ($($arg:tt)*) => { $crate::log::message($crate::log::ERROR, format!($($arg)*)) };
}
