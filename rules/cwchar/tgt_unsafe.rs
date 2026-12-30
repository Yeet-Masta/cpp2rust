// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn f1(a0: *const i32) -> usize {
    libc::wcslen(a0)
}

unsafe fn f2(a0: *mut i32, a1: *const i32) -> *mut i32 {
    libcc2rs::c_api::wcscpy(a0, a1)
}

unsafe fn f3(a0: *mut i32, a1: *const i32, a2: usize) -> *mut i32 {
    libcc2rs::c_api::wcsncpy(a0, a1, a2)
}

unsafe fn f4(a0: *mut i32, a1: *const i32) -> *mut i32 {
    libcc2rs::c_api::wcscat(a0, a1)
}

unsafe fn f5(a0: *const i32, a1: *const i32) -> i32 {
    libcc2rs::c_api::wcscmp(a0, a1)
}

unsafe fn f6(a0: *const i32, a1: *const i32, a2: usize) -> i32 {
    libcc2rs::c_api::wcsncmp(a0, a1, a2)
}

unsafe fn f7(a0: *const i32, a1: i32) -> *mut i32 {
    libcc2rs::c_api::wcschr(a0, a1)
}

unsafe fn f8(a0: *const i32, a1: i32) -> *mut i32 {
    libcc2rs::c_api::wcsrchr(a0, a1)
}

unsafe fn f9(a0: *const i32, a1: *const i32) -> *mut i32 {
    libcc2rs::c_api::wcsstr(a0, a1)
}

unsafe fn f10(a0: *mut i32, a1: *const i32, a2: usize) -> *mut i32 {
    std::ptr::copy_nonoverlapping(a1, a0, a2);
    a0
}

unsafe fn f11(a0: *mut i32, a1: *const i32, a2: usize) -> *mut i32 {
    std::ptr::copy(a1, a0, a2);
    a0
}

unsafe fn f12(a0: *mut i32, a1: i32, a2: usize) -> *mut i32 {
    std::slice::from_raw_parts_mut(a0, a2).fill(a1);
    a0
}

unsafe fn f13(a0: *const i32, a1: *const i32, a2: usize) -> i32 {
    libcc2rs::c_api::wmemcmp(a0, a1, a2)
}

unsafe fn f14(a0: *const i32, a1: i32, a2: usize) -> *mut i32 {
    libc::wmemchr(a0, a1, a2)
}

unsafe fn f15(a0: *const i32, a1: *mut *mut i32, a2: i32) -> i64 {
    libcc2rs::c_api::wcstol(a0, a1, a2)
}

unsafe fn f16(a0: *const i32, a1: *mut *mut i32) -> f64 {
    libcc2rs::c_api::wcstod(a0, a1)
}

unsafe fn f17(a0: *const i32, a1: i32) -> *const i32 {
    libcc2rs::c_api::wcschr(a0, a1).cast_const()
}

unsafe fn f18(a0: *mut i32, a1: i32) -> *mut i32 {
    libcc2rs::c_api::wcschr(a0.cast_const(), a1)
}

unsafe fn f19(a0: *const i32, a1: i32) -> *const i32 {
    libcc2rs::c_api::wcsrchr(a0, a1).cast_const()
}

unsafe fn f20(a0: *mut i32, a1: i32) -> *mut i32 {
    libcc2rs::c_api::wcsrchr(a0.cast_const(), a1)
}

unsafe fn f21(a0: *const i32, a1: *const i32) -> *const i32 {
    libcc2rs::c_api::wcsstr(a0, a1).cast_const()
}

unsafe fn f22(a0: *mut i32, a1: *const i32) -> *mut i32 {
    libcc2rs::c_api::wcsstr(a0.cast_const(), a1)
}

unsafe fn f23(a0: *const i32, a1: i32, a2: usize) -> *const i32 {
    libc::wmemchr(a0, a1, a2).cast_const()
}

unsafe fn f24(a0: *mut i32, a1: i32, a2: usize) -> *mut i32 {
    libc::wmemchr(a0.cast_const(), a1, a2)
}
