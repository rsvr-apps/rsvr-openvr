//! Helpers the generated wrappers call.

use crate::Result;
use core::ffi::{CStr, c_char};

pub(crate) fn cstring(s: &str) -> Result<std::ffi::CString> {
    Ok(std::ffi::CString::new(s)?)
}

/// A NUL-terminated string OpenVR wrote into our buffer.
pub(crate) fn string_from_buf(buf: &[u8]) -> String {
    let end = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
    String::from_utf8_lossy(&buf[..end]).into_owned()
}

/// A static string OpenVR returned (null → empty).
///
/// # Safety
/// `p` must be null or a valid C string.
pub(crate) unsafe fn string_from_ptr(p: *const c_char) -> String {
    if p.is_null() { String::new() } else { unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned() }
}
