#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub static mut disable_sized_range_1: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn where_2(mut n: i32) -> i32 {
    {
        return -n;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn nested_3(mut n: i32) -> i32 {
    return (where_2(n)) + (1);
}
pub unsafe fn always_4(mut n: i32) -> i32 {
    {}
    return 0;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let k: i32 = 3 as i32;
    let k2: i32 = 4 as i32;
    let mut r: i32 = 3;
    {
        match (match (match ({
            {
                (*libcc2rs::cout_unsafe()).put(k);
            };
            {
                (*libcc2rs::cout_unsafe()).put(k2);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_2,) => {
                (*__tmp_2).put(where_2(r));
                &raw mut (*__tmp_2)
            }
        } as *mut Stream,)
        {
            (__tmp_1,) => {
                (*__tmp_1).put(nested_3(r));
                &raw mut (*__tmp_1)
            }
        } as *mut Stream,)
        {
            (__tmp_0,) => {
                (*__tmp_0).put(20 as i32);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_1);
}
