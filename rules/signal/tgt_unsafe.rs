// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

fn t1() -> Option<unsafe fn(i32)> {
    None
}

unsafe fn f1(a0: i32, a1: Option<unsafe fn(i32)>) -> Option<unsafe fn(i32)> {
    libcc2rs::set_signal_handler_unsafe(a0, a1)
}

unsafe fn f2(a0: i32) -> i32 {
    libcc2rs::raise_signal_unsafe(a0)
}

unsafe fn f3(a0: libc::pid_t, a1: i32) -> i32 {
    libc::kill(a0, a1)
}

unsafe fn f4(
    a0: i32,
    a1: i32,
    a2: Option<unsafe fn(i32)>,
    a3: *mut i32,
    a4: *mut u64,
    a5: *mut i32,
) -> Option<unsafe fn(i32)> {
    libcc2rs::set_signal_action_unsafe(a0, a1, a2, a3, a4, a5)
}

unsafe fn f5(a0: Option<unsafe fn(i32, i32, i32, i32, u32, i32, i64, i32, u64)>) {
    libcc2rs::set_siginfo_handler_unsafe(a0)
}

unsafe fn f6(a0: i32, a1: u64, a2: *mut i32) -> u64 {
    let (__mask, __error) = libcc2rs::signal_mask(a0, a1);
    a2.write(__error);
    __mask
}

fn f7() -> u64 {
    libcc2rs::pending_signals()
}

fn f8(a0: u64) -> i32 {
    libcc2rs::suspend_until_signal(a0)
}

unsafe fn f9(a0: u64, a1: *mut i32) -> i32 {
    let (__signal, __error) = libcc2rs::wait_for_signal(a0);
    a1.write(__signal);
    __error
}

unsafe fn f10(a0: libc::pid_t, a1: i32) -> i32 {
    libc::killpg(a0, a1)
}

unsafe fn f11(a0: u64, a1: i64, a2: i64, a3: *mut i64) -> i32 {
    let (__fields, __signal) = libcc2rs::wait_for_signal_info(a0, a1, a2);
    a3.cast::<[i64; 8]>().write(__fields);
    __signal
}

fn f12(a0: i32, a1: i32, a2: u64) -> i32 {
    libcc2rs::queue_signal(a0, a1, a2)
}

unsafe fn f13() {
    libcc2rs::raise_signal_unsafe(libc::SIGTRAP);
}

unsafe fn f14(
    a0: i32,
    a1: *mut ::libc::c_void,
    a2: i32,
    a3: u64,
    a4: *mut *mut ::libc::c_void,
    a5: *mut i32,
    a6: *mut u64,
) -> i32 {
    let __new = ::libc::stack_t {
        ss_sp: a1,
        ss_flags: a2,
        ss_size: a3 as usize,
    };
    let mut __old = ::std::mem::zeroed::<::libc::stack_t>();
    let __new = if a0 != 0 {
        &raw const __new
    } else {
        ::std::ptr::null()
    };
    let __result = ::libc::sigaltstack(__new, &mut __old);
    *a4 = __old.ss_sp;
    *a5 = __old.ss_flags;
    *a6 = __old.ss_size as u64;
    __result
}

unsafe fn f15(a0: *const libc::c_char, a1: i32, a2: i32, a3: i64, a4: u32, a5: i32) {
    let __text: &[u8] = if a0.is_null() {
        b""
    } else {
        ::std::ffi::CStr::from_ptr(a0).to_bytes()
    };
    libcc2rs::print_signal(__text, (a1, a2), a3, a4, a5)
}
