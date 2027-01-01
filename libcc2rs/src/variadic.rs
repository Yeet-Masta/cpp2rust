// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

//! The variadic functions of the system that pointers can point to, in the
//! unsafe model. A call through a pointer passes the further arguments as a
//! slice.

use libc::{c_char, c_int, c_ulong, c_void, size_t};

use crate::VaArg;

/// The only further argument that these functions may have, which is an integer
/// or a pointer.
fn argument(va: &[VaArg]) -> c_ulong {
    match va.first() {
        None => 0,
        Some(VaArg::Int(value)) => *value as c_ulong,
        Some(VaArg::UInt(value)) => *value as c_ulong,
        Some(VaArg::Long(value)) => *value as c_ulong,
        Some(VaArg::ULong(value)) => *value as c_ulong,
        Some(VaArg::RawPtr(value)) => value.addr() as c_ulong,
        Some(_) => panic!("ub: an argument that isn't an integer or a pointer"),
    }
}

/// # Safety
/// As `fcntl`.
pub unsafe fn c_fcntl_unsafe(fd: c_int, command: c_int, va: Box<[VaArg]>) -> c_int {
    unsafe { libc::fcntl(fd, command, argument(&va)) }
}

/// # Safety
/// As `ioctl`.
pub unsafe fn c_ioctl_unsafe(fd: c_int, request: c_ulong, va: Box<[VaArg]>) -> c_int {
    unsafe { libc::ioctl(fd, request as _, argument(&va)) }
}

/// # Safety
/// As `open`.
pub unsafe fn c_open_unsafe(path: *const c_char, flags: c_int, va: Box<[VaArg]>) -> c_int {
    unsafe { libc::open(path, flags, argument(&va)) }
}

/// # Safety
/// As `openat`.
pub unsafe fn c_openat_unsafe(
    directory: c_int,
    path: *const c_char,
    flags: c_int,
    va: Box<[VaArg]>,
) -> c_int {
    unsafe { libc::openat(directory, path, flags, argument(&va)) }
}

/// # Safety
/// As `mremap`.
#[cfg(target_os = "linux")]
pub unsafe fn c_mremap_unsafe(
    address: *mut c_void,
    old_size: size_t,
    new_size: size_t,
    flags: c_int,
    va: Box<[VaArg]>,
) -> *mut c_void {
    unsafe { libc::mremap(address, old_size, new_size, flags, argument(&va)) }
}
