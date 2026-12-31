// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    AnyPtr, ByteRepr, CopyConstructible, DefaultConstructible, FdRegistry, MoveConstructible, Ptr,
    Record, Swappable, TriviallyCopyable, TriviallyDefaultConstructible, ZeroInitialization,
};
use std::mem::{offset_of, size_of};

#[derive(
    Clone,
    Record,
    ByteRepr,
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
        FdRegistry::with_fd(fd, |fd| nix::unistd::read(fd, bytes))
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
    let mut read = &bytes[..result.unwrap_or(0)];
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
    status(FdRegistry::with_fd(fd, |fd| nix::unistd::write(fd, &bytes)))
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
