// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn f1(a0: *const libc::c_char, a1: *mut *mut libc::c_char, a2: i32) -> i64 {
    libc::strtoll(a0, a1, a2)
}

unsafe fn f2(a0: *const libc::c_char, a1: *mut *mut libc::c_char, a2: i32) -> u64 {
    libc::strtoull(a0, a1, a2)
}

fn f3(a0: i64) -> i64 {
    a0.abs()
}
