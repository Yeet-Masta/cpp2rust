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
pub struct Outer_RunInfo {
    pub block_idx: i32,
    pub num_extra_zero_runs: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Outer {
    pub runs: CxxVector<Outer_RunInfo>,
}
impl Outer {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_ptr() as *mut Outer;
        Constructor::construct(&raw mut (*this).runs, ((&mut (*_a0).runs).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).runs, ());
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(o, Outer::constructor_1());
    let mut info: Outer_RunInfo = <Outer_RunInfo>::default();
    info.block_idx = 1;
    info.num_extra_zero_runs = 2;
    CxxVector::push_back((&mut o.runs).bind_lvalue(), info);
    assert!(((o.runs).size()) == (1_usize));
    assert!(((*(o.runs).element(0_usize)).block_idx) == (1));
    assert!(((*(o.runs).element(0_usize)).num_extra_zero_runs) == (2));
    return 0;
}
pub unsafe fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<Outer_RunInfo>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Outer_RunInfo {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Outer_RunInfo>;
    return <CxxAllocator<Outer_RunInfo> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<Outer_RunInfo>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Outer_RunInfo>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Outer_RunInfo>() as u64) as usize;
}
pub unsafe fn allocator_construct_2(
    _a0: LvalueRef<CxxAllocator<Outer_RunInfo>>,
    mut object: *mut Outer_RunInfo,
    args: LvalueRef<Const<Outer_RunInfo>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Outer_RunInfo>;
    let args = args.as_ptr() as *const Outer_RunInfo;
    {
        let __p: *mut Outer_RunInfo = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<Outer_RunInfo>>,
    mut object: *mut Outer_RunInfo,
    args: RvalueRef<Outer_RunInfo>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Outer_RunInfo>;
    let args = args.as_ptr() as *mut Outer_RunInfo;
    {
        let __p: *mut Outer_RunInfo = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_4(
    _a0: LvalueRef<CxxAllocator<Outer_RunInfo>>,
    mut object: *mut Outer_RunInfo,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Outer_RunInfo>;
}
pub unsafe fn allocator_operator_EqualEqual_5(
    _a0: LvalueRef<Const<CxxAllocator<Outer_RunInfo>>>,
    _a1: LvalueRef<Const<CxxAllocator<Outer_RunInfo>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Outer_RunInfo>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Outer_RunInfo>;
    return true;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Outer_RunInfo {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Outer_RunInfo {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
