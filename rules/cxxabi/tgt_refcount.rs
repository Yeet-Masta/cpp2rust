// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: Ptr<libc::c_char>) -> Ptr<libc::c_char> {
    let bytes: Vec<u8> = a0.to_c_bytes().iter().map(|&c| c as u8).collect();
    match demangle(&bytes) {
        Some(name) => c_string(name.as_bytes()),
        None => Ptr::null(),
    }
}

fn f2() -> Ptr<libc::c_char> {
    match current_exception_type() {
        Some(name) => c_string(name.as_bytes()),
        None => Ptr::null(),
    }
}
