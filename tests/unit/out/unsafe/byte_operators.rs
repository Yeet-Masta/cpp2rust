#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
                        let mut __tmp_3 = { to_integer_0((a) | (240_u8)) };
                        (*libcc2rs::cout_unsafe()).put(__tmp_3);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream,)
                {
                    (__tmp_2,) => {
                        (*__tmp_2).put(to_integer_0((r[(1) as usize]) | (a)));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_1,) => {
                    (*__tmp_1).put(to_integer_0((!(a)) & (r[(1) as usize])));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_0,) => {
                (*__tmp_0).put(to_integer_1((!(a)) ^ (r[(1) as usize])));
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
    match (
        { (((*(v).element(1_usize)) as u32) << (3)) as u8 },
        &mut *(v).element(0_usize) as *mut u8,
    ) {
        (mut __tmp_4, __tmp_5) => {
            (*__tmp_5) |= __tmp_4;
        }
    };
    let x: *mut u8 = &mut (*match ({ a }, &mut *(v).element(2_usize) as *mut u8) {
        (mut __tmp_6, __tmp_7) => {
            (*__tmp_7) ^= __tmp_6;
            &mut (*__tmp_7)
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
                    let mut __tmp_8 = { to_integer_0(b) };
                    (*libcc2rs::cout_unsafe()).put(__tmp_8);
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
                let mut __tmp_10 = { to_integer_0(r[(1) as usize]) };
                (*libcc2rs::cout_unsafe()).put(__tmp_10);
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_9,) => {
                (*__tmp_9).put(to_integer_0(r[(2) as usize]));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn to_integer_0(mut b: u8) -> i32 {
    return b as i32;
}
pub unsafe fn to_integer_1(mut b: u8) -> u32 {
    return b as u32;
}
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<u8>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u8 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u8>;
    return <CxxAllocator<u8> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<u8>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u8>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u8>() as u64) as usize;
}
pub unsafe fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: *mut u8,
    args: LvalueRef<Const<u8>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u8>;
    let args = args.as_ptr() as *const u8;
    {
        let __p: *mut u8 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: *mut u8,
    args: RvalueRef<u8>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u8>;
    let args = args.as_ptr() as *mut u8;
    {
        let __p: *mut u8 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<u8>>, mut object: *mut u8) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u8>;
}
pub unsafe fn __cpp2rust_init_globals() {}
