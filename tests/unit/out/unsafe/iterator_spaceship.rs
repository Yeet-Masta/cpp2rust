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
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([5, 3, 1, 4,]) as *const i32), 4)))
                .bind_parameter_object(),
        )
    ));
    let mut a: RandomAccessIterator<i32> = (v).begin();
    let mut b: RandomAccessIterator<i32> = (v).end();
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        ((libcc2rs::is_lt(
            (__normal_iterator_operator_Spaceship_0(LvalueRef::bind(&a), LvalueRef::bind(&b))),
        )) as i32),
        ((libcc2rs::is_gt(
            (__normal_iterator_operator_Spaceship_0(LvalueRef::bind(&b), LvalueRef::bind(&a))),
        )) as i32),
    );
    0
}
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
pub unsafe fn __normal_iterator_operator_Spaceship_0(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const RandomAccessIterator<i32>);
    let b = (b.as_ptr() as *const RandomAccessIterator<i32>);
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            let mut __r: isize = 0;
            Subtraction::subtraction(
                &raw mut __r,
                (a).bind_lvalue_const(),
                (b).bind_lvalue_const(),
            );
            __r
        }),
        &(0_isize),
    ));
}
pub unsafe fn __cpp2rust_init_globals() {}
