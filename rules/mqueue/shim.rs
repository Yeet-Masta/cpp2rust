// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#![cfg(target_os = "linux")]

use crate::{AnyPtr, Ptr, VaArg, VaArgGet, with_foreign_errno, without_foreign_turn};
use std::ffi::CString;

pub fn c_mq_open(name: Ptr<i8>, flags: i32, va: &[VaArg]) -> i32 {
    let name = CString::new(name.to_c_u8_bytes()).expect("no zero is in a C string");
    if flags & libc::O_CREAT == 0 {
        return without_foreign_turn(|| unsafe { libc::mq_open(name.as_ptr(), flags) });
    }
    let mode = u32::get(&va[0]);
    let mut attributes = unsafe { std::mem::zeroed::<libc::mq_attr>() };
    let pointer = AnyPtr::get(&va[1]);
    let attributes = if pointer.is_null() {
        std::ptr::null_mut()
    } else {
        let numbers = pointer.reinterpret_cast::<i64>();
        attributes.mq_maxmsg = numbers.offset(1).read() as _;
        attributes.mq_msgsize = numbers.offset(2).read() as _;
        std::ptr::from_mut(&mut attributes)
    };
    without_foreign_turn(|| unsafe { libc::mq_open(name.as_ptr(), flags, mode, attributes) })
}

/// Without an event if notify is negative.
pub fn c_mq_notify(queue: i32, notify: i32, signal: i32, value: u64) -> i32 {
    let mut event = unsafe { std::mem::zeroed::<libc::sigevent>() };
    event.sigev_notify = notify;
    event.sigev_signo = signal;
    event.sigev_value.sival_ptr = std::ptr::without_provenance_mut(value as usize);
    let event = if notify < 0 {
        std::ptr::null()
    } else {
        std::ptr::from_ref(&event)
    };
    with_foreign_errno(|| unsafe { libc::mq_notify(queue, event) })
}
