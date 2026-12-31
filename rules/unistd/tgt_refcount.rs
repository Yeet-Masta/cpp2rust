// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: i32) -> i32 {
    FdRegistry::close(a0)
}

fn f2(a0: i32, a1: i64, a2: i32) -> i64 {
    let __whence = match a2 {
        0 => nix::unistd::Whence::SeekSet,
        1 => nix::unistd::Whence::SeekCur,
        2 => nix::unistd::Whence::SeekEnd,
        __w => panic!("lseek: unsupported whence {__w}"),
    };
    match FdRegistry::with_fd(a0, |__fd| nix::unistd::lseek(__fd, a1, __whence)) {
        Ok(__off) => __off,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}

fn f3(a0: i32, a1: AnyPtr, a2: usize) -> isize {
    match FdRegistry::with_fd(a0, |__fd| {
        a1.reinterpret_cast::<u8>()
            .with_slice_mut(a2, |__buf| nix::unistd::read(__fd, __buf))
    }) {
        Ok(__n) => __n as isize,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}

fn f4(a0: Ptr<i8>) -> i32 {
    match a0.with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}

fn f5(a0: Ptr<i32>) -> i32 {
    match nix::unistd::pipe() {
        Ok((__r, __w)) => {
            a0.write(FdRegistry::register(__r));
            elem!(a0, 1).write(FdRegistry::register(__w));
            0
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}

fn f6(a0: i32, a1: i64) -> i32 {
    match FdRegistry::with_fd(a0, |__fd| nix::unistd::ftruncate(__fd, a1)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}

fn f7(a0: i32) -> i32 {
    match FdRegistry::with_fd(a0, |__fd| nix::unistd::isatty(__fd)) {
        Ok(__tty) => __tty as i32,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            0
        }
    }
}

fn f8() -> u32 {
    nix::unistd::geteuid().as_raw()
}

fn f9(a0: Ptr<i8>, a1: usize) -> i32 {
    match nix::unistd::gethostname() {
        Ok(__name) => {
            let __bytes = __name.as_encoded_bytes();
            let __n = __bytes.len().min(a1.saturating_sub(1));
            if a1 > 0 {
                a0.write_c_bytes(&__bytes[..__n]);
                elem!(a0, __n).write(0);
            }
            0
        }
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}

fn f10(a0: i32, a1: AnyPtr, a2: usize) -> isize {
    match FdRegistry::with_fd(a0, |__fd| {
        a1.reinterpret_cast::<u8>()
            .with_slice(a2, |__buf| nix::unistd::write(__fd, __buf))
    }) {
        Ok(__n) => __n as isize,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}

fn f11(a0: Ptr<i8>) -> i32 {
    match a0.with_c_os_str(|__path| ::std::fs::remove_dir(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    }
}

fn f13(a0: i32) -> i64 {
    libcc2rs::c_sysconf(a0)
}

fn f14(a0: Ptr<i8>, a1: Ptr<i8>) -> i32 {
    libcc2rs::c_link(a0, a1)
}

fn f15(a0: Ptr<i8>, a1: Ptr<i8>) -> i32 {
    libcc2rs::c_symlink(a0, a1)
}

fn f16(a0: Ptr<i8>, a1: Ptr<i8>, a2: usize) -> isize {
    libcc2rs::c_readlink(a0, a1, a2)
}

fn f17(a0: Ptr<i8>, a1: i64) -> i32 {
    libcc2rs::c_truncate(a0, a1)
}

fn f18(a0: Ptr<i8>, a1: usize) -> Ptr<i8> {
    libcc2rs::c_getcwd(a0, a1)
}

fn f19(a0: Ptr<i8>) -> i32 {
    libcc2rs::c_chdir(a0)
}

fn f20(a0: Ptr<i8>, a1: i32) -> i32 {
    libcc2rs::c_access(a0, a1)
}

fn f21() -> i32 {
    ::std::process::id() as i32
}

fn f22() -> i32 {
    ::std::os::unix::process::parent_id() as i32
}

fn f23() -> u32 {
    nix::unistd::getuid().as_raw()
}

fn f24() -> u32 {
    nix::unistd::getgid().as_raw()
}

fn f25() -> u32 {
    nix::unistd::getegid().as_raw()
}

fn f26(a0: i32) -> i32 {
    libcc2rs::c_dup(a0)
}

fn f27(a0: i32) -> i32 {
    libcc2rs::c_fsync(a0)
}

fn f31() -> i32 {
    libcc2rs::wait_until_signal(None)
}

fn f32(a0: i32, a1: i32) -> i32 {
    libcc2rs::c_dup2(a0, a1)
}

fn f33(a0: i32, a1: Ptr<u32>) -> i32 {
    libcc2rs::c_getgroups(a0, a1)
}

fn f34() -> Ptr<i8> {
    libcc2rs::c_getlogin()
}

fn f35(a0: Ptr<i8>) -> Ptr<i8> {
    libcc2rs::c_ctermid(a0)
}

fn f36(a0: i32) -> Ptr<i8> {
    libcc2rs::c_ttyname(a0)
}

fn f37(a0: i32, a1: Ptr<i8>, a2: usize) -> usize {
    libcc2rs::c_confstr(a0, a1, a2)
}

fn f38(a0: AnyPtr, a1: usize) -> i32 {
    libcc2rs::c_getentropy(a0, a1)
}

#[cfg(target_os = "linux")]
fn f39() -> Ptr<i8> {
    libcc2rs::c_getcwd(Ptr::null(), 0)
}

#[cfg(target_os = "linux")]
fn f40(a0: AnyPtr, a1: usize, a2: u32) -> isize {
    libcc2rs::c_getrandom(a0, a1, a2)
}
