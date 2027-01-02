// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

unsafe fn f1(a0: *const libc::c_char) -> *mut libc::c_char {
    match demangle(std::ffi::CStr::from_ptr(a0).to_bytes()) {
        Some(name) => c_string_unsafe(name.as_bytes()),
        None => std::ptr::null_mut(),
    }
}

fn f2() -> *mut libc::c_char {
    match current_exception_type() {
        Some(name) => c_string_unsafe(name.as_bytes()),
        None => std::ptr::null_mut(),
    }
}
