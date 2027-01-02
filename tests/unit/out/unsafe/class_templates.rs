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
pub struct MyContainer_int_ {
    vec_: CxxVector<i32>,
}
impl MyContainer_int_ {
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const MyContainer_int_;
        return ((*this).vec_).empty();
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const MyContainer_int_;
        return ((*this).vec_).size();
    }
    pub unsafe fn back_4(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut MyContainer_int_;
        return LvalueRef::bind(&mut *((*this).vec_).back());
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut MyContainer_int_;
        CxxVector::pop_back((&mut (*this).vec_).bind_lvalue());
        return;
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, item: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut MyContainer_int_;
        let item = item.as_ptr() as *const i32;
        CxxVector::push_back((&mut (*this).vec_).bind_lvalue(), *item);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<MyContainer_int_>) {
        let _a0 = _a0.as_ptr() as *mut MyContainer_int_;
        Constructor::construct(&raw mut (*this).vec_, ((&mut (*_a0).vec_).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).vec_, ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct MyContainer_char_ {
    vec_: CxxVector<libc::c_char>,
}
impl MyContainer_char_ {
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const MyContainer_char_;
        return ((*this).vec_).empty();
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const MyContainer_char_;
        return ((*this).vec_).size();
    }
    pub unsafe fn back_4(this: LvalueRef<Self>) -> LvalueRef<libc::c_char> {
        let this = this.as_ptr() as *mut MyContainer_char_;
        return LvalueRef::bind(&mut *((*this).vec_).back());
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut MyContainer_char_;
        CxxVector::pop_back((&mut (*this).vec_).bind_lvalue());
        return;
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, item: LvalueRef<Const<libc::c_char>>) {
        let this = this.as_ptr() as *mut MyContainer_char_;
        let item = item.as_ptr() as *const libc::c_char;
        CxxVector::push_back((&mut (*this).vec_).bind_lvalue(), *item);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<MyContainer_char_>) {
        let _a0 = _a0.as_ptr() as *mut MyContainer_char_;
        Constructor::construct(&raw mut (*this).vec_, ((&mut (*_a0).vec_).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).vec_, ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct MyContainer_float_ {
    vec_: CxxVector<f32>,
}
impl MyContainer_float_ {
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const MyContainer_float_;
        return ((*this).vec_).empty();
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const MyContainer_float_;
        return ((*this).vec_).size();
    }
    pub unsafe fn back_4(this: LvalueRef<Self>) -> LvalueRef<f32> {
        let this = this.as_ptr() as *mut MyContainer_float_;
        return LvalueRef::bind(&mut *((*this).vec_).back());
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut MyContainer_float_;
        CxxVector::pop_back((&mut (*this).vec_).bind_lvalue());
        return;
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, item: LvalueRef<Const<f32>>) {
        let this = this.as_ptr() as *mut MyContainer_float_;
        let item = item.as_ptr() as *const f32;
        CxxVector::push_back((&mut (*this).vec_).bind_lvalue(), *item);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<MyContainer_float_>) {
        let _a0 = _a0.as_ptr() as *mut MyContainer_float_;
        Constructor::construct(&raw mut (*this).vec_, ((&mut (*_a0).vec_).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).vec_, ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Boxed_short_ {
    pub value: i16,
}
impl Boxed_short_ {
    pub unsafe fn twice(mut v: i16) -> i16 {
        return ((v as i32) + (v as i32)) as i16;
    }
    pub unsafe fn plus(this: LvalueRef<Const<Self>>, mut other: i16) -> i16 {
        let this = this.as_ptr() as *const Boxed_short_;
        return (((*this).value as i32) + (other as i32)) as i16;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Boxed_int_ {
    pub value: i32,
}
impl Boxed_int_ {
    pub unsafe fn twice(mut v: i32) -> i32 {
        return (v) + (v);
    }
    pub unsafe fn plus(this: LvalueRef<Const<Self>>, mut other: i32) -> i32 {
        let this = this.as_ptr() as *const Boxed_int_;
        return ((*this).value) + (other);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Boxed_long_ {
    pub value: i64,
}
impl Boxed_long_ {
    pub unsafe fn twice(mut v: i64) -> i64 {
        return (v) + (v);
    }
    pub unsafe fn plus(this: LvalueRef<Const<Self>>, mut other: i64) -> i64 {
        let this = this.as_ptr() as *const Boxed_long_;
        return ((*this).value) + (other);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer_int__Inner_int_ {
    pub t: i32,
    pub u: i32,
}
impl Outer_int__Inner_int_ {
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Outer_int__Inner_int_;
        return ((*this).t as i32) + ((*this).u as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer_int_ {
    pub v: i32,
}
impl Outer_int_ {
    pub unsafe fn with(this: LvalueRef<Const<Self>>, mut n: i32) -> Outer_int__Inner_int_ {
        let this = this.as_ptr() as *const Outer_int_;
        return Outer_int__Inner_int_ { t: (*this).v, u: n };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer_long__Inner_int_ {
    pub t: i64,
    pub u: i32,
}
impl Outer_long__Inner_int_ {
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Outer_long__Inner_int_;
        return ((*this).t as i32) + ((*this).u as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer_long__Inner_char_ {
    pub t: i64,
    pub u: libc::c_char,
}
impl Outer_long__Inner_char_ {
    pub unsafe fn sum(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Outer_long__Inner_char_;
        return ((*this).t as i32) + ((*this).u as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Outer_long_ {
    pub v: i64,
}
impl Outer_long_ {
    pub unsafe fn with(this: LvalueRef<Const<Self>>, mut n: i32) -> Outer_long__Inner_int_ {
        let this = this.as_ptr() as *const Outer_long_;
        return Outer_long__Inner_int_ { t: (*this).v, u: n };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Elem {
    pub i: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(ev, CxxVector<Elem>, |ev| Constructor::construct(ev, ()));
    CxxVector::push_back((&mut ev).bind_lvalue(), Elem { i: 2 });
    assert!(((*(ev).element(0_usize)).i) == (2));
    assert!((Boxed_short_::twice(2_i16,) as i32) == (4));
    let mut oi: Outer_int_ = Outer_int_ { v: 3 };
    {
        temporary!(__tmp_0: Outer_int__Inner_int_ = ZeroInitialization::zero_init());
        assert!(
            (Outer_int__Inner_int_::sum(LvalueRef::bind(
                &(*(temporary!(__tmp_0 = Outer_int_::with(LvalueRef::bind(&raw const oi), 4,))))
            ),)) == (7)
        )
    };
    let mut ol: Outer_long_ = Outer_long_ { v: 5_i64 };
    let mut ic: Outer_long__Inner_char_ = Outer_long__Inner_char_ {
        t: 6_i64,
        u: ('a' as libc::c_char),
    };
    {
        temporary!(__tmp_1: Outer_long__Inner_int_ = ZeroInitialization::zero_init());
        assert!(
            (Outer_long__Inner_int_::sum(LvalueRef::bind(
                &(*(temporary!(__tmp_1 = Outer_long_::with(LvalueRef::bind(&raw const ol), 2,))))
            ),)) == (7)
        )
    };
    assert!(
        (Outer_long__Inner_char_::sum(LvalueRef::bind(&raw const ic),))
            == ((6) + (('a' as libc::c_char) as i32))
    );
    assert!((Boxed_int_::twice(3,)) == (6));
    let mut bi: Boxed_int_ = Boxed_int_ { value: 4 };
    assert!((Boxed_int_::plus(LvalueRef::bind(&raw const bi), 5,)) == (9));
    assert!((Boxed_long_::twice(10_i64,)) == (20_i64));
    let mut bl: Boxed_long_ = Boxed_long_ { value: 7_i64 };
    assert!((Boxed_long_::plus(LvalueRef::bind(&raw const bl), 1_i64,)) == (8_i64));
    object!(imc, MyContainer_int_::constructor_1());
    assert!(MyContainer_int_::empty(LvalueRef::bind(&raw const imc),));
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_2 = 1);
            MyContainer_int_::push_back(
                LvalueRef::bind(&raw mut imc),
                LvalueRef::bind(&mut __tmp_2),
            )
        }
    };
    assert!(
        ((MyContainer_int_::size(LvalueRef::bind(&raw const imc),)) == (1_usize))
            && ((*((MyContainer_int_::back_4(LvalueRef::bind(&raw mut imc),)).as_ptr()
                as *mut i32))
                == (1))
    );
    MyContainer_int_::pop_back(LvalueRef::bind(&raw mut imc));
    assert!(MyContainer_int_::empty(LvalueRef::bind(&raw const imc),));
    object!(cmc, MyContainer_char_::constructor_1());
    assert!(MyContainer_char_::empty(LvalueRef::bind(&raw const cmc),));
    {
        temporary!(__tmp_3: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_3 = 'a' as libc::c_char);
            MyContainer_char_::push_back(
                LvalueRef::bind(&raw mut cmc),
                LvalueRef::bind(&mut __tmp_3),
            )
        }
    };
    assert!(
        ((MyContainer_char_::size(LvalueRef::bind(&raw const cmc),)) == (1_usize))
            && (((*((MyContainer_char_::back_4(LvalueRef::bind(&raw mut cmc),)).as_ptr()
                as *mut libc::c_char)) as i32)
                == (('a' as libc::c_char) as i32))
    );
    MyContainer_char_::pop_back(LvalueRef::bind(&raw mut cmc));
    assert!(MyContainer_char_::empty(LvalueRef::bind(&raw const cmc),));
    object!(fmc, MyContainer_float_::constructor_1());
    assert!(MyContainer_float_::empty(LvalueRef::bind(&raw const fmc),));
    {
        temporary!(__tmp_4: f32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_4 = 1_f64 as f32);
            MyContainer_float_::push_back(
                LvalueRef::bind(&raw mut fmc),
                LvalueRef::bind(&mut __tmp_4),
            )
        }
    };
    assert!(
        ((MyContainer_float_::size(LvalueRef::bind(&raw const fmc),)) == (1_usize))
            && (((*((MyContainer_float_::back_4(LvalueRef::bind(&raw mut fmc),)).as_ptr()
                as *mut f32)) as f64)
                == (1_f64))
    );
    MyContainer_float_::pop_back(LvalueRef::bind(&raw mut fmc));
    assert!(MyContainer_float_::empty(LvalueRef::bind(&raw const fmc),));
    return 0;
}
pub unsafe fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<Elem>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Elem {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Elem>;
    return <CxxAllocator<Elem> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<libc::c_char>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut libc::c_char {
    let self_ = self_.as_ptr() as *mut CxxAllocator<libc::c_char>;
    return <CxxAllocator<libc::c_char> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<f32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f32>;
    return <CxxAllocator<f32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_4(_a0: LvalueRef<Const<CxxAllocator<Elem>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Elem>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Elem>() as u64) as usize;
}
pub unsafe fn allocator_max_size_5(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_6(_a0: LvalueRef<Const<CxxAllocator<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<libc::c_char>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize;
}
pub unsafe fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<f32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f32>() as u64) as usize;
}
pub unsafe fn allocator_construct_8(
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
pub unsafe fn allocator_construct_9(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
    args: LvalueRef<Const<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *const libc::c_char;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_10(
    _a0: LvalueRef<CxxAllocator<f32>>,
    mut object: *mut f32,
    args: LvalueRef<Const<f32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f32>;
    let args = args.as_ptr() as *const f32;
    {
        let __p: *mut f32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_11(
    _a0: LvalueRef<CxxAllocator<Elem>>,
    mut object: *mut Elem,
    args: RvalueRef<Elem>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Elem>;
    let args = args.as_ptr() as *mut Elem;
    {
        let __p: *mut Elem = (object as *mut ::libc::c_void).cast();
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
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
    args: RvalueRef<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *mut libc::c_char;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_14(
    _a0: LvalueRef<CxxAllocator<f32>>,
    mut object: *mut f32,
    args: RvalueRef<f32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f32>;
    let args = args.as_ptr() as *mut f32;
    {
        let __p: *mut f32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_15(_a0: LvalueRef<CxxAllocator<Elem>>, mut object: *mut Elem) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Elem>;
}
pub unsafe fn allocator_destroy_16(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_17(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
}
pub unsafe fn allocator_destroy_18(_a0: LvalueRef<CxxAllocator<f32>>, mut object: *mut f32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f32>;
}
pub unsafe fn allocator_operator_EqualEqual_19(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_20(
    _a0: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<libc::c_char>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<libc::c_char>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_21(
    _a0: LvalueRef<Const<CxxAllocator<f32>>>,
    _a1: LvalueRef<Const<CxxAllocator<f32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<f32>;
    return true;
}
impl Constructor<(RvalueRef<Self>,)> for Elem {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
