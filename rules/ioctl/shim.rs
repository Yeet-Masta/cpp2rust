// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{ByteRepr, FdRegistry, Ptr, VaArg, Winsize};
use std::os::fd::AsRawFd;

fn call(fd: i32, request: u64, arg: libc::c_ulong) -> i32 {
    let result = FdRegistry::with_fd(fd, |fd| {
        // SAFETY: arg is an integer, or the address of an object that the
        // request reads or writes, or 0, which is no address.
        nix::errno::Errno::result(unsafe { libc::ioctl(fd.as_raw_fd(), request as _, arg) })
    });
    result.unwrap_or_else(|error| {
        crate::cpp2rust_errno().write(error as i32);
        -1
    })
}

// A request with a pointer to an object, which is that at `ptr`.
fn call_with<T: ByteRepr, C>(
    fd: i32,
    request: u64,
    ptr: Ptr<T>,
    to_c: impl Fn(&T) -> C,
    from_c: impl Fn(C) -> T,
) -> i32 {
    let mut object = ptr.with(to_c);
    let result = call(fd, request, &raw mut object as libc::c_ulong);
    if result >= 0 {
        ptr.write(from_c(object));
    }
    result
}

fn winsize_to_c(size: &Winsize) -> libc::winsize {
    libc::winsize {
        ws_row: size.ws_row,
        ws_col: size.ws_col,
        ws_xpixel: size.ws_xpixel,
        ws_ypixel: size.ws_ypixel,
    }
}

fn winsize_from_c(size: libc::winsize) -> Winsize {
    Winsize {
        ws_row: size.ws_row,
        ws_col: size.ws_col,
        ws_xpixel: size.ws_xpixel,
        ws_ypixel: size.ws_ypixel,
    }
}

// Pointers to variadic functions take the further arguments in a box.
#[allow(clippy::boxed_local)]
pub fn c_ioctl(fd: i32, request: u64, va: Box<[VaArg]>) -> i32 {
    let ptr = match va.first() {
        None => return call(fd, request, 0),
        Some(VaArg::Int(value)) => return call(fd, request, *value as libc::c_ulong),
        Some(VaArg::UInt(value)) => return call(fd, request, *value as libc::c_ulong),
        Some(VaArg::Long(value)) => return call(fd, request, *value as libc::c_ulong),
        Some(VaArg::ULong(value)) => return call(fd, request, *value as libc::c_ulong),
        Some(VaArg::Ptr(ptr)) => ptr,
        Some(_) => panic!("ub: an argument of ioctl that isn't an integer or a pointer"),
    };
    #[allow(clippy::unnecessary_cast)]
    const FIONREAD: u64 = libc::FIONREAD as u64;
    #[allow(clippy::unnecessary_cast)]
    const TIOCOUTQ: u64 = libc::TIOCOUTQ as u64;
    #[allow(clippy::unnecessary_cast)]
    const FIONBIO: u64 = libc::FIONBIO as u64;
    #[allow(clippy::unnecessary_cast)]
    const TIOCGWINSZ: u64 = libc::TIOCGWINSZ as u64;
    #[allow(clippy::unnecessary_cast)]
    const TIOCSWINSZ: u64 = libc::TIOCSWINSZ as u64;
    #[allow(clippy::unnecessary_cast)]
    const TIOCGPGRP: u64 = libc::TIOCGPGRP as u64;
    match request {
        FIONREAD | TIOCOUTQ | FIONBIO | TIOCGPGRP if !ptr.is_null() => {
            call_with(fd, request, ptr.reinterpret_cast::<i32>(), |v| *v, |v| v)
        }
        TIOCGWINSZ | TIOCSWINSZ if !ptr.is_null() => call_with(
            fd,
            request,
            ptr.reinterpret_cast::<Winsize>(),
            winsize_to_c,
            winsize_from_c,
        ),
        _ => {
            // One that the device doesn't have fails before it uses the object.
            let result = call(fd, request, 0);
            if result < 0 && crate::cpp2rust_errno().read() != libc::EFAULT {
                return result;
            }
            panic!("ioctl request {request:#x} is not supported in the refcount model")
        }
    }
}
