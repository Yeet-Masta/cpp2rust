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
pub struct p4_reference_const_cast_Pair {
    pub x: i32,
}
pub unsafe fn take_1(r: RvalueRef<i32>) {
    let r = r.as_ptr() as *mut i32;
    (*r) = 8;
}
pub unsafe fn test_2() {
    let mut v: i32 = 1;
    let cr: *const i32 = &v;
    (*(&raw const (*cr) as *mut i32)) = 2;
    assert!((v) == (2));
    take_1(RvalueRef::bind(&raw const (*cr) as *mut i32));
    assert!((v) == (8));
    let mut pair: p4_reference_const_cast_Pair = p4_reference_const_cast_Pair { x: 1 };
    let cpair: *const p4_reference_const_cast_Pair = &pair;
    (*(&raw const (*cpair) as *mut p4_reference_const_cast_Pair)).x = 2;
    assert!((pair.x) == (2));
    object!(vec_, CxxVector<i32>, |vec_| Constructor::construct(
        vec_,
        ((&mut (CxxInitializerList::new(&mut ([1,]) as *const i32, 1))).bind_parameter_object(),)
    ));
    let cvec: *const CxxVector<i32> = &vec_;
    CxxVector::push_back((&raw const (*cvec) as *mut CxxVector<i32>).bind_lvalue(), 2);
    assert!(((vec_).size()) == (2_usize));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2();
    return 0;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
