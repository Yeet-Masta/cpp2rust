// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{Ptr, VaArgs, cpp2rust_errno, format_va};

// The name of the program, the message, and what the error means.
fn message(format: Option<&[u8]>, va: impl VaArgs, error: Option<i32>) -> Vec<u8> {
    let program = std::env::args_os().next().unwrap_or_default();
    let program = std::path::Path::new(&program)
        .file_name()
        .unwrap_or_default();
    let mut line = program.as_encoded_bytes().to_vec();
    line.extend(b": ");
    if let Some(format) = format {
        line.extend(format_va(format, va));
        if error.is_some() {
            line.extend(b": ");
        }
    }
    if let Some(error) = error {
        line.extend(nix::errno::Errno::from_raw(error).desc().bytes());
    }
    line.push(b'\n');
    line
}

fn write(format: Ptr<i8>, va: impl VaArgs, error: Option<i32>) {
    let line = if format.is_null() {
        message(None, va, error)
    } else {
        format.with_c_bytes(|format| message(Some(format), va, error))
    };
    crate::c_stderr().with_mut(|file| file.write(&line));
}

pub fn c_warn(format: Ptr<i8>, va: impl VaArgs) {
    write(format, va, Some(cpp2rust_errno().read()));
}

pub fn c_warnx(format: Ptr<i8>, va: impl VaArgs) {
    write(format, va, None);
}

/// The functions of the unsafe model.
pub mod unsafe_err {
    use super::message;
    use crate::VaArgs;
    use std::ffi::CStr;

    unsafe fn write(format: *const libc::c_char, va: impl VaArgs, error: Option<i32>) {
        unsafe {
            let format = (!format.is_null()).then(|| CStr::from_ptr(format).to_bytes());
            let line = message(format, va, error);
            libc::fwrite(
                line.as_ptr().cast(),
                1,
                line.len(),
                crate::c_stderr_unsafe(),
            );
        }
    }

    /// # Safety
    /// The same as for the C function.
    pub unsafe fn warn(format: *const libc::c_char, va: impl VaArgs) {
        unsafe { write(format, va, Some(*libc::__errno_location())) }
    }

    /// # Safety
    /// The same as for the C function.
    pub unsafe fn warnx(format: *const libc::c_char, va: impl VaArgs) {
        unsafe { write(format, va, None) }
    }
}
