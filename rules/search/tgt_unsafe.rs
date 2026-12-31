// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn f1(
    a0: *mut ::libc::c_void,
    a1: usize,
    a2: usize,
    a3: Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void, *mut ::libc::c_void) -> i32>,
    a4: *mut ::libc::c_void,
) {
    libc::qsort_r(
        a0,
        a1,
        a2,
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(
                *const ::libc::c_void,
                *const ::libc::c_void,
                *mut ::libc::c_void,
            ) -> i32,
        >(a3.expect("ub: null fn pointer call") as *const ())),
        a4,
    )
}

unsafe fn f2(
    a0: *const ::libc::c_void,
    a1: *const ::libc::c_void,
    a2: *mut usize,
    a3: usize,
    a4: Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
) -> *mut ::libc::c_void {
    libcc2rs::lfind(
        a0,
        a1,
        a2,
        a3,
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
        >(a4.expect("ub: null fn pointer call") as *const ())),
    )
}

unsafe fn f3(
    a0: *const ::libc::c_void,
    a1: *mut ::libc::c_void,
    a2: *mut usize,
    a3: usize,
    a4: Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
) -> *mut ::libc::c_void {
    libcc2rs::lsearch(
        a0,
        a1,
        a2,
        a3,
        Some(std::mem::transmute::<
            *const (),
            unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32,
        >(a4.expect("ub: null fn pointer call") as *const ())),
    )
}
