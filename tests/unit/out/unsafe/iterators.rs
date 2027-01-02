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
    let mut x: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"hello".as_ptr(),
        (0..)
            .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_x = DestroyGuard::new(&raw mut x);
    {
        let mut __begin1: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((x).as_mut_ptr());
        let mut __end1: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((x).as_mut_ptr().add((x).len() - 1));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let c: *mut libc::c_char =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char));
            (*c).prefix_inc();
        }
    }
    {
        let mut __begin1: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((x).as_mut_ptr());
        let mut __end1: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((x).as_mut_ptr().add((x).len() - 1));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let c: *mut libc::c_char =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char));
            libc::printf(c"%c\n".as_ptr() as *const libc::c_char, (*c) as i32);
        }
    }
    {
        let mut __begin1: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((x).as_mut_ptr());
        let mut __end1: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((x).as_mut_ptr().add((x).len() - 1));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char =
                *((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char);
            libc::printf(c"%c\n".as_ptr() as *const libc::c_char, c as i32);
        }
    }
    object!(v, CxxVector<*mut i32>, |v| Constructor::construct(v, ()));
    CxxVector::push_back((&mut v).bind_lvalue(), Box::leak(Box::new(2)) as *mut i32);
    CxxVector::push_back((&mut v).bind_lvalue(), Box::leak(Box::new(3)) as *mut i32);
    {
        let mut __begin1: RandomAccessIterator<*mut i32> = (v).begin();
        let mut __end1: RandomAccessIterator<*mut i32> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut p: *mut i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut *mut i32);
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, *p);
        }
    }
    return 0;
}
pub unsafe fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<*mut i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<*mut i32>;
    return <CxxAllocator<*mut i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<*mut i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<*mut i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<*mut i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_2(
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
pub unsafe fn allocator_destroy_3(
    _a0: LvalueRef<CxxAllocator<*mut i32>>,
    mut object: *mut *mut i32,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut i32>;
}
pub unsafe fn __cpp2rust_init_globals() {}
