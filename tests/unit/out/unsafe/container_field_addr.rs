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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct S {
    pub tag: i32,
    pub v: CxxVector<i32>,
}
impl S {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_ptr() as *mut S;
        (&raw mut (*this).tag).write((*_a0).tag);
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).tag).write(0_i32);
        Constructor::construct(&raw mut (*this).v, ());
    }
}
pub unsafe fn add_0(mut v: *mut CxxVector<i32>, mut k: i32) {
    CxxVector::push_back((v).bind_lvalue(), k);
}
pub unsafe fn run_1(mut h: *mut S) {
    {
        let _v: *mut CxxVector<i32> = &mut (*h).v as *mut CxxVector<i32>;
        let _k: i32 = (*h).tag;
        add_0(_v, _k)
    };
    let mut pv: *mut CxxVector<i32> = &mut (*h).v as *mut CxxVector<i32>;
    CxxVector::push_back((pv).bind_lvalue(), ((*(pv).cast_const()).size()) as i32);
    assert!(
        ((((*h).v).size()) == (2_usize))
            && ((*((*h).v).element(0_usize)) == (7))
            && ((*((*h).v).element(1_usize)) == (1))
    );
    assert!(((*h).tag) == (7));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(local, S::constructor_1());
    local.tag = 7;
    run_1(&mut local as *mut S);
    let mut heap: *mut S = {
        let __p: *mut S = Box::leak(Box::new(<S>::zero_init()));
        S::constructor_1(__p);
        __p
    };
    (*heap).tag = 7;
    run_1(heap);
    {
        let __p = heap;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    return 0;
}
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_operator_EqualEqual_7(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn __cpp2rust_init_globals() {}
