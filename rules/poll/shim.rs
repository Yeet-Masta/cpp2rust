// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, Ptr, Record, Timespec, TriviallyCopyable, ZeroInitialization, with_mask,
    without_foreign_turn,
};
use crate::{
    CopyConstructible, DefaultConstructible, MoveConstructible, Swappable,
    TriviallyDefaultConstructible,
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
#[byte_size(size_of::<::libc::pollfd>())]
pub struct Pollfd {
    #[offset(offset_of!(::libc::pollfd, fd))]
    pub fd: i32,
    #[offset(offset_of!(::libc::pollfd, events))]
    pub events: i16,
    #[offset(offset_of!(::libc::pollfd, revents))]
    pub revents: i16,
}

impl ByteRepr for ::libc::pollfd {}

crate::constructor::impl_trivial_copy_move!(::libc::pollfd,);

crate::constructor::impl_default_by_zeroed!(::libc::pollfd,);

// Calls a function with the native array.
fn poll_fds(
    fds: Ptr<Pollfd>,
    count: u64,
    poll: impl FnOnce(*mut ::libc::pollfd, ::libc::nfds_t) -> i32,
) -> i32 {
    let mut native: Vec<::libc::pollfd> = (0..count as usize)
        .map(|i| {
            fds.offset(i).with(|fd| ::libc::pollfd {
                fd: fd.fd,
                events: fd.events,
                revents: 0,
            })
        })
        .collect();
    let result = without_foreign_turn(|| poll(native.as_mut_ptr(), count as _));
    if result >= 0 {
        for (i, native) in native.iter().enumerate() {
            fds.offset(i).with_mut(|fd| fd.revents = native.revents);
        }
    }
    result
}

pub fn c_poll(fds: Ptr<Pollfd>, count: u64, timeout: i32) -> i32 {
    poll_fds(fds, count, |fds, count| unsafe {
        ::libc::poll(fds, count, timeout)
    })
}

/// A null pointer for a time that isn't given.
pub(crate) fn with_timespec<R>(
    time: Ptr<Timespec>,
    f: impl FnOnce(*const ::libc::timespec) -> R,
) -> R {
    if time.is_null() {
        return f(std::ptr::null());
    }
    f(&time.with(|time| ::libc::timespec {
        tv_sec: time.tv_sec as _,
        tv_nsec: time.tv_nsec as _,
    }))
}

#[cfg(target_os = "linux")]
pub fn c_ppoll(fds: Ptr<Pollfd>, count: u64, time: Ptr<Timespec>, mask: Option<u64>) -> i32 {
    with_timespec(time, |time| {
        with_mask(mask, |mask| {
            poll_fds(fds, count, |fds, count| unsafe {
                ::libc::ppoll(fds, count, time, mask)
            })
        })
    })
}
