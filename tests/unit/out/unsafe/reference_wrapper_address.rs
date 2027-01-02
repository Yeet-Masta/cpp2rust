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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct X {
    pub n: i32,
}
pub unsafe fn construct_1(object: LvalueRef<*mut X>, args: LvalueRef<X>) {
    let object = object.as_ptr() as *mut *mut X;
    let args = args.as_ptr() as *mut X;
    {
        let __p: *mut *mut X = ((object) as *mut ::libc::c_void).cast();
        (__p).write((args).bind_lvalue().as_ptr());
        __p
    };
}
pub unsafe fn construct_2(object: LvalueRef<*mut X>, args: RvalueRef<*mut X>) {
    let object = object.as_ptr() as *mut *mut X;
    let args = args.as_ptr() as *mut *mut X;
    {
        let __p: *mut *mut X = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn show_3(o: LvalueRef<*mut X>) {
    let o = o.as_ptr() as *mut *mut X;
    let mut p: *mut *mut X = o;
    let mut q: *mut *mut X = o;
    {
        {
            (*libcc2rs::cout_unsafe()).put((p) == (q));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
}
pub unsafe fn show_4(o: LvalueRef<*mut X>) {
    let o = o.as_ptr() as *mut *mut X;
    let mut p: *mut *mut X = o;
    let mut q: *mut *mut X = o;
    {
        {
            (*libcc2rs::cout_unsafe()).put((p) == (q));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: X = X { n: 4 };
    let mut y: X = X { n: 5 };
    let mut w: *mut X = (&mut x).bind_lvalue().as_ptr();
    show_3(LvalueRef::bind(&mut w));
    construct_1(LvalueRef::bind(&mut w), LvalueRef::bind(&mut y));
    {
        {
            (*libcc2rs::cout_unsafe()).put((*(w)).n);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut px: *mut X = &mut x as *mut X;
    show_4(LvalueRef::bind(&mut px));
    {
        temporary!(__tmp_0: *mut X = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_0 = &mut y as *mut X);
            construct_2(LvalueRef::bind(&mut px), RvalueRef::bind(&mut __tmp_0))
        }
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put((*px).n);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut pw: *mut *mut X = &mut w;
    {
        match ({
            (*libcc2rs::cout_unsafe()).put((*(*(pw).cast_const())).n);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_1,) => {
                (*__tmp_1).put((*(*pw)).n);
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
}
