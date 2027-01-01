#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn first_value_0() -> i32 {
    return 1;
}
pub unsafe fn square_1(mut x: i32) -> i32 {
    return ((x) * (x));
}
pub unsafe fn add_int_2(mut a: i32, mut b: i32) -> i32 {
    return ((a) + (b));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sum_of_squares_3(4)),
        (add_int_2(square_1(3), 1)),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (first_value_0()),
        (second_value_4()),
    );
    return 0;
}
pub unsafe fn second_value_4() -> i32 {
    return 2;
}
pub unsafe fn add_int_5(mut a: i32, mut b: i32) -> i32 {
    return ((a) + (b));
}
pub unsafe fn sum_of_squares_3(mut n: i32) -> i32 {
    let mut sum: i32 = 0;
    {
        let mut i: i32 = 1;
        'loop_: while ((i) <= (n)) {
            'for_body: {
                sum = add_int_5(sum, square_1(i));
            }
            i.prefix_inc();
        }
    }
    return sum;
}
pub unsafe fn __cpp2rust_init_globals() {}
