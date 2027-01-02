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
    let mut a: u8 = 15_u8;
    let mut r: [u8; 3] = [Default::default(); 3];
    r[(1) as usize] = 4_u8;
    {
        match ({
            match ({
                match ({
                    {
                        let mut __tmp_3 = { to_integer_1((a) | (240_u8)) };
                        (*libcc2rs::cout_unsafe()).put(__tmp_3);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream,)
                {
                    (__tmp_2,) => {
                        (*__tmp_2).put(to_integer_1((r[(1) as usize]) | (a)));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_1,) => {
                    (*__tmp_1).put(to_integer_1((!(a)) & (r[(1) as usize])));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_0,) => {
                (*__tmp_0).put(to_integer_2((!(a)) ^ (r[(1) as usize])));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        (r[(1) as usize]) |= a;
    };
    {
        (r[(2) as usize]) ^= r[(1) as usize];
    };
    {
        {
            (r[(2) as usize]) &= 6_u8;
        };
        {
            (r[(2) as usize]) |= 64_u8;
        }
    };
    object!(v, CxxVector<u8>, |v| Constructor::construct(
        v,
        (3_usize, (&mut (1_u8)).bind_lvalue_const())
    ));
    match (&mut *(v).element(0_usize) as *mut u8, {
        (((*(v).element(1_usize)) as u32) << (3)) as u8
    }) {
        (__tmp_4, mut __tmp_5) => {
            (*__tmp_4) |= __tmp_5;
        }
    };
    let x: *mut u8 = &mut (*match (&mut *(v).element(2_usize) as *mut u8,) {
        (__tmp_6,) => {
            (*__tmp_6) ^= a;
            &mut (*__tmp_6)
        }
    });
    (*x) = !(*x);
    {
        let mut __begin1: RandomAccessIterator<u8> = (v).begin();
        let mut __end1: RandomAccessIterator<u8> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut b: u8 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut u8);
            {
                {
                    let mut __tmp_7 = { to_integer_1(b) };
                    (*libcc2rs::cout_unsafe()).put(__tmp_7);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        match ({
            {
                let mut __tmp_9 = { to_integer_1(r[(1) as usize]) };
                (*libcc2rs::cout_unsafe()).put(__tmp_9);
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_8,) => {
                (*__tmp_8).put(to_integer_1(r[(2) as usize]));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn to_integer_1(mut b: u8) -> i32 {
    return b as i32;
}
pub unsafe fn to_integer_2(mut b: u8) -> u32 {
    return b as u32;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
