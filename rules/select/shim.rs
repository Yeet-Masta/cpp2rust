// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::{
    ByteRepr, CopyConstructible, DefaultConstructible, MoveConstructible, Ptr, Record, Swappable,
    Timespec, Timeval, TriviallyCopyable, TriviallyDefaultConstructible, ZeroInitialization,
    with_mask, with_timespec, without_foreign_turn,
};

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
#[byte_size(128)]
pub struct CFdSet {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(16)]
    pub fds_bits: Box<[i64]>,
}

const _: () = assert!(size_of::<libc::fd_set>() == 128);

impl CFdSet {
    pub fn zero(&mut self) {
        self.fds_bits.fill(0);
    }
    pub fn set(&mut self, fd: i32) {
        self.fds_bits[fd as usize / 64] |= 1 << (fd % 64);
    }
    pub fn clr(&mut self, fd: i32) {
        self.fds_bits[fd as usize / 64] &= !(1 << (fd % 64));
    }
    pub fn isset(&self, fd: i32) -> bool {
        self.fds_bits[fd as usize / 64] & (1 << (fd % 64)) != 0
    }
}

// Calls a function with the native sets.
fn select_fds(sets: [Ptr<CFdSet>; 3], select: impl FnOnce([*mut libc::fd_set; 3]) -> i32) -> i32 {
    let mut native = sets.each_ref().map(|set| {
        (!set.is_null()).then(|| {
            let mut bytes = [0; 128];
            set.with(|set| set.to_bytes(&mut bytes));
            unsafe { std::mem::transmute::<[u8; 128], libc::fd_set>(bytes) }
        })
    });
    let pointers = native.each_mut().map(|set| {
        set.as_mut()
            .map_or(std::ptr::null_mut(), std::ptr::from_mut)
    });
    let result = without_foreign_turn(|| select(pointers));
    if result >= 0 {
        for (set, native) in sets.iter().zip(native) {
            if let Some(native) = native {
                let bytes = unsafe { std::mem::transmute::<libc::fd_set, [u8; 128]>(native) };
                set.write(CFdSet::from_bytes(&bytes));
            }
        }
    }
    result
}

pub fn c_select(count: i32, sets: [Ptr<CFdSet>; 3], timeout: Ptr<Timeval>) -> i32 {
    let mut time = (!timeout.is_null()).then(|| {
        timeout.with(|time| libc::timeval {
            tv_sec: time.tv_sec as _,
            tv_usec: time.tv_usec as _,
        })
    });
    let pointer = time
        .as_mut()
        .map_or(std::ptr::null_mut(), std::ptr::from_mut);
    let result = select_fds(sets, |[read, write, except]| unsafe {
        libc::select(count, read, write, except, pointer)
    });
    if let Some(left) = time {
        timeout.with_mut(|time| {
            time.tv_sec = left.tv_sec as _;
            time.tv_usec = left.tv_usec as _;
        });
    }
    result
}

pub fn c_pselect(
    count: i32,
    sets: [Ptr<CFdSet>; 3],
    time: Ptr<Timespec>,
    mask: Option<u64>,
) -> i32 {
    with_timespec(time, |time| {
        with_mask(mask, |mask| {
            select_fds(sets, |[read, write, except]| unsafe {
                libc::pselect(count, read, write, except, time, mask)
            })
        })
    })
}
