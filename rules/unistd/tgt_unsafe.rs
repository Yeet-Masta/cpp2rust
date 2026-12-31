// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

unsafe fn f1(a0: i32) -> i32 {
    libc::close(a0)
}

unsafe fn f2(a0: i32, a1: i64, a2: i32) -> i64 {
    libc::lseek(a0, a1, a2)
}

unsafe fn f3(a0: i32, a1: *mut ::libc::c_void, a2: usize) -> isize {
    libc::read(a0, a1, a2)
}

unsafe fn f4(a0: *const libc::c_char) -> i32 {
    libc::unlink(a0)
}

unsafe fn f5(a0: *mut i32) -> i32 {
    libc::pipe(a0)
}

unsafe fn f6(a0: i32, a1: i64) -> i32 {
    libc::ftruncate(a0, a1)
}

unsafe fn f7(a0: i32) -> i32 {
    libc::isatty(a0)
}

unsafe fn f8() -> u32 {
    libc::geteuid()
}

unsafe fn f9(a0: *mut libc::c_char, a1: usize) -> i32 {
    libc::gethostname(a0, a1)
}

unsafe fn f10(a0: i32, a1: *const ::libc::c_void, a2: usize) -> isize {
    libc::write(a0, a1, a2)
}

unsafe fn f11(a0: *const libc::c_char) -> i32 {
    libc::rmdir(a0)
}

fn f12(a0: i32) {
    libcc2rs::cpp2rust_quick_exit(a0);
}

unsafe fn f13(a0: i32) -> i64 {
    libc::sysconf(a0)
}

unsafe fn f14(a0: *const libc::c_char, a1: *const libc::c_char) -> i32 {
    libc::link(a0, a1)
}

unsafe fn f15(a0: *const libc::c_char, a1: *const libc::c_char) -> i32 {
    libc::symlink(a0, a1)
}

unsafe fn f16(a0: *const libc::c_char, a1: *mut libc::c_char, a2: usize) -> isize {
    libc::readlink(a0, a1, a2)
}

unsafe fn f17(a0: *const libc::c_char, a1: i64) -> i32 {
    libc::truncate(a0, a1)
}

unsafe fn f18(a0: *mut libc::c_char, a1: usize) -> *mut libc::c_char {
    libc::getcwd(a0, a1)
}

unsafe fn f19(a0: *const libc::c_char) -> i32 {
    libc::chdir(a0)
}

unsafe fn f20(a0: *const libc::c_char, a1: i32) -> i32 {
    libc::access(a0, a1)
}

unsafe fn f21() -> i32 {
    libc::getpid()
}

unsafe fn f22() -> i32 {
    libc::getppid()
}

unsafe fn f23() -> u32 {
    libc::getuid()
}

unsafe fn f24() -> u32 {
    libc::getgid()
}

unsafe fn f25() -> u32 {
    libc::getegid()
}

unsafe fn f26(a0: i32) -> i32 {
    libc::dup(a0)
}

unsafe fn f27(a0: i32) -> i32 {
    libc::fsync(a0)
}

fn f28(a0: u32) -> u32 {
    libcc2rs::without_turn(|| libcc2rs::sleep(a0))
}

unsafe fn f29(a0: u32) -> i32 {
    libc::usleep(a0)
}

fn f30(a0: u32) -> u32 {
    libcc2rs::alarm(a0)
}

fn f31() -> i32 {
    libcc2rs::pause()
}

unsafe fn f32(a0: i32, a1: i32) -> i32 {
    libc::dup2(a0, a1)
}

unsafe extern "C" {
    fn f33(a0: i32, a1: *mut u32) -> i32;
    fn f34() -> *mut libc::c_char;
    fn f36(a0: i32) -> *mut libc::c_char;
    fn f37(a0: i32, a1: *mut libc::c_char, a2: usize) -> usize;
    fn f38(a0: *mut ::libc::c_void, a1: usize) -> i32;
}

unsafe fn f35(a0: *mut libc::c_char) -> *mut libc::c_char {
    libcc2rs::unsafe_unistd::ctermid(a0)
}

#[cfg(target_os = "linux")]
unsafe fn f39() -> *mut libc::c_char {
    libcc2rs::unsafe_unistd::get_current_dir_name()
}

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn f40(a0: *mut ::libc::c_void, a1: usize, a2: u32) -> isize;
}

fn f41() -> *mut *mut *mut libc::c_char {
    libcc2rs::environ_unsafe()
}
