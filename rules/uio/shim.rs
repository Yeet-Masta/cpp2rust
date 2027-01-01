// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    AnyPtr, ByteRepr, CopyConstructible, DefaultConstructible, FdRegistry, MoveConstructible, Ptr,
    Record, Swappable, TriviallyCopyable, TriviallyDefaultConstructible, ZeroInitialization,
    read_blocking, without_foreign_turn, write_blocking,
};
use std::mem::{offset_of, size_of};

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
)]
#[byte_size(size_of::<::libc::iovec>())]
pub struct Iovec {
    #[offset(offset_of!(::libc::iovec, iov_base))]
    pub iov_base: AnyPtr,
    #[offset(offset_of!(::libc::iovec, iov_len))]
    pub iov_len: usize,
}

impl ByteRepr for ::libc::iovec {}

crate::constructor::impl_trivial_copy_move!(::libc::iovec,);

crate::constructor::impl_default_by_zeroed!(::libc::iovec,);

fn status(result: nix::Result<usize>) -> isize {
    result.map_or_else(
        |error| {
            crate::cpp2rust_errno().write(error as i32);
            -1
        },
        |n| n as isize,
    )
}

pub fn c_readv(fd: i32, buffers: Ptr<Iovec>, count: i32) -> isize {
    read_buffers(buffers, count, |bytes| {
        crate::without_turn(|| FdRegistry::with_fd(fd, |fd| nix::unistd::read(fd, bytes)))
    })
}

pub fn c_preadv(fd: i32, buffers: Ptr<Iovec>, count: i32, offset: i64) -> isize {
    read_buffers(buffers, count, |bytes| {
        FdRegistry::with_fd(fd, |fd| nix::sys::uio::pread(fd, bytes, offset))
    })
}

fn read_buffers(
    buffers: Ptr<Iovec>,
    count: i32,
    read: impl FnOnce(&mut [u8]) -> nix::Result<usize>,
) -> isize {
    let buffers: Vec<Iovec> = (0..count as usize)
        .map(|i| buffers.offset(i).read())
        .collect();
    let mut bytes = vec![0; buffers.iter().map(|b| b.iov_len).sum()];
    let result = read(&mut bytes);
    // The size of a message may be larger.
    let mut read = &bytes[..result.unwrap_or(0).min(bytes.len())];
    for buffer in buffers {
        let (part, rest) = read.split_at(buffer.iov_len.min(read.len()));
        if !part.is_empty() {
            buffer
                .iov_base
                .reinterpret_cast::<u8>()
                .with_slice_mut(part.len(), |to| to.copy_from_slice(part));
        }
        read = rest;
    }
    status(result)
}

pub fn c_writev(fd: i32, buffers: Ptr<Iovec>, count: i32) -> isize {
    let bytes = bytes_of_buffers(buffers, count);
    status(crate::without_turn(|| {
        FdRegistry::with_fd(fd, |fd| nix::unistd::write(fd, &bytes))
    }))
}

pub fn c_pwritev(fd: i32, buffers: Ptr<Iovec>, count: i32, offset: i64) -> isize {
    let bytes = bytes_of_buffers(buffers, count);
    status(FdRegistry::with_fd(fd, |fd| {
        nix::sys::uio::pwrite(fd, &bytes, offset)
    }))
}

fn bytes_of_buffers(buffers: Ptr<Iovec>, count: i32) -> Vec<u8> {
    let mut bytes = Vec::new();
    for i in 0..count as usize {
        let buffer = buffers.offset(i).read();
        if buffer.iov_len != 0 {
            buffer
                .iov_base
                .reinterpret_cast::<u8>()
                .with_slice(buffer.iov_len, |from| bytes.extend_from_slice(from));
        }
    }
    bytes
}

pub fn c_pread(fd: i32, to: AnyPtr, count: usize, offset: i64) -> isize {
    status(FdRegistry::with_fd(fd, |fd| {
        to.reinterpret_cast::<u8>()
            .with_slice_mut(count, |to| nix::sys::uio::pread(fd, to, offset))
    }))
}

pub fn c_pwrite(fd: i32, from: AnyPtr, count: usize, offset: i64) -> isize {
    status(FdRegistry::with_fd(fd, |fd| {
        from.reinterpret_cast::<u8>()
            .with_slice(count, |from| nix::sys::uio::pwrite(fd, from, offset))
    }))
}

pub fn c_read(fd: i32, to: AnyPtr, count: usize) -> isize {
    read_blocking(to.reinterpret_cast(), count, |to, count| unsafe {
        libc::read(fd, to, count)
    })
}

pub fn c_write(fd: i32, from: AnyPtr, count: usize) -> isize {
    write_blocking(from.reinterpret_cast(), count, |from, count| unsafe {
        libc::write(fd, from, count)
    })
}

fn bytes_at(pointer: &AnyPtr, size: usize) -> Vec<u8> {
    if pointer.is_null() || size == 0 {
        return Vec::new();
    }
    let bytes = pointer.reinterpret_cast::<u8>();
    bytes.with_slice(size, <[u8]>::to_vec)
}

fn write_bytes(bytes: &[u8], to: &AnyPtr) {
    if !bytes.is_empty() {
        let to = to.reinterpret_cast::<u8>();
        to.with_slice_mut(bytes.len(), |to| to.copy_from_slice(bytes));
    }
}

fn pointer_to_bytes(bytes: &mut [u8]) -> *mut libc::c_void {
    if bytes.is_empty() {
        std::ptr::null_mut()
    } else {
        bytes.as_mut_ptr().cast()
    }
}

pub fn c_sendmsg(
    fd: i32,
    (name, name_size): (AnyPtr, u32),
    (parts, count): (Ptr<Iovec>, usize),
    (control, control_size): (AnyPtr, usize),
    flags: i32,
) -> isize {
    let mut name = bytes_at(&name, name_size as usize);
    let mut bytes = bytes_of_buffers(parts, count as i32);
    // The alignment is that of a struct cmsghdr.
    let mut control = aligned(&bytes_at(&control, control_size));
    let part = libc::iovec {
        iov_base: bytes.as_mut_ptr().cast(),
        iov_len: bytes.len(),
    };
    without_foreign_turn(|| unsafe {
        unsafe_message::sendmsg(
            fd,
            (pointer_to_bytes(&mut name), name_size),
            (&part, 1),
            (control.as_mut_ptr().cast(), control_size),
            flags,
        )
    })
}

fn aligned(bytes: &[u8]) -> Vec<u64> {
    let words = bytes.chunks(8).map(|bytes| {
        let mut word = [0; 8];
        word[..bytes.len()].copy_from_slice(bytes);
        u64::from_ne_bytes(word)
    });
    words.collect()
}

pub fn c_recvmsg(
    fd: i32,
    (name, name_size): (AnyPtr, Ptr<u32>),
    (parts, count): (Ptr<Iovec>, usize),
    (control, control_size): (AnyPtr, Ptr<usize>),
    flags: Ptr<i32>,
) -> isize {
    let mut new_name = bytes_at(&name, name_size.read() as usize);
    let mut new_name_size = name_size.read();
    let mut new_control = aligned(&bytes_at(&control, control_size.read()));
    let mut new_control_size = control_size.read();
    let mut new_flags = flags.read();
    read_buffers(parts, count as i32, |bytes| {
        let part = libc::iovec {
            iov_base: bytes.as_mut_ptr().cast(),
            iov_len: bytes.len(),
        };
        let result = crate::without_turn(|| unsafe {
            nix::errno::Errno::result(unsafe_message::recvmsg(
                fd,
                (pointer_to_bytes(&mut new_name), &mut new_name_size),
                (&part, 1),
                (new_control.as_mut_ptr().cast(), &mut new_control_size),
                &mut new_flags,
            ))
        })?;
        new_name.truncate(new_name_size as usize);
        write_bytes(&new_name, &name);
        name_size.write(new_name_size);
        let words = new_control.iter().flat_map(|word| word.to_ne_bytes());
        let new_control: Vec<u8> = words.take(new_control_size).collect();
        write_bytes(&new_control, &control);
        control_size.write(new_control_size);
        flags.write(new_flags);
        Ok(result as usize)
    })
}

pub mod unsafe_message {
    use libc::{c_void, iovec, msghdr};

    /// # Safety
    /// Same contract as C's `sendmsg`.
    pub unsafe fn sendmsg(
        fd: i32,
        name: (*mut c_void, u32),
        parts: (*const iovec, usize),
        control: (*mut c_void, usize),
        flags: i32,
    ) -> isize {
        unsafe { libc::sendmsg(fd, &message(name, parts, control), flags) }
    }

    unsafe fn message(
        name: (*mut c_void, u32),
        parts: (*const iovec, usize),
        control: (*mut c_void, usize),
    ) -> msghdr {
        let mut message: msghdr = unsafe { std::mem::zeroed() };
        (message.msg_name, message.msg_namelen) = name;
        message.msg_iov = parts.0.cast_mut();
        message.msg_iovlen = parts.1 as _;
        if control.1 > 0 {
            message.msg_control = control.0;
            message.msg_controllen = control.1 as _;
        }
        message
    }

    /// # Safety
    /// Same contract as C's `recvmsg`.
    pub unsafe fn recvmsg(
        fd: i32,
        name: (*mut c_void, *mut u32),
        parts: (*const iovec, usize),
        control: (*mut c_void, *mut usize),
        flags: *mut i32,
    ) -> isize {
        unsafe {
            let mut message = message((name.0, *name.1), parts, (control.0, *control.1));
            let result = libc::recvmsg(fd, &mut message, *flags);
            if result >= 0 {
                *name.1 = message.msg_namelen;
                *control.1 = message.msg_controllen;
                *flags = message.msg_flags;
            }
            result
        }
    }
}

/// Copies the buffers, whose pages the pipe can't have.
#[cfg(target_os = "linux")]
pub fn c_vmsplice(fd: i32, buffers: Ptr<Iovec>, count: usize, flags: u32) -> isize {
    let nonblocking = flags & libc::SPLICE_F_NONBLOCK != 0;
    // SAFETY: these have no pointer arguments.
    let is_written = unsafe { libc::fcntl(fd, libc::F_GETFL) } & libc::O_ACCMODE != libc::O_RDONLY;
    if nonblocking {
        let events = if is_written {
            libc::POLLOUT
        } else {
            libc::POLLIN
        };
        let mut poll = libc::pollfd {
            fd,
            events,
            revents: 0,
        };
        if unsafe { libc::poll(&mut poll, 1, 0) } == 0 {
            crate::cpp2rust_errno().write(libc::EAGAIN);
            return -1;
        }
    }
    if is_written {
        c_writev(fd, buffers, count as i32)
    } else {
        c_readv(fd, buffers, count as i32)
    }
}

// An offset of -1 is the one of the file.
#[cfg(target_os = "linux")]
pub fn c_preadv2(fd: i32, buffers: Ptr<Iovec>, count: i32, offset: i64, flags: i32) -> isize {
    read_buffers(buffers, count, |bytes| {
        crate::without_turn(|| {
            let part = libc::iovec {
                iov_base: bytes.as_mut_ptr().cast(),
                iov_len: bytes.len(),
            };
            // SAFETY: the buffer has this size.
            nix::errno::Errno::result(unsafe { libc::preadv2(fd, &part, 1, offset, flags) })
                .map(|n| n as usize)
        })
    })
}

#[cfg(target_os = "linux")]
pub fn c_pwritev2(fd: i32, buffers: Ptr<Iovec>, count: i32, offset: i64, flags: i32) -> isize {
    let mut bytes = bytes_of_buffers(buffers, count);
    status(crate::without_turn(|| {
        let part = libc::iovec {
            iov_base: bytes.as_mut_ptr().cast(),
            iov_len: bytes.len(),
        };
        // SAFETY: the buffer has this size.
        nix::errno::Errno::result(unsafe { libc::pwritev2(fd, &part, 1, offset, flags) })
            .map(|n| n as usize)
    }))
}
