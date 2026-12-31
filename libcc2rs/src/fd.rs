// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::ffi::c_void;
use std::os::fd::{BorrowedFd, IntoRawFd, OwnedFd};

use crate::thread::is_threaded;
use crate::{Ptr, with_foreign_errno, without_turn};

/// The file descriptors of the program are those of the process, which the
/// program closes.
pub struct FdRegistry;

impl FdRegistry {
    pub fn register(fd: OwnedFd) -> i32 {
        fd.into_raw_fd()
    }

    /// A new descriptor, not less than `min`, for the file of `fd`.
    pub fn duplicate(fd: i32, min: i32, close_on_exec: bool) -> std::io::Result<i32> {
        let command = if close_on_exec {
            libc::F_DUPFD_CLOEXEC
        } else {
            libc::F_DUPFD
        };
        Self::result(unsafe { libc::fcntl(fd, command, min) })
    }

    /// Makes `new` refer to the file of `old`, like dup2.
    pub fn replace(old: i32, new: i32) -> std::io::Result<()> {
        Self::result(unsafe { libc::dup2(old, new) }).map(drop)
    }

    fn result(value: i32) -> std::io::Result<i32> {
        if value == -1 {
            Err(std::io::Error::last_os_error())
        } else {
            Ok(value)
        }
    }

    /// The functions of the system fail with EBADF if it isn't open.
    pub fn with_fd<R>(fd: i32, f: impl FnOnce(BorrowedFd<'_>) -> R) -> R {
        // SAFETY: Only the value -1 isn't allowed, and no process has the other.
        f(unsafe { BorrowedFd::borrow_raw(if fd == -1 { i32::MAX } else { fd }) })
    }

    pub fn close(fd: i32) -> i32 {
        with_foreign_errno(|| unsafe { libc::close(fd) })
    }
}

/// Calls a function that reads up to `size` bytes into the buffer that it gets,
/// and may block.
pub fn read_blocking(
    to: Ptr<u8>,
    size: usize,
    read: impl FnOnce(*mut c_void, usize) -> isize,
) -> isize {
    if size == 0 {
        return without_foreign_turn(|| read(std::ptr::dangling_mut(), 0));
    }
    if !is_threaded() {
        return to.with_slice_mut(size, |bytes| {
            with_foreign_errno(|| read(bytes.as_mut_ptr().cast(), size))
        });
    }
    // Other threads may use the object that has the buffer.
    let mut bytes = vec![0; size];
    let result = without_foreign_turn(|| read(bytes.as_mut_ptr().cast(), size));
    if let Ok(count @ 1..) = usize::try_from(result) {
        // A function may return the size of a message that is longer.
        let count = count.min(size);
        to.with_slice_mut(count, |to| to.copy_from_slice(&bytes[..count]));
    }
    result
}

/// Calls a function that writes the bytes, and may block.
pub fn write_blocking(
    from: Ptr<u8>,
    size: usize,
    write: impl FnOnce(*const c_void, usize) -> isize,
) -> isize {
    if size == 0 {
        return without_foreign_turn(|| write(std::ptr::dangling(), 0));
    }
    if !is_threaded() {
        return from.with_slice(size, |bytes| {
            with_foreign_errno(|| write(bytes.as_ptr().cast(), size))
        });
    }
    let bytes = from.with_slice(size, <[u8]>::to_vec);
    without_foreign_turn(|| write(bytes.as_ptr().cast(), size))
}

/// Calls a function of C that may block, and sets errno if it fails.
pub fn without_foreign_turn<R>(call: impl FnOnce() -> R) -> R {
    let mut error = 0;
    let result = without_turn(|| {
        let result;
        (result, error) = crate::foreign::errno_of(call);
        result
    });
    if error != 0 {
        crate::cpp2rust_errno().write(error);
    }
    result
}

/// Whether other threads should run before the descriptor is used, since that
/// would block.
pub(crate) fn would_block(fd: i32, events: i16) -> bool {
    is_threaded()
        && poll(fd, events, 0) == 0
        && unsafe { libc::fcntl(fd, libc::F_GETFL) } & libc::O_NONBLOCK == 0
}

/// Lets the other threads run until the descriptor is ready.
pub(crate) fn wait_for_fd(fd: i32, events: i16) {
    without_turn(|| poll(fd, events, -1));
}

fn poll(fd: i32, events: i16, timeout: i32) -> i32 {
    let mut poll = libc::pollfd {
        fd,
        events,
        revents: 0,
    };
    unsafe { libc::poll(&mut poll, 1, timeout) }
}

/// How many bytes can be written to a descriptor that is ready without blocking.
pub(crate) fn size_of_write(fd: i32) -> usize {
    let mut stat = unsafe { std::mem::zeroed::<libc::stat>() };
    if is_threaded()
        && unsafe { libc::fstat(fd, &mut stat) } == 0
        && stat.st_mode & libc::S_IFMT != libc::S_IFREG
    {
        libc::PIPE_BUF
    } else {
        usize::MAX
    }
}
