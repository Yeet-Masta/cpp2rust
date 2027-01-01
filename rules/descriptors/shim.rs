// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    FdRegistry, Ptr, VaArg, VaArgGet, c_status, cpp2rust_errno, with_mask, without_foreign_turn,
};
use std::os::fd::AsRawFd;

/// Calls the function with the descriptor of a directory, or AT_FDCWD.
pub(crate) fn with_directory<R>(fd: i32, f: impl FnOnce(i32) -> R) -> R {
    if fd == libc::AT_FDCWD {
        f(fd)
    } else {
        FdRegistry::with_fd(fd, |fd| f(fd.as_raw_fd()))
    }
}

pub fn c_open(path: Ptr<i8>, flags: i32, va: Box<[VaArg]>) -> i32 {
    c_openat(libc::AT_FDCWD, path, flags, va)
}

// Pointers to variadic functions take the further arguments in a box.
#[allow(clippy::boxed_local)]
pub fn c_openat(directory: i32, path: Ptr<i8>, flags: i32, va: Box<[VaArg]>) -> i32 {
    let mode = va.first().map_or(0, i32::get);
    let path = std::ffi::CString::new(path.to_c_u8_bytes()).expect("no zero is in a C string");
    without_foreign_turn(|| {
        with_directory(directory, |fd| unsafe {
            libc::openat(fd, path.as_ptr(), flags, mode)
        })
    })
}

pub fn c_pipe2(fds: Ptr<i32>, flags: i32) -> i32 {
    let flags = nix::fcntl::OFlag::from_bits_retain(flags);
    c_status(nix::unistd::pipe2(flags).map(|(read, write)| {
        fds.write(FdRegistry::register(read));
        fds.offset(1).write(FdRegistry::register(write));
    }))
}

pub fn c_dup3(old: i32, new: i32, flags: i32) -> i32 {
    if old == new {
        cpp2rust_errno().write(libc::EINVAL);
        return -1;
    }
    let result = crate::c_dup2(old, new);
    if result >= 0 && flags & libc::O_CLOEXEC != 0 {
        let flags = nix::fcntl::FdFlag::FD_CLOEXEC;
        let _ = FdRegistry::with_fd(new, |fd| {
            nix::fcntl::fcntl(fd, nix::fcntl::FcntlArg::F_SETFD(flags))
        });
    }
    result
}

pub fn c_posix_openpt(flags: i32) -> i32 {
    without_foreign_turn(|| unsafe { libc::posix_openpt(flags) })
}

macro_rules! linux_descriptors {
    ($($wrapper:ident = $name:ident($($arg:ident),*);)*) => {$(
        #[cfg(target_os = "linux")]
        pub fn $wrapper($($arg: i32),*) -> i32 {
            without_foreign_turn(|| unsafe { libc::$name($($arg),*) })
        }
    )*};
}
linux_descriptors! {
    c_epoll_create = epoll_create(size);
    c_epoll_create1 = epoll_create1(flags);
    c_timerfd_create = timerfd_create(clock, flags);
    c_inotify_init = inotify_init();
    c_inotify_init1 = inotify_init1(flags);
}

#[cfg(target_os = "linux")]
pub fn c_memfd_create(name: Ptr<i8>, flags: u32) -> i32 {
    let name = std::ffi::CString::new(name.to_c_u8_bytes()).expect("no zero is in a C string");
    without_foreign_turn(|| unsafe { libc::memfd_create(name.as_ptr(), flags) })
}

#[cfg(target_os = "linux")]
pub fn new_signalfd(fd: i32, mask: u64, flags: i32) -> i32 {
    with_mask(Some(mask), |mask| unsafe {
        libc::signalfd(fd, mask, flags)
    })
}
