// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn t1() -> ::libc::group {
    std::mem::zeroed()
}

unsafe extern "C" {
    fn f1(a0: u32) -> *mut ::libc::group;
    fn f2(a0: *const libc::c_char) -> *mut ::libc::group;
}
