// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn t1() -> ::libc::utsname {
    std::mem::zeroed()
}

unsafe extern "C" {
    fn f1(a0: *mut ::libc::utsname) -> i32;
}
