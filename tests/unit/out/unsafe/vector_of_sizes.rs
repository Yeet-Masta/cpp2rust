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
    object!(v, CxxVector<u64>, |v| Constructor::construct(
        v,
        (3_usize, (&mut (5_u64)).bind_lvalue_const())
    ));
    let mut n: usize = 2_usize;
    object!(w, CxxVector<u64>, |w| Constructor::construct(
        w,
        (
            n,
            ((&mut n as *const usize).cast::<u64>()).bind_lvalue_const()
        )
    ));
    object!(x, CxxVector<u64>, |x| Constructor::construct(x, (n,)));
    {
        temporary!(__tmp_0: RandomAccessIterator<u64> = ZeroInitialization::zero_init());
        CxxVector::insert_fill(
            (&mut w).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    &raw mut __tmp_0,
                    ((&mut ((w).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            n,
            (&mut (n as u64)).bind_lvalue_const(),
        )
    };
    CxxVector::assign_fill(
        (&mut w).bind_lvalue(),
        n,
        (&mut ((n).wrapping_add(1_usize) as u64)).bind_lvalue_const(),
    );
    object!(y, CxxVector<i32>, |y| Constructor::construct(
        y,
        (3_usize, (&mut (5)).bind_lvalue_const())
    ));
    libc::printf(
        c"%zu %zu %zu %zu\n".as_ptr() as *const libc::c_char,
        (v).size(),
        (w).size(),
        *(w).element(0_usize),
        ((x).size()).wrapping_add((y).size()),
    );
    0
}
pub unsafe fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<u64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u64>;
    return <CxxAllocator<u64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<u64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: *mut u64,
    args: LvalueRef<Const<u64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u64>;
    let args = args.as_ptr() as *const u64;
    {
        let __p: *mut u64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_5(_a0: LvalueRef<CxxAllocator<u64>>, mut object: *mut u64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u64>;
    {
        let __p: *mut u64 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_u64);
        __p
    };
}
pub unsafe fn allocator_construct_6(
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
pub unsafe fn allocator_construct_7(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: *mut u64,
    args: RvalueRef<u64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u64>;
    let args = args.as_ptr() as *mut u64;
    {
        let __p: *mut u64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_8(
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
pub unsafe fn allocator_destroy_9(_a0: LvalueRef<CxxAllocator<u64>>, mut object: *mut u64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u64>;
}
pub unsafe fn allocator_destroy_10(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn __cpp2rust_init_globals() {}
