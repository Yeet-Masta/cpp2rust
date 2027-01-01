// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn f1(a0: i32, ...) -> i32;
}

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn f2(a0: i32, a1: i32, a2: i32, ...) -> i32;
}

#[cfg(target_os = "linux")]
unsafe fn f3(
    a0: *const libc::c_char,
    a1: *const libc::c_char,
    a2: *const libc::c_char,
    a3: u64,
    a4: *const ::libc::c_void,
) -> i32 {
    ::libc::mount(a0, a1, a2, a3, a4)
}

#[cfg(target_os = "linux")]
unsafe fn f4(a0: *mut u64) {
    a0.cast::<[u64; 10]>()
        .write(libcc2rs::allocation_statistics())
}

#[cfg(target_os = "linux")]
unsafe fn f5(a0: i32, a1: *const ::libc::c_void, a2: *mut ::libc::c_void) -> i32 {
    let __entry = libcc2rs::find_login(a0, a1);
    if !__entry.is_null() {
        a2.cast::<::libc::utmpx>().copy_from(__entry, 1);
    }
    !__entry.is_null() as i32
}

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn f6(a0: i64, ...) -> i64;
}

#[cfg(target_os = "linux")]
unsafe fn f7(a0: i32, a1: *mut ::libc::c_void, a2: i32, a3: i64, a4: i32, a5: u64) -> i32 {
    libcc2rs::wait_for_events(a0, a1, a2, a3, (a4 != 0).then_some(a5))
}
