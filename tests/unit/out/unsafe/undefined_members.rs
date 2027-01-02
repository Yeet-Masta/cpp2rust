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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Iter {
    __empty: EmptyObject,
}
impl Iter {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct Move {
    __empty: EmptyObject,
}
impl Move {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Holder_Iter_ {
    pub t: Iter,
}
impl Holder_Iter_ {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Holder_Iter_>>) {
        let _a0 = _a0.as_ptr() as *const Holder_Iter_;
        Iter::constructor_2(&raw mut (*this).t, LvalueRef::bind(&(*_a0).t));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Holder_Iter_>) {
        let _a0 = _a0.as_ptr() as *mut Holder_Iter_;
        Iter::constructor_2(&raw mut (*this).t, LvalueRef::bind(&(*_a0).t));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Iter::constructor_1(&raw mut (*this).t);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    const _: () = assert!(true, "std::is_default_constructible_v<Local>");;
    const _: () = assert!(true, "std::is_move_constructible_v<Local>");;
    const _: () = assert!(true, "!std::is_copy_constructible_v<Local>");;
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, false as i32);
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        ::std::mem::size_of::<i32>(),
    );
    libc::printf(
        c"%zu\n".as_ptr() as *const libc::c_char,
        ::std::mem::size_of::<i64>(),
    );
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    {
        let mut __begin1: RandomAccessIterator<i32> = (v).begin();
        let mut __end1: RandomAccessIterator<i32> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut i: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32);
            libc::printf(c"%d\n".as_ptr() as *const libc::c_char, i);
        }
    }
    0
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
pub struct Local_0 {
    __empty: EmptyObject,
}
impl Local_0 {}
pub unsafe fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_3(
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
pub unsafe fn allocator_destroy_5(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
impl Iter {
    pub unsafe fn constructor_1(this: *mut Self) {
        unreachable!("Iter::Iter is never defined")
    }
}
impl Iter {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Iter>>) {
        unreachable!("Iter::Iter is never defined")
    }
}
impl MoveAssignable for Move {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("Move::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
