// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn f1(a0: i32, a1: *const libc::c_char) -> *mut libc::c_char {
    libc::setlocale(a0, a1)
}

unsafe fn f2(a0: i32) -> *mut libc::c_char {
    libc::nl_langinfo(a0)
}
