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

unsafe fn f7(
    a0: i32,
    a1: *mut ::libc::c_void,
    a2: u32,
    a3: *const ::libc::iovec,
    a4: usize,
    a5: *mut ::libc::c_void,
    a6: usize,
    a7: i32,
) -> isize {
    libcc2rs::unsafe_message::sendmsg(a0, (a1, a2), (a3, a4), (a5, a6), a7)
}

unsafe fn f8(
    a0: i32,
    a1: *mut ::libc::c_void,
    a2: *mut u32,
    a3: *const ::libc::iovec,
    a4: usize,
    a5: *mut ::libc::c_void,
    a6: *mut usize,
    a7: *mut i32,
) -> isize {
    libcc2rs::unsafe_message::recvmsg(a0, (a1, a2), (a3, a4), (a5, a6), a7)
}

#[cfg(target_os = "linux")]
unsafe fn f9(a0: i32, a1: *const ::libc::iovec, a2: usize, a3: u32) -> isize {
    libc::vmsplice(a0, a1, a2, a3)
}
