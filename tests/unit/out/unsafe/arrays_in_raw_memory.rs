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
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct M {
    pub a: [i32; 4],
    pub d: f64,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut m: *mut ::libc::c_void = c_malloc((4096_usize));
    let mut a: *mut [i32; 6] = {
        let __p: *mut [i32; 6] = (m).cast();
        (__p).write(std::array::from_fn::<_, 6, _>(|_| 0_i32));
        __p
    };
    (&mut (*a))[(5_usize)] = 5;
    (&mut (*a))[(0_usize)] = 1;
    {
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put(((6) as u64));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_1,) => {
                    (*__tmp_1)
                        .put((*((array_back_0(LvalueRef::bind(&mut (*a)))).as_ptr() as *mut i32)));
                    &raw mut (*__tmp_1)
                }
            } as *mut Stream),)
            {
                (__tmp_0,) => {
                    (*__tmp_0).put(
                        (*((array_at_1(LvalueRef::bind(&mut (*a)), 0_usize)).as_ptr() as *mut i32)),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((*(m as *mut i32).offset((5) as isize)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut b: *mut [i16; 3] = {
        let __p: *mut [i16; 3] =
            ((m as *mut libc::c_char).offset((64) as isize) as *mut ::libc::c_void).cast();
        (__p).write(([1_i16, 2_i16, 3_i16]));
        __p
    };
    let mut s: i32 = 0;
    {
        let mut __begin1: *mut i16 = array_begin_2(LvalueRef::bind(&mut (*b)));
        let mut __end1: *mut i16 = array_end_3(LvalueRef::bind(&mut (*b)));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i16 = (*__begin1);
            s += (x as i32);
        }
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put((s));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut c: *mut [i32; 2] = (m as *mut [i32; 2]);
    (*c.offset((2) as isize))[(1_usize)] = 9;
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put(((&mut (*a))[(5_usize)]));
            };
            {
                (*libcc2rs::cout_unsafe()).put(
                    ((((&mut (*c.offset((2) as isize)) as *mut [i32; 2]) as usize)
                        .wrapping_sub(c as usize)
                        .cast_signed()
                        / ::std::mem::size_of::<[i32; 2]>().cast_signed())
                        as i64),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut q: *mut M = {
        let __p: *mut M =
            ((m as *mut libc::c_char).offset((128) as isize) as *mut ::libc::c_void).cast();
        (__p).write(M {
            a: ([1, 2, 3, 4]),
            d: 2.5_f64,
        });
        __p
    };
    (&mut (*q)).a[(2_usize)] += 4;
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put(((&mut (*q)).a[(2_usize)]));
            };
            {
                (*libcc2rs::cout_unsafe()).put(((*q).d));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut r: *mut [i32; 3] = (m as *mut [i32; 3]);
    {
        {
            (*libcc2rs::cout_unsafe()).put(((*r.offset((1) as isize))[(2) as usize]));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    c_free((m));
    0
}
pub unsafe fn array_begin_2(self_: LvalueRef<[i16; 3]>) -> *mut i16 {
    let self_ = (self_.as_ptr() as *mut [i16; 3]);
    return (*self_).as_mut_ptr();
}
pub unsafe fn array_end_3(self_: LvalueRef<[i16; 3]>) -> *mut i16 {
    let self_ = (self_.as_ptr() as *mut [i16; 3]);
    return (*self_).as_mut_ptr().offset((3_u64) as isize);
}
pub unsafe fn array_at_1(self_: LvalueRef<[i32; 6]>, mut n: usize) -> LvalueRef<i32> {
    let self_ = (self_.as_ptr() as *mut [i32; 6]);
    if ((n) >= (6_u64 as usize)) {
        std::process::abort();
    }
    return LvalueRef::bind(&mut (&mut (*self_))[(n)]);
}
pub unsafe fn array_back_0(self_: LvalueRef<[i32; 6]>) -> LvalueRef<i32> {
    let self_ = (self_.as_ptr() as *mut [i32; 6]);
    return LvalueRef::bind(&mut (&mut (*self_))[((6_u64 as u64).wrapping_sub(1_u64)) as usize]);
}
pub unsafe fn __cpp2rust_init_globals() {}
