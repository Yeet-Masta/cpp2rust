#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn identity_0(mut x: i32) -> i32 {
    return x;
}
pub unsafe fn swap_by_ptr_1(mut a: *mut i32, mut b: *mut i32) {
    let mut tmp: i32 = (*a);
    (*a) = (*b);
    (*b) = tmp;
}
pub unsafe fn swap_by_ref_2(a: LvalueRef<i32>, b: LvalueRef<i32>) {
    let a = (a.as_ptr() as *mut i32);
    let b = (b.as_ptr() as *mut i32);
    let mut tmp: i32 = (*a);
    (*a) = (*b);
    (*b) = tmp;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: i32 = 0;
    {
        {
            (*libcc2rs::cout_unsafe()).put((x));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut a: i32 = 1;
    let mut b: i32 = identity_0(a);
    {
        {
            (*libcc2rs::cout_unsafe()).put((b));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut c: i32 = 2;
    let mut p: *mut i32 = (&mut c as *mut i32);
    {
        {
            (*libcc2rs::cout_unsafe()).put((*p));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut d: i32 = 3;
    let mut e: i32 = 4;
    swap_by_ptr_1((&mut d as *mut i32), (&mut e as *mut i32));
    let mut f: i32 = 4;
    let mut g: i32 = 5;
    swap_by_ref_2(LvalueRef::bind(&mut f), LvalueRef::bind(&mut g));
    let mut h: *mut i32 = (Box::leak(Box::new(6)) as *mut i32);
    {
        {
            (*libcc2rs::cout_unsafe()).put((*h));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let __p = h;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut i: *mut i32 = Box::leak(Box::new([7, 8, 0_i32])).as_mut_ptr();
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((*i.offset((0) as isize)));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((*i.offset((1) as isize)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        let __p = i;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<i32>(),
            )))
        }
    };
    swap_by_ptr_1(
        (Box::leak(Box::new(7)) as *mut i32),
        (Box::leak(Box::new(8)) as *mut i32),
    );
    swap_by_ptr_1(
        (Box::leak(Box::new(7)) as *mut i32).offset((0) as isize),
        (Box::leak(Box::new(8)) as *mut i32).offset((0) as isize),
    );
    swap_by_ref_2(
        LvalueRef::bind(&mut (*(Box::leak(Box::new(9)) as *mut i32))),
        LvalueRef::bind(&mut (*(Box::leak(Box::new(10)) as *mut i32))),
    );
    swap_by_ref_2(
        LvalueRef::bind(&mut (*(Box::leak(Box::new(9)) as *mut i32).offset((0) as isize))),
        LvalueRef::bind(&mut (*(Box::leak(Box::new(10)) as *mut i32).offset((0) as isize))),
    );
    let mut j: UniquePtr<i32> = UniquePtr::new((Box::leak(Box::new(11)) as *mut i32));
    let _dtor_j = DestroyGuard::new(&raw mut j);
    let mut k: *mut i32 = (j).get();
    {
        {
            (*libcc2rs::cout_unsafe()).put((*k));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut l: UniquePtr<i32> = UniquePtr::<i32>::make(11);
    let _dtor_l = DestroyGuard::new(&raw mut l);
    let mut m: *mut i32 = (l).get();
    {
        {
            (*libcc2rs::cout_unsafe()).put((*m));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    assert!(((c) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
