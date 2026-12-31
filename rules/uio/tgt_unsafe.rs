// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn t1() -> ::libc::iovec {
    std::mem::zeroed()
}

unsafe extern "C" {
    fn f1(a0: i32, a1: *const ::libc::iovec, a2: i32) -> isize;
    fn f2(a0: i32, a1: *const ::libc::iovec, a2: i32) -> isize;
    fn f3(a0: i32, a1: *mut ::libc::c_void, a2: usize, a3: i64) -> isize;
    fn f4(a0: i32, a1: *const ::libc::c_void, a2: usize, a3: i64) -> isize;
}
