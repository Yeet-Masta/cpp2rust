// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn t1() -> ::libc::pollfd {
    std::mem::zeroed()
}

fn t2() -> ::libc::nfds_t {
    0
}

unsafe fn f1(a0: *mut ::libc::pollfd, a1: ::libc::nfds_t, a2: i32) -> i32 {
    libc::poll(a0, a1, a2)
}

#[cfg(target_os = "linux")]
unsafe fn f2(
    a0: *mut ::libc::pollfd,
    a1: u64,
    a2: *const ::libc::timespec,
    a3: i32,
    a4: u64,
) -> i32 {
    libcc2rs::unsafe_signal::ppoll(a0, a1, a2, (a3 != 0).then_some(a4))
}
