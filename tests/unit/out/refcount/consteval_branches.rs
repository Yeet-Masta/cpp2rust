extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn where_0(mut n: i32) -> i32 {
    {
        return -n;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn nested_1(mut n: i32) -> i32 {
    return (({ where_0(n) }) + 1);
}
pub fn always_2(mut n: i32) -> i32 {
    {}
    return 0;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut k: i32 = (3 as i32);
    let mut k2: i32 = (4 as i32);
    let mut r: i32 = 3;
    {
        match (
            match (
                match (
                    {
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((k)));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((k2)));
                            libcc2rs::cout()
                        }
                    },
                    { ({ where_0(r) }) },
                ) {
                    (__tmp_2, mut __tmp_3) => {
                        __tmp_2.with_mut(|__v: &mut Stream| __v.put((__tmp_3)));
                        (__tmp_2).clone()
                    }
                },
                { ({ nested_1(r) }) },
            ) {
                (__tmp_1, mut __tmp_4) => {
                    __tmp_1.with_mut(|__v: &mut Stream| __v.put((__tmp_4)));
                    (__tmp_1).clone()
                }
            },
        ) {
            (__tmp_0,) => {
                __tmp_0.with_mut(|__v: &mut Stream| __v.put((20 as i32)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub fn __cpp2rust_init_globals() {}
