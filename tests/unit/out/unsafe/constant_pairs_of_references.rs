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
pub struct std_integer_sequence_unsigned_long__0__1_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_ref_,
    pub element: *mut i32,
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {}
impl std___cpp2rust_tuple_elements_1__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ref_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: *mut i32,
}
impl std___cpp2rust_tuple_elements_1__int_ref_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest = rest.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_2_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_0(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_ref_>>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__int_ref_;
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__int_ref__int_ref_;
    return LvalueRef::bind((*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int_ref__int_ref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int_ref__int_ref__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std_tuple_int_ref__int_ref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
}
impl std_tuple_int_ref__int_ref_ {
    pub unsafe fn operator_assign_39_int_int(
        this: LvalueRef<Const<Self>>,
        other: RvalueRef<std_tuple_int__int_>,
    ) -> LvalueRef<Const<std_tuple_int_ref__int_ref_>> {
        let this = this.as_ptr() as *const std_tuple_int_ref__int_ref_;
        let other = other.as_ptr() as *mut std_tuple_int__int_;
        std_tuple_int_ref__int_ref_::__assign_to_52_const_class_std_tuple_int_ref__int_ref__class_std_tuple_int__int__0_1 ( LvalueRef ::bind ( & ( * this ) ) , RvalueRef ::bind ( other ) , <std_integer_sequence_unsigned_long__0__1_ >::default() , ) ;
        return LvalueRef::bind(&(*this));
    }
    unsafe fn __assign_to_52_const_class_std_tuple_int_ref__int_ref__class_std_tuple_int__int__0_1(
        self_: LvalueRef<Const<std_tuple_int_ref__int_ref_>>,
        other: RvalueRef<std_tuple_int__int_>,
        mut _a2: std_integer_sequence_unsigned_long__0__1_,
    ) {
        let self_ = self_.as_ptr() as *const std_tuple_int_ref__int_ref_;
        let other = other.as_ptr() as *mut std_tuple_int__int_;
        {
            (*((get_4(LvalueRef::bind(self_))).as_ptr() as *mut i32)) =
                *((get_5(RvalueRef::bind(other))).as_ptr() as *mut i32);
            (*((get_6(LvalueRef::bind(self_))).as_ptr() as *mut i32)) =
                *((get_7(RvalueRef::bind(other))).as_ptr() as *mut i32)
        };
    }
}
impl std_tuple_int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_1 = values_1.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
pub unsafe fn get_6(t: LvalueRef<Const<std_tuple_int_ref__int_ref_>>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *const std_tuple_int_ref__int_ref_;
    return LvalueRef::bind(
        (__cpp2rust_element_2(LvalueRef::bind(&(*t).__elements.__base))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_4(t: LvalueRef<Const<std_tuple_int_ref__int_ref_>>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *const std_tuple_int_ref__int_ref_;
    return LvalueRef::bind(
        (__cpp2rust_element_3(LvalueRef::bind(&(*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_7(t: RvalueRef<std_tuple_int__int_>) -> RvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__int_;
    return RvalueRef::bind(
        (__cpp2rust_element_0(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32,
    );
}
pub unsafe fn get_5(t: RvalueRef<std_tuple_int__int_>) -> RvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__int_;
    return RvalueRef::bind(
        (__cpp2rust_element_1(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Proxy {
    pub p: *mut i32,
}
impl Proxy {
    pub unsafe fn operator_assign_1(
        this: LvalueRef<Const<Self>>,
        mut v: i32,
    ) -> LvalueRef<Const<Proxy>> {
        let this = this.as_ptr() as *const Proxy;
        (*(*this).p) = v;
        return LvalueRef::bind(&(*this));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let r: (LvalueRef<i32>, LvalueRef<i32>) = ((&mut a).bind_lvalue(), (&mut b).bind_lvalue());
    {
        temporary!(__tmp_0: (i32, i32) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_0 = (5, 6));
            pair_operator_Equal_8(LvalueRef::bind(&r), RvalueRef::bind(&mut __tmp_0))
        }
    };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, a, b);
    let mut c: i32 = 7;
    let mut d: i32 = 8;
    let q: (LvalueRef<i32>, LvalueRef<i32>) = ((&mut c).bind_lvalue(), (&mut d).bind_lvalue());
    pair_operator_Equal_9(LvalueRef::bind(&r), LvalueRef::bind(&q));
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, a, b);
    object!(
        t,
        std_tuple_int_ref__int_ref_::constructor_2_1(
            LvalueRef::bind(&mut a),
            LvalueRef::bind(&mut b)
        )
    );
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std_tuple_int__int_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_1,
                std_tuple_int__int_::constructor_3_1(
                    &raw mut __tmp_1,
                    RvalueRef::bind(temporary!(__tmp_2 = 9)),
                    RvalueRef::bind(temporary!(__tmp_3 = 10))
                )
            );
            std_tuple_int_ref__int_ref_::operator_assign_39_int_int(
                LvalueRef::bind(&raw const t),
                RvalueRef::bind(&mut __tmp_1),
            )
        }
    };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, a, b);
    let s: (Proxy, Proxy) = (
        Proxy {
            p: (&mut a as *mut i32),
        },
        Proxy {
            p: (&mut b as *mut i32),
        },
    );
    {
        temporary!(__tmp_4: (i32, i32) = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_4 = (11, 12));
            pair_operator_Equal_10(LvalueRef::bind(&s), RvalueRef::bind(&mut __tmp_4))
        }
    };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, a, b);
    pair_swap_11(LvalueRef::bind(&q), LvalueRef::bind(&r));
    libc::printf(c"%d %d %d %d\n".as_ptr() as *const libc::c_char, a, b, c, d);
    0
}
pub unsafe fn pair_operator_Equal_9(
    self_: LvalueRef<Const<(LvalueRef<i32>, LvalueRef<i32>)>>,
    other: LvalueRef<Const<(LvalueRef<i32>, LvalueRef<i32>)>>,
) -> LvalueRef<Const<(LvalueRef<i32>, LvalueRef<i32>)>> {
    let self_ = self_.as_ptr() as *const (LvalueRef<i32>, LvalueRef<i32>);
    let other = other.as_ptr() as *const (LvalueRef<i32>, LvalueRef<i32>);
    (*((*self_).0.as_ptr() as *mut i32)) = *((*other).0.as_ptr() as *mut i32);
    (*((*self_).1.as_ptr() as *mut i32)) = *((*other).1.as_ptr() as *mut i32);
    return LvalueRef::bind(self_);
}
pub unsafe fn pair_operator_Equal_8(
    self_: LvalueRef<Const<(LvalueRef<i32>, LvalueRef<i32>)>>,
    other: RvalueRef<(i32, i32)>,
) -> LvalueRef<Const<(LvalueRef<i32>, LvalueRef<i32>)>> {
    let self_ = self_.as_ptr() as *const (LvalueRef<i32>, LvalueRef<i32>);
    let other = other.as_ptr() as *mut (i32, i32);
    (*((*self_).0.as_ptr() as *mut i32)) = (*other).0;
    (*((*self_).1.as_ptr() as *mut i32)) = (*other).1;
    return LvalueRef::bind(self_);
}
pub unsafe fn pair_operator_Equal_10(
    self_: LvalueRef<Const<(Proxy, Proxy)>>,
    other: RvalueRef<(i32, i32)>,
) -> LvalueRef<Const<(Proxy, Proxy)>> {
    let self_ = self_.as_ptr() as *const (Proxy, Proxy);
    let other = other.as_ptr() as *mut (i32, i32);
    Proxy::operator_assign_1(LvalueRef::bind(&raw const (*self_).0), (*other).0);
    Proxy::operator_assign_1(LvalueRef::bind(&raw const (*self_).1), (*other).1);
    return LvalueRef::bind(self_);
}
pub unsafe fn pair_swap_11(
    self_: LvalueRef<Const<(LvalueRef<i32>, LvalueRef<i32>)>>,
    other: LvalueRef<Const<(LvalueRef<i32>, LvalueRef<i32>)>>,
) {
    let self_ = self_.as_ptr() as *const (LvalueRef<i32>, LvalueRef<i32>);
    let other = other.as_ptr() as *const (LvalueRef<i32>, LvalueRef<i32>);
    swap(
        ((*self_).0.as_ptr() as *mut i32).bind_lvalue(),
        ((*other).0.as_ptr() as *mut i32).bind_lvalue(),
    );
    swap(
        ((*self_).1.as_ptr() as *mut i32).bind_lvalue(),
        ((*other).1.as_ptr() as *mut i32).bind_lvalue(),
    );
}
impl CopyAssignable for std_tuple_int__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
