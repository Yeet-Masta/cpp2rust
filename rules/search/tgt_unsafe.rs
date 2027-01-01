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

fn t1() -> libcc2rs::Entry {
    libcc2rs::Entry {
        key: std::ptr::null_mut(),
        data: std::ptr::null_mut(),
    }
}

unsafe fn f4(
    a0: *const ::libc::c_void,
    a1: *mut *mut ::libc::c_void,
    a2: Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
) -> *mut ::libc::c_void {
    libcc2rs::tsearch(
        a0,
        a1,
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
            Option<unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
        >(a2),
    )
}

unsafe fn f5(
    a0: *const ::libc::c_void,
    a1: *const *mut ::libc::c_void,
    a2: Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
) -> *mut ::libc::c_void {
    libcc2rs::tfind(
        a0,
        a1,
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
            Option<unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
        >(a2),
    )
}

unsafe fn f6(
    a0: *const ::libc::c_void,
    a1: *mut *mut ::libc::c_void,
    a2: Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
) -> *mut ::libc::c_void {
    libcc2rs::tdelete(
        a0,
        a1,
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
            Option<unsafe extern "C" fn(*const ::libc::c_void, *const ::libc::c_void) -> i32>,
        >(a2),
    )
}

unsafe fn f7(a0: *const ::libc::c_void, a1: Option<unsafe fn(*const ::libc::c_void, u32, i32)>) {
    libcc2rs::twalk(
        a0,
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::c_void, u32, i32)>,
            Option<unsafe extern "C" fn(*const ::libc::c_void, u32, i32)>,
        >(a1),
    )
}

unsafe fn f8(a0: *mut ::libc::c_void, a1: Option<unsafe fn(*mut ::libc::c_void)>) {
    libcc2rs::tdestroy(
        a0,
        std::mem::transmute::<
            Option<unsafe fn(*mut ::libc::c_void)>,
            Option<unsafe extern "C" fn(*mut ::libc::c_void)>,
        >(a1),
    )
}

unsafe fn f9(a0: usize) -> i32 {
    libcc2rs::hcreate(a0)
}

unsafe fn f10() {
    libcc2rs::hdestroy()
}

unsafe fn f11(a0: libcc2rs::Entry, a1: u32) -> *mut libcc2rs::Entry {
    libcc2rs::hsearch(a0, a1)
}

unsafe fn f12(a0: *mut ::libc::c_void, a1: *mut ::libc::c_void) {
    libcc2rs::insque(a0, a1)
}

unsafe fn f13(a0: *mut ::libc::c_void) {
    libcc2rs::remque(a0)
}

unsafe fn f14(
    a0: *const ::libc::c_void,
    a1: Option<unsafe fn(*const ::libc::c_void, u32, *mut ::libc::c_void)>,
    a2: *mut ::libc::c_void,
) {
    libcc2rs::twalk_r(
        a0,
        std::mem::transmute::<
            Option<unsafe fn(*const ::libc::c_void, u32, *mut ::libc::c_void)>,
            Option<unsafe extern "C" fn(*const ::libc::c_void, u32, *mut ::libc::c_void)>,
        >(a1),
        a2,
    )
}
