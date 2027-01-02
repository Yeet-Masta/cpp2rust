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
    object!(v1, CxxVector<i32>, |v1| Constructor::construct(v1, ()));
    CxxVector::push_back((&mut v1).bind_lvalue(), 1);
    CxxVector::push_back((&mut v1).bind_lvalue(), 2);
    CxxVector::push_back((&mut v1).bind_lvalue(), 3);
    let mut sum: i32 = 0;
    {
        let mut __begin1: RandomAccessIterator<i32> = (v1).begin();
        let mut __end1: RandomAccessIterator<i32> = (v1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32);
            sum += *x.prefix_inc();
        }
    }
    {
        let mut __begin1: RandomAccessIterator<i32> = (v1).begin();
        let mut __end1: RandomAccessIterator<i32> = (v1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                as *mut i32);
            sum += x;
        }
    }
    {
        let mut __begin1: RandomAccessIterator<i32> = (v1).begin();
        let mut __end1: RandomAccessIterator<i32> = (v1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut i32 =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut i32));
            (*x) += 10;
        }
    }
    {
        let mut __begin1: RandomAccessIterator<i32> = (v1).begin();
        let mut __end1: RandomAccessIterator<i32> = (v1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *const i32 = &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            sum += *x;
        }
    }
    object!(v2, CxxVector<*mut i32>, |v2| Constructor::construct(v2, ()));
    CxxVector::push_back(
        (&mut v2).bind_lvalue(),
        &mut (*(v1).element(0_usize)) as *mut i32,
    );
    CxxVector::push_back(
        (&mut v2).bind_lvalue(),
        &mut (*(v1).element(1_usize)) as *mut i32,
    );
    CxxVector::push_back(
        (&mut v2).bind_lvalue(),
        &mut (*(v1).element(2_usize)) as *mut i32,
    );
    {
        let mut __begin1: RandomAccessIterator<*mut i32> = (v2).begin();
        let mut __end1: RandomAccessIterator<*mut i32> = (v2).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut p: *mut i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut *mut i32);
            (*p) += 5;
        }
    }
    {
        let mut __begin1: RandomAccessIterator<*mut i32> = (v2).begin();
        let mut __end1: RandomAccessIterator<*mut i32> = (v2).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut *mut i32);
            sum += *p;
        }
    }
    {
        let mut __begin1: RandomAccessIterator<*mut i32> = (v2).begin();
        let mut __end1: RandomAccessIterator<*mut i32> = (v2).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut p: *mut i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut *mut i32);
            (*p) += 5;
        }
    }
    {
        let mut __begin1: RandomAccessIterator<*mut i32> = (v2).begin();
        let mut __end1: RandomAccessIterator<*mut i32> = (v2).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut p: *const i32 =
                (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut *mut i32))
                    .cast_const();
            sum += *p;
        }
    }
    assert!((sum) == (168));
    return 0;
}
pub unsafe fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<*mut i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<*mut i32>;
    return <CxxAllocator<*mut i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<*mut i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<*mut i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<*mut i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_4(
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
pub unsafe fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<*mut i32>>,
    mut object: *mut *mut i32,
    args: RvalueRef<*mut i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut i32>;
    let args = args.as_ptr() as *mut *mut i32;
    {
        let __p: *mut *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_7(
    _a0: LvalueRef<CxxAllocator<*mut i32>>,
    mut object: *mut *mut i32,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut i32>;
}
pub unsafe fn __cpp2rust_init_globals() {}
