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
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct A {
    pub v: i32,
}
impl A {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(3);
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"A\n".as_ptr()) as *const libc::c_char);
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<A>>) {
        let _a0 = _a0.as_ptr() as *const A;
        (&raw mut (*this).v).write(3);
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"copy\n".as_ptr()) as *const libc::c_char);
        };
    }
}
impl Destructible for A {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut A;
        {
            (*libcc2rs::cout_unsafe()).put_c_str((c"~A\n".as_ptr()) as *const libc::c_char);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct C {
    pub __base: A,
}
impl C {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<C>>) {
        let _a0 = _a0.as_ptr() as *const C;
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_ptr() as *mut C;
        A::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        A::constructor_1(&raw mut (*this).__base);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, A::constructor_1());
    let r: *mut A = &mut a;
    let mut p: *mut A = &mut a as *mut A;
    (*p).v;
    let mut b: [A; 2] = ZeroInitialization::zero_init();
    for __tmp_0 in 0..2 {
        A::constructor_1(&raw mut (*&raw mut b)[__tmp_0]);
    }
    let _dtor_b = DestroyGuard::new(&raw mut b);
    {
        object!(c, A::constructor_1());
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put(
                ((&mut (*::std::hint::black_box(::std::ptr::null_mut::<C>()))
                    .__base
                    .v as *mut i32) as usize) as u64,
            );
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put(
                ((&mut (*::std::hint::black_box(::std::ptr::null_mut::<C>()))
                    .__base
                    .v as *mut i32) as usize) as u64,
            );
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
