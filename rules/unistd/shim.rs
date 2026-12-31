// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{FdRegistry, Ptr, c_status};
use std::io::Result;
use std::os::unix::ffi::{OsStrExt, OsStringExt};

pub fn c_link(from: Ptr<i8>, to: Ptr<i8>) -> i32 {
    c_status(from.with_c_os_str(|from| to.with_c_os_str(|to| std::fs::hard_link(from, to))))
}

pub fn c_symlink(target: Ptr<i8>, path: Ptr<i8>) -> i32 {
    c_status(target.with_c_os_str(|target| {
        path.with_c_os_str(|path| std::os::unix::fs::symlink(target, path))
    }))
}

// The target isn't terminated, and is cut to the size of the buffer.
pub fn c_readlink(path: Ptr<i8>, buffer: Ptr<i8>, size: usize) -> isize {
    let mut length = 0;
    let status = c_status(
        path.with_c_os_str(|path| std::fs::read_link(path))
            .map(|target| {
                let target = target.as_os_str().as_bytes();
                length = target.len().min(size);
                buffer.write_c_bytes(&target[..length]);
            }),
    );
    if status == 0 { length as isize } else { -1 }
}

pub fn c_truncate(path: Ptr<i8>, length: i64) -> i32 {
    c_status(path.with_c_bytes(|path| nix::unistd::truncate(path, length)))
}

// Allocates the result if there is no buffer.
pub fn c_getcwd(buffer: Ptr<i8>, size: usize) -> Ptr<i8> {
    let mut result = Ptr::null();
    c_status(std::env::current_dir().and_then(|path| {
        let mut path = path.into_os_string().into_vec();
        if buffer.is_null() {
            result = Ptr::alloc_c_str(&path);
            return Ok(());
        }
        if size == 0 || path.len() >= size {
            let error = if size == 0 {
                libc::EINVAL
            } else {
                libc::ERANGE
            };
            return Err(std::io::Error::from_raw_os_error(error));
        }
        path.push(0);
        buffer.write_c_bytes(&path);
        result = buffer.clone();
        Ok(())
    }));
    result
}

pub fn c_chdir(path: Ptr<i8>) -> i32 {
    c_status(path.with_c_os_str(|path| std::env::set_current_dir(path)))
}

pub fn c_access(path: Ptr<i8>, mode: i32) -> i32 {
    let mode = nix::unistd::AccessFlags::from_bits_retain(mode);
    c_status(path.with_c_bytes(|path| nix::unistd::access(path, mode)))
}

pub fn c_dup(fd: i32) -> i32 {
    let copy: Result<_> = FdRegistry::with_fd(fd, |fd| fd.try_clone_to_owned());
    let mut result = -1;
    c_status(copy.map(|fd| result = FdRegistry::register(fd)));
    result
}

pub fn c_dup2(old: i32, new: i32) -> i32 {
    if new < 0 {
        crate::cpp2rust_errno().write(libc::EBADF);
        return -1;
    }
    match c_status(FdRegistry::replace(old, new)) {
        0 => new,
        error => error,
    }
}

pub fn c_fsync(fd: i32) -> i32 {
    c_status(FdRegistry::with_fd(fd, |fd| nix::unistd::fsync(fd)))
}
