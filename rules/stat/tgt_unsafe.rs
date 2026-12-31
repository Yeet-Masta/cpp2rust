// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn t1() -> ::libc::stat {
    std::mem::zeroed()
}

unsafe fn t2() -> ::libc::statvfs {
    std::mem::zeroed()
}

unsafe fn f1(a0: *const libc::c_char, a1: *mut ::libc::stat) -> i32 {
    libc::stat(a0, a1)
}

unsafe fn f2(a0: i32, a1: *mut ::libc::stat) -> i32 {
    libc::fstat(a0, a1)
}

unsafe fn f3(a0: *const libc::c_char, a1: ::libc::mode_t) -> i32 {
    libc::mkdir(a0, a1)
}

unsafe fn f4(a0: *mut ::libc::stat) -> *mut ::libc::timespec {
    (&raw mut (*a0).st_atime).cast::<::libc::timespec>()
}

unsafe fn f5(a0: *mut ::libc::stat) -> *mut ::libc::timespec {
    (&raw mut (*a0).st_mtime).cast::<::libc::timespec>()
}

unsafe fn f6(a0: *mut ::libc::stat) -> *mut ::libc::timespec {
    (&raw mut (*a0).st_ctime).cast::<::libc::timespec>()
}

unsafe fn f7(a0: *const libc::c_char, a1: *mut ::libc::stat) -> i32 {
    libc::lstat(a0, a1)
}

unsafe fn f8(a0: *const libc::c_char, a1: ::libc::mode_t) -> i32 {
    libc::chmod(a0, a1)
}

unsafe fn f9(a0: i32, a1: ::libc::mode_t) -> i32 {
    libc::fchmod(a0, a1)
}

unsafe fn f10(a0: i32, a1: *const libc::c_char, a2: *const ::libc::timespec, a3: i32) -> i32 {
    libc::utimensat(a0, a1, a2, a3)
}

unsafe fn f11(a0: *const libc::c_char, a1: ::libc::mode_t) -> i32 {
    libc::mkfifo(a0, a1)
}

unsafe fn f12(a0: ::libc::mode_t) -> ::libc::mode_t {
    libc::umask(a0)
}

unsafe fn f13(a0: *const libc::c_char, a1: *mut ::libc::statvfs) -> i32 {
    libc::statvfs(a0, a1)
}

unsafe fn f14(a0: i32, a1: *mut ::libc::statvfs) -> i32 {
    libc::fstatvfs(a0, a1)
}

unsafe fn f15(a0: *mut ::libc::stat) -> *mut ::libc::time_t {
    &raw mut (*a0).st_atime
}

unsafe fn f16(a0: *mut ::libc::stat) -> *mut ::libc::time_t {
    &raw mut (*a0).st_mtime
}

unsafe fn f17(a0: *mut ::libc::stat) -> *mut ::libc::time_t {
    &raw mut (*a0).st_ctime
}

unsafe extern "C" {
    fn f18(a0: i32, a1: *const libc::c_char, a2: *mut ::libc::stat, a3: i32) -> i32;
}
