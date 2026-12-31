// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe extern "C" {
    fn f1(
        a0: *mut ::libc::c_void,
        a1: usize,
        a2: i32,
        a3: i32,
        a4: i32,
        a5: i64,
    ) -> *mut ::libc::c_void;
    fn f2(a0: *mut ::libc::c_void, a1: usize) -> i32;
    fn f3(a0: *mut ::libc::c_void, a1: usize, a2: i32) -> i32;
    fn f4(a0: *mut ::libc::c_void, a1: usize, a2: i32) -> i32;
    fn f5(a0: *mut ::libc::c_void, a1: usize, a2: i32) -> i32;
    fn f6(a0: *const ::libc::c_void, a1: usize) -> i32;
    fn f7(a0: *const ::libc::c_void, a1: usize) -> i32;
}

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn f8(a0: *mut ::libc::c_void, a1: usize, a2: usize, a3: i32, ...) -> *mut ::libc::c_void;
}
