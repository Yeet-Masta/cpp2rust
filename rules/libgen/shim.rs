// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::Ptr;

unsafe extern "C" {
    #[cfg_attr(target_env = "gnu", link_name = "__xpg_basename")]
    pub fn basename(path: *mut libc::c_char) -> *mut libc::c_char;
    pub fn dirname(path: *mut libc::c_char) -> *mut libc::c_char;
}

fn dot() -> Ptr<i8> {
    Ptr::alloc_c_str(b".")
}

// The path without the slashes at its end, but for the first character.
fn without_slashes(path: &[u8]) -> usize {
    let end = path.iter().rposition(|&c| c != b'/');
    end.map_or(path.len().min(1), |last| last + 1)
}

/// The one of <libgen.h>, which may change the path.
pub fn c_basename(path: Ptr<i8>) -> Ptr<i8> {
    if path.is_null() || path.read() == 0 {
        return dot();
    }
    let bytes = path.with_c_bytes(|bytes| bytes.to_vec());
    let end = without_slashes(&bytes);
    if end < bytes.len() {
        path.offset(end).write(0);
    }
    if end == 1 {
        return path;
    }
    let slash = bytes[..end].iter().rposition(|&c| c == b'/');
    path.offset(slash.map_or(0, |slash| slash + 1))
}

pub fn c_dirname(path: Ptr<i8>) -> Ptr<i8> {
    if path.is_null() || path.read() == 0 {
        return dot();
    }
    let bytes = path.with_c_bytes(|bytes| bytes.to_vec());
    let end = without_slashes(&bytes);
    if bytes[..end] == *b"/" {
        // A path that starts with exactly two slashes is special.
        let end = if bytes == b"//" { 2 } else { 1 };
        if end < bytes.len() {
            path.offset(end).write(0);
        }
        return path;
    }
    let Some(slash) = bytes[..end].iter().rposition(|&c| c == b'/') else {
        return dot();
    };
    let mut end = without_slashes(&bytes[..slash]).max(1);
    if bytes[..slash].iter().all(|&c| c == b'/') && slash == 1 {
        end = 2;
    }
    path.offset(end).write(0);
    path
}
