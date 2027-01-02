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
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"abcde".as_ptr(),
        (0..)
            .take_while(|&i| *(c"abcde".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(ci, RandomAccessIterator<libc::c_char>, |ci| {
        Constructor::construct(
            ci,
            ((&mut (RandomAccessIterator::Vec((s).as_mut_ptr()))).bind_lvalue_const(),),
        )
    });
    let r1: *const libc::c_char = &(*Subscripting::subscripting(
        (&mut ci).bind_lvalue_const(),
        (&(1_isize)).bind_lvalue_const(),
    )
    .as_ptr());
    let r2: *const libc::c_char = &(*Subscripting::subscripting(
        (&mut ci).bind_lvalue_const(),
        (&(2_isize)).bind_lvalue_const(),
    )
    .as_ptr());
    let r3: *const libc::c_char = &(*Subscripting::subscripting(
        (&mut ci).bind_lvalue_const(),
        (&(3_isize)).bind_lvalue_const(),
    )
    .as_ptr());
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    object!(cv, RandomAccessIterator<i32>, |cv| Constructor::construct(
        cv,
        ((&mut ((v).begin())).bind_lvalue_const(),)
    ));
    let q: *const i32 = &(*Subscripting::subscripting(
        (&mut cv).bind_lvalue_const(),
        (&(1_isize)).bind_lvalue_const(),
    )
    .as_ptr());
    let mut p: *const i32 = &(*Subscripting::subscripting(
        (&mut cv).bind_lvalue_const(),
        (&(2_isize)).bind_lvalue_const(),
    )
    .as_ptr()) as *const i32;
    s[1_usize] = 'B' as libc::c_char;
    (*(v).element(1_usize)) = 20;
    libc::printf(
        c"%c %c %c %d %d\n".as_ptr() as *const libc::c_char,
        (*r1) as i32,
        (*r2) as i32,
        (*r3) as i32,
        *q,
        *p,
    );
    0
}
pub unsafe fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_2(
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
pub unsafe fn allocator_construct_3(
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
pub unsafe fn allocator_destroy_4(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn __cpp2rust_init_globals() {}
