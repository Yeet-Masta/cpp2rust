// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{Ptr, VaArgs, cpp2rust_errno, format_va, with_foreign_errno};
use std::ffi::{CString, c_char};

// The message for the format, in which %m is what the error means.
fn log(priority: i32, format: &[u8], va: impl VaArgs, error: i32) {
    let mut expanded = Vec::new();
    let mut rest = format.iter().copied();
    while let Some(c) = rest.next() {
        if c != b'%' {
            expanded.push(c);
            continue;
        }
        match rest.next() {
            Some(b'm') => {
                let message = nix::errno::Errno::from_raw(error).desc();
                expanded.extend(message.replace('%', "%%").bytes());
            }
            next => expanded.extend([c].into_iter().chain(next)),
        }
    }
    let message = CString::new(format_va(&expanded, va)).unwrap_or_default();
    with_foreign_errno(|| unsafe {
        libc::syslog(priority, c"%s".as_ptr(), message.as_ptr());
    });
}

pub fn c_syslog(priority: i32, format: Ptr<i8>, va: impl VaArgs) {
    let error = cpp2rust_errno().read();
    log(priority, &format.to_c_u8_bytes(), va, error);
}

pub fn c_openlog(name: Ptr<i8>, options: i32, facility: i32) {
    let name: *const c_char = if name.is_null() {
        std::ptr::null()
    } else {
        // The C library keeps the pointer.
        CString::new(name.to_c_u8_bytes())
            .expect("no zero is in a C string")
            .into_raw()
    };
    unsafe { libc::openlog(name, options, facility) }
}

/// The functions of the unsafe model.
pub mod unsafe_syslog {
    use crate::VaArgs;
    use std::ffi::{CStr, c_char};

    /// # Safety
    /// The format has to be a C string.
    pub unsafe fn syslog(priority: i32, format: *const c_char, va: impl VaArgs) {
        let error = unsafe { crate::cpp2rust_errno_unsafe().read() };
        let format = unsafe { CStr::from_ptr(format) };
        super::log(priority, format.to_bytes(), va, error);
    }
}
