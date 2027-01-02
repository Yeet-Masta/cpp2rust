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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut n: i32 = 3;
    let mut p: *mut CxxVector<i32> = libcc2rs::leak_array(Box::leak(
        (0..(n as usize))
            .map(|_| ZeroInitialization::zero_init())
            .collect::<Box<[CxxVector<i32>]>>(),
    ));
    CxxVector::push_back((p.offset((1) as isize)).bind_lvalue(), 2);
    {
        match ({
            (*libcc2rs::cout_unsafe()).put(((*p.offset((1) as isize)).size()) as u64);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_0,) => {
                (*__tmp_0).put(((*p.offset((0) as isize)).size()) as u64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        let __p = p;
        if !__p.is_null() {
            let __n = libcc2rs::take_array_length(__p);
            for __i in (0..__n).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
            }
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
        }
    };
    let mut q: *mut CxxVector<Vec<libc::c_char>> = libcc2rs::leak_array(Box::leak(
        (0..(n as usize))
            .map(|_| ZeroInitialization::zero_init())
            .collect::<Box<[CxxVector<Vec<libc::c_char>>]>>(),
    ));
    {
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (q.offset((2) as isize)).bind_lvalue(),
            (temporary!(
                __tmp_1 = std::slice::from_raw_parts(
                    c"a".as_ptr(),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            ))
            .bind_rvalue(),
        )
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                &(*(*q.offset((2) as isize)).element(0_usize)),
            ));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        let __p = q;
        if !__p.is_null() {
            let __n = libcc2rs::take_array_length(__p);
            for __i in (0..__n).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
            }
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
        }
    };
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
