extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn first_value_0() -> i32 {
    return 1;
}
pub fn square_1(mut x: i32) -> i32 {
    return (x * x);
}
pub fn add_int_2(mut a: i32, mut b: i32) -> i32 {
    return (a + b);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %d\n",
        ({ sum_of_squares_3(4,) }),
        ({ add_int_2(({ square_1(3,) }), 1,) })
    );
    printf!(b"%d %d\n", ({ first_value_0() }), ({ second_value_4() }));
    return 0;
}
pub fn second_value_4() -> i32 {
    return 2;
}
pub fn add_int_5(mut a: i32, mut b: i32) -> i32 {
    return (a + b);
}
pub fn sum_of_squares_3(mut n: i32) -> i32 {
    let mut sum: i32 = 0;
    {
        let mut i: i32 = 1;
        'loop_: while (i <= n) {
            'for_body: {
                sum = ({ add_int_5(sum, ({ square_1(i) })) });
            }
            i.prefix_inc();
        }
    }
    return sum;
}
pub fn __cpp2rust_init_globals() {}
