#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn set_0(mut ref_: *mut i32, mut val: i32) {
    (*(ref_)) = val;
}
pub unsafe fn read_1(mut ref_: *mut i32) -> i32 {
    let r: *mut i32 = (ref_);
    return (*r);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut i1: i32 = 10;
    let mut ref_1: *mut i32 = (&mut i1).bind_lvalue().as_ptr();
    (*(ref_1)) = 20;
    let i2: *mut i32 = (ref_1);
    (*i2) += 5;
    {
        {
            (*libcc2rs::cout_unsafe()).put((i1));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut i3: i32 = 1;
    let mut i4: i32 = 2;
    let mut ref_3: *mut i32 = (&mut i3).bind_lvalue().as_ptr();
    let mut ref_4: *mut i32 = (&mut i4).bind_lvalue().as_ptr();
    (*(ref_3)) = (*(ref_4));
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((i3));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((i4));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    set_0(ref_1, 99);
    {
        match (({
            {
                (*libcc2rs::cout_unsafe()).put((i1));
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_0,) => {
                (*__tmp_0).put((read_1(ref_1)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut point: Point = Point { x: 3, y: 4 };
    let mut point_ref: *mut Point = (&mut point).bind_lvalue().as_ptr();
    (*(point_ref)).x = 30;
    (*(point_ref)).y = 40;
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((point.x));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((point.y));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
