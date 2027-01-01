#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn escape_0(value: LvalueRef<i32>) {
    let value = (value.as_ptr() as *mut i32);
    ::libcc2rs::atomic_fence();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut sum: i32 = 0;
    {
        ::core::arch::asm!(".p2align 5", options(att_syntax));
    };
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                sum += i;
                escape_0(LvalueRef::bind(&mut sum));
                if ((sum) > (2)) {
                    ::libcc2rs::atomic_fence();
                }
            }
            i.prefix_inc();
        }
    }
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (sum));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
