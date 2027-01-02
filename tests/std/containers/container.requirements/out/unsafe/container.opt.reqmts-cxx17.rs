#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0() {
    object!(a, CxxVector<i32>, |a| Constructor::construct(
        a,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2,]) as *const i32, 2)))
                .bind_parameter_object(),
        )
    ));
    object!(b, CxxVector<i32>, |b| Constructor::construct(
        b,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2,]) as *const i32, 2)))
                .bind_parameter_object(),
        )
    ));
    object!(c, CxxVector<i32>, |c| Constructor::construct(
        c,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )) && (!(NotEqualComparable::is_not_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))
    );
    assert!(
        (NotEqualComparable::is_not_equal(
            (&mut a).bind_lvalue_const(),
            (&mut c).bind_lvalue_const()
        )) && (!(Cpp17EqualityComparable::is_equal(
            (&mut a).bind_lvalue_const(),
            (&mut c).bind_lvalue_const()
        )))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct ordering_Key {
    pub v: i32,
}
impl ordering_Key {
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<ordering_Key>>,
    ) -> bool {
        let this = this.as_ptr() as *const ordering_Key;
        let o = o.as_ptr() as *const ordering_Key;
        return ((*this).v) < ((*o).v);
    }
}
pub unsafe fn test_1() {
    object!(a, CxxVector<ordering_Key>, |a| Constructor::construct(
        a,
        ((&mut (CxxInitializerList::new(
            &mut ([ordering_Key { v: 1 }, ordering_Key { v: 2 },]) as *const ordering_Key,
            2
        )))
            .bind_parameter_object(),)
    ));
    object!(b, CxxVector<ordering_Key>, |b| Constructor::construct(
        b,
        ((&mut (CxxInitializerList::new(
            &mut ([ordering_Key { v: 1 }, ordering_Key { v: 3 },]) as *const ordering_Key,
            2
        )))
            .bind_parameter_object(),)
    ));
    object!(c, CxxVector<ordering_Key>, |c| Constructor::construct(
        c,
        ((&mut (CxxInitializerList::new(
            &mut ([
                ordering_Key { v: 1 },
                ordering_Key { v: 2 },
                ordering_Key { v: 0 },
            ]) as *const ordering_Key,
            3
        )))
            .bind_parameter_object(),)
    ));
    assert!(
        (LessThanComparable::is_less((&mut a).bind_lvalue_const(), (&mut b).bind_lvalue_const()))
            && (!(LessThanComparable::is_less(
                (&mut b).bind_lvalue_const(),
                (&mut a).bind_lvalue_const()
            )))
            && (LessThanComparable::is_less(
                (&mut a).bind_lvalue_const(),
                (&mut c).bind_lvalue_const()
            ))
    );
    assert!(
        (GreaterThanComparable::is_greater(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )) && (!(GreaterThanComparable::is_greater(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))
    );
    assert!(
        (LessEqualComparable::is_less_equal(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )) && (LessEqualComparable::is_less_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )) && (!(LessEqualComparable::is_less_equal(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )))
    );
    assert!(
        (GreaterEqualComparable::is_greater_equal(
            (&mut a).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )) && (GreaterEqualComparable::is_greater_equal(
            (&mut b).bind_lvalue_const(),
            (&mut a).bind_lvalue_const()
        )) && (!(GreaterEqualComparable::is_greater_equal(
            (&mut a).bind_lvalue_const(),
            (&mut b).bind_lvalue_const()
        )))
    );
}
pub unsafe fn test_2() {
    object!(a, CxxVector<f64>, |a| Constructor::construct(
        a,
        (
            (&mut (CxxInitializerList::new(&mut ([(f32::NAN) as f64, 1_f64,]) as *const f64, 2)))
                .bind_parameter_object(),
        )
    ));
    object!(b, CxxVector<f64>, |b| Constructor::construct(
        b,
        (
            (&mut (CxxInitializerList::new(&mut ([(f32::NAN) as f64, 2_f64,]) as *const f64, 2)))
                .bind_parameter_object(),
        )
    ));
    assert!(
        (LessThanComparable::is_less((&mut a).bind_lvalue_const(), (&mut b).bind_lvalue_const()))
            && (GreaterThanComparable::is_greater(
                (&mut b).bind_lvalue_const(),
                (&mut a).bind_lvalue_const()
            ))
            && (LessEqualComparable::is_less_equal(
                (&mut a).bind_lvalue_const(),
                (&mut b).bind_lvalue_const()
            ))
            && (!(GreaterEqualComparable::is_greater_equal(
                (&mut a).bind_lvalue_const(),
                (&mut b).bind_lvalue_const()
            )))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    test_2();
    return 0;
}
pub unsafe fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<ordering_Key>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut ordering_Key {
    let self_ = self_.as_ptr() as *mut CxxAllocator<ordering_Key>;
    return <CxxAllocator<ordering_Key> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_5(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f64>;
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_6(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<ordering_Key>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<ordering_Key>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<ordering_Key>() as u64) as usize;
}
pub unsafe fn allocator_max_size_8(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub unsafe fn allocator_construct_9(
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
pub unsafe fn allocator_construct_10(
    _a0: LvalueRef<CxxAllocator<ordering_Key>>,
    mut object: *mut ordering_Key,
    args: LvalueRef<Const<ordering_Key>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<ordering_Key>;
    let args = args.as_ptr() as *const ordering_Key;
    {
        let __p: *mut ordering_Key = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_11(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_12(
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
pub unsafe fn allocator_construct_13(
    _a0: LvalueRef<CxxAllocator<ordering_Key>>,
    mut object: *mut ordering_Key,
    args: RvalueRef<ordering_Key>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<ordering_Key>;
    let args = args.as_ptr() as *mut ordering_Key;
    {
        let __p: *mut ordering_Key = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_14(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *mut f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_15(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_16(
    _a0: LvalueRef<CxxAllocator<ordering_Key>>,
    mut object: *mut ordering_Key,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<ordering_Key>;
}
pub unsafe fn allocator_destroy_17(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for ordering_Key {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(Self::operator_lt(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for ordering_Key {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for ordering_Key {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
