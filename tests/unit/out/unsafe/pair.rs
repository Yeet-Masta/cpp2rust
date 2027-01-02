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
    let mut p1: (f64, i32) = (1 as f64, 2);
    assert!(((p1).0) == (1_f64));
    assert!(((p1).1) == (2));
    let mut p2: (f64, i32) = (3 as f64, 4);
    assert!(((p2).0) == (3_f64));
    assert!(((p2).1) == (4));
    object!(p3, (f64, i32), |p3| Constructor::construct(
        p3,
        ((&mut ((5, 6))).bind_rvalue(),)
    ));
    assert!(((p3).0) == (5_f64));
    assert!(((p3).1) == (6));
    let arr: [i32; 2] = [1, 2];
    let mut n: u32 = 2_u32;
    object!(
        const_ptr_pairs,
        CxxVector<(*const i32, u64)>,
        |const_ptr_pairs| Constructor::construct(const_ptr_pairs, (1_usize,))
    );
    {
        temporary!(__tmp_1: (*const i32, u32) = ZeroInitialization::zero_init());
        match (
            temporary!(__tmp_1 = (arr.as_ptr().offset((1) as isize), n)) as *mut (*const i32, u32),
        ) {
            (__tmp_0,) => AssignableFrom::assign_from(
                (&mut *(const_ptr_pairs).element(0_usize)).bind_lvalue(),
                (__tmp_0).bind_rvalue(),
            )
            .as_ptr(),
        }
    };
    assert!(
        ((*(*(const_ptr_pairs).element(0_usize)).0) == (2))
            && (((*(const_ptr_pairs).element(0_usize)).1) == (2_u64))
    );
    let mut p: (i32, i32) = (1, 2);
    let mut q: (i32, i32) = (3, 4);
    let mut f: *mut i32 = &mut (p).0 as *mut i32;
    CopyAssignable::copy_assign((&mut p).bind_lvalue(), (&mut q).bind_lvalue_const()).as_ptr();
    assert!((*f) == (3));
    let alias: *mut (i32, i32) = &mut p;
    CopyAssignable::copy_assign((&mut p).bind_lvalue(), (alias).bind_lvalue_const()).as_ptr();
    assert!((*f) == (3));
    let mut a: (i32, i32) = (1, 2);
    let mut pa: *mut i32 = &mut (a).0 as *mut i32;
    object!(b, (i32, i32), |b| Constructor::construct(
        b,
        ((&mut a).bind_rvalue(),)
    ));
    (*pa) = 9;
    assert!(((b).0) == (1));
    assert!(((a).0) == (9));
    let mut d: (i32, i32) = (1, 2);
    let mut s: (i32, i32) = (3, 4);
    let mut pd: *mut i32 = &mut (d).0 as *mut i32;
    let mut ps: *mut i32 = &mut (s).0 as *mut i32;
    MoveAssignable::move_assign((&mut d).bind_lvalue(), (&mut s).bind_rvalue()).as_ptr();
    assert!((*pd) == (3));
    (*ps) = 5;
    assert!(((d).0) == (3));
    assert!(((s).0) == (5));
    let mut w: (i64, i64) = (1 as i64, 2 as i64);
    let mut narrow: (i32, i32) = (3, 4);
    let mut pw: *mut i64 = &mut (w).0 as *mut i64;
    AssignableFrom::assign_from((&mut w).bind_lvalue(), (&mut narrow).bind_lvalue_const()).as_ptr();
    assert!((*pw) == (3_i64));
    let mut m: (i32, i32) = (5, 6);
    AssignableFrom::assign_from((&mut w).bind_lvalue(), (&mut m).bind_rvalue()).as_ptr();
    assert!((*pw) == (5_i64));
    (*CopyAssignable::copy_assign((&mut p).bind_lvalue(), (&mut q).bind_lvalue_const()).as_ptr())
        .1 = 7;
    assert!((((p).1) == (7)) && (((q).1) == (4)));
    (*MoveAssignable::move_assign((&mut d).bind_lvalue(), (&mut q).bind_rvalue()).as_ptr()).0 = 8;
    assert!((((d).0) == (8)) && (((d).1) == (4)));
    (*AssignableFrom::assign_from((&mut w).bind_lvalue(), (&mut narrow).bind_lvalue_const())
        .as_ptr())
    .1 = 9_i64;
    assert!((((w).0) == (3_i64)) && (((w).1) == (9_i64)));
    (*AssignableFrom::assign_from((&mut w).bind_lvalue(), (&mut narrow).bind_rvalue()).as_ptr())
        .0 = 10_i64;
    assert!(((*pw) == (10_i64)) && (((w).1) == (4_i64)));
    object!(
        pairs,
        CxxVector<(i32, i32)>,
        |pairs| Constructor::construct(
            pairs,
            (
                (&mut (CxxInitializerList::new(&mut ([(1, 2), (3, 4),]) as *const (i32, i32), 2)))
                    .bind_parameter_object(),
            )
        )
    );
    let mut first: *mut i32 = &mut (*(pairs).element(0_usize)).0 as *mut i32;
    {
        temporary!(__tmp_2: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut pairs).bind_lvalue(),
            (temporary!(
                __tmp_2,
                Constructor::construct(
                    &raw mut __tmp_2,
                    ((&mut ((pairs).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    assert!(((*first) == (3)) && (((*(pairs).element(0_usize)).1) == (4)));
    (*first) = 5;
    assert!(((*(pairs).element(0_usize)).0) == (5));
    let mut left: (i32, i32) = (1, 2);
    let mut right: (i32, i32) = (3, 4);
    let mut pl: *mut i32 = &mut (left).0 as *mut i32;
    let mut pr: *mut i32 = &mut (right).0 as *mut i32;
    swap((&mut left).bind_lvalue(), (&mut right).bind_lvalue());
    assert!(((*pl) == (3)) && ((*pr) == (1)));
    assert!((((left).1) == (4)) && (((right).1) == (2)));
    return 0;
}
pub unsafe fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<(*const i32, u64)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (*const i32, u64) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(*const i32, u64)>;
    return <CxxAllocator<(*const i32, u64)> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (i32, i32) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    return <CxxAllocator<(i32, i32)> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_2(
    _a0: LvalueRef<Const<CxxAllocator<(*const i32, u64)>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(*const i32, u64)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(*const i32, u64)>() as u64) as usize;
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<(i32, i32)>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(i32, i32)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(i32, i32)>() as u64) as usize;
}
pub unsafe fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<(*const i32, u64)>>,
    mut object: *mut (*const i32, u64),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(*const i32, u64)>;
    {
        let __p: *mut (*const i32, u64) = (object as *mut ::libc::c_void).cast();
        (__p).write((std::ptr::null(), 0_u64));
        __p
    };
}
pub unsafe fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut object: *mut (i32, i32),
    args: LvalueRef<Const<(i32, i32)>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *const (i32, i32);
    {
        let __p: *mut (i32, i32) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_6(
    _a0: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut object: *mut (i32, i32),
    args: RvalueRef<(i32, i32)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        let __p: *mut (i32, i32) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_destroy_7(
    _a0: LvalueRef<CxxAllocator<(*const i32, u64)>>,
    mut object: *mut (*const i32, u64),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(*const i32, u64)>;
}
pub unsafe fn allocator_destroy_8(
    _a0: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut object: *mut (i32, i32),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, i32)>;
}
pub unsafe fn __cpp2rust_init_globals() {}
