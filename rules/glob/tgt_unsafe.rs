// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn t1() -> ::libc::glob_t {
    std::mem::zeroed()
}

unsafe fn f1(
    a0: *const libc::c_char,
    a1: i32,
    a2: Option<unsafe fn(*const libc::c_char, i32) -> i32>,
    a3: *mut ::libc::glob_t,
) -> i32 {
    libc::glob(
        a0,
        a1,
        std::mem::transmute::<
            Option<unsafe fn(*const libc::c_char, i32) -> i32>,
            Option<extern "C" fn(*const libc::c_char, i32) -> i32>,
        >(a2),
        a3,
    )
}

unsafe fn f2(a0: *mut ::libc::glob_t) {
    libc::globfree(a0)
}
