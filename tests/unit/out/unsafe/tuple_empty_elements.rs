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
pub struct std_allocator_arg_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {}
impl std___cpp2rust_tuple_elements_0__int__E__G_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<E>,
        rest_3: RvalueRef<G>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest_2 = (rest_2.as_ptr() as *mut E);
        let rest_3 = (rest_3.as_ptr() as *mut G);
        std___cpp2rust_tuple_elements_1__E__G_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest_2),
            RvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__E__G_ {
    pub __base: std___cpp2rust_tuple_elements_1__E__G_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__E__G_>
    for std___cpp2rust_tuple_elements_0__int__E__G_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__E__G_,
    ) -> *mut std___cpp2rust_tuple_elements_1__E__G_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__E__G_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__E__G_>
    for std___cpp2rust_tuple_elements_1__E__G_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__E__G_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__E__G_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__E__G_, __base)
            as *mut std___cpp2rust_tuple_elements_0__int__E__G_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__G_> for std___cpp2rust_tuple_elements_0__int__E__G_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__E__G_,
    ) -> *mut std___cpp2rust_tuple_elements_2__G_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2__G_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__E__G_> for std___cpp2rust_tuple_elements_2__G_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__G_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__E__G_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__E__G_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__E__G_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_0__int__E__G_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__E__G_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__E__G_> for std___cpp2rust_tuple_elements_3_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__E__G_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__E__G_,
            __base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__E__G_)
    }
}
impl std___cpp2rust_tuple_elements_0__int__E__G_ {}
impl std___cpp2rust_tuple_elements_1__E__G_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<E>,
        rest: RvalueRef<G>,
    ) {
        let first = (first.as_ptr() as *mut E);
        let rest = (rest.as_ptr() as *mut G);
        std___cpp2rust_tuple_elements_2__G_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__E__G_ {
    pub __base: std___cpp2rust_tuple_elements_2__G_,
    pub element: E,
}
impl Upcast<std___cpp2rust_tuple_elements_2__G_> for std___cpp2rust_tuple_elements_1__E__G_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__E__G_,
    ) -> *mut std___cpp2rust_tuple_elements_2__G_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2__G_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__E__G_> for std___cpp2rust_tuple_elements_2__G_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__G_,
    ) -> *mut std___cpp2rust_tuple_elements_1__E__G_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__E__G_, __base)
            as *mut std___cpp2rust_tuple_elements_1__E__G_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_1__E__G_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__E__G_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__E__G_> for std___cpp2rust_tuple_elements_3_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_1__E__G_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__E__G_, __base.__base)
            as *mut std___cpp2rust_tuple_elements_1__E__G_)
    }
}
impl std___cpp2rust_tuple_elements_1__E__G_ {}
impl std___cpp2rust_tuple_elements_2__G_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<G>,
    ) {
        let first = (first.as_ptr() as *mut G);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__G_ {
    pub __base: std___cpp2rust_tuple_elements_3_,
    pub element: G,
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__G_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__G_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__G_> for std___cpp2rust_tuple_elements_3_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_2__G_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_2__G_, __base)
            as *mut std___cpp2rust_tuple_elements_2__G_)
    }
}
impl std___cpp2rust_tuple_elements_2__G_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_3_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_3_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_3_ { __empty: 0 } }
    }
}
impl std___cpp2rust_tuple_elements_0__E__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<E>,
        rest: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut E);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__E__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: E,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__E__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__E__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__E__int_> for std___cpp2rust_tuple_elements_1__int_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__E__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__E__int_, __base)
            as *mut std___cpp2rust_tuple_elements_0__E__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__E__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__E__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__E__int_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__E__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__E__int_, __base.__base)
            as *mut std___cpp2rust_tuple_elements_0__E__int_)
    }
}
impl std___cpp2rust_tuple_elements_0__E__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__int_, __base)
            as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_2_ { __empty: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_0(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__E__G_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__E__G_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__E__G_>,
) -> LvalueRef<E> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__E__G_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__G_>,
) -> LvalueRef<G> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__G_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__E__int_>,
) -> LvalueRef<E> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__E__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
impl std_tuple_int__E__G_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<E>,
        values_2: RvalueRef<G>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut E);
        let values_2 = (values_2.as_ptr() as *mut G);
        std___cpp2rust_tuple_elements_0__int__E__G_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__E__G_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__E__G_,
}
impl std_tuple_E__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<E>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut E);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__E__int_::constructor_2_1(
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
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_E__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__E__int_,
}
pub unsafe fn get_5(t: LvalueRef<std_tuple_int__E__G_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__E__G_);
    return LvalueRef::bind(
        ((__cpp2rust_element_0(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_6(t: LvalueRef<std_tuple_E__int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_E__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_3(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_7(t: RvalueRef<std_tuple_int__E__G_>) -> RvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__E__G_);
    return RvalueRef::bind(
        ((__cpp2rust_element_0(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_8(t: RvalueRef<std_tuple_int__E__G_>) -> RvalueRef<E> {
    let t = (t.as_ptr() as *mut std_tuple_int__E__G_);
    return RvalueRef::bind(
        ((__cpp2rust_element_1(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut E),
    );
}
pub unsafe fn get_9(t: RvalueRef<std_tuple_int__E__G_>) -> RvalueRef<G> {
    let t = (t.as_ptr() as *mut std_tuple_int__E__G_);
    return RvalueRef::bind(
        ((__cpp2rust_element_2(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut G),
    );
}
pub unsafe fn get_10(t: LvalueRef<std_tuple_E__int_>) -> LvalueRef<E> {
    let t = (t.as_ptr() as *mut std_tuple_E__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_4(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut E),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct E {
    __empty: u8,
}
impl E {
    pub unsafe fn f(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const E);
        return 5;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct G {
    __empty: u8,
}
impl G {
    pub unsafe fn g(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const G);
        return 6;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(t, (std_tuple_int__E__G_), |t| {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: E = ZeroInitialization::zero_init());
        temporary!(__tmp_2: G = ZeroInitialization::zero_init());
        std_tuple_int__E__G_::constructor_3_1(
            t,
            RvalueRef::bind(temporary!(__tmp_0 = 3)),
            RvalueRef::bind(temporary!(__tmp_1 = <E>::default())),
            RvalueRef::bind(temporary!(__tmp_2 = <G>::default())),
        )
    });
    let mut __decomp_11: std_tuple_int__E__G_ = t;
    let a: *mut i32 = ((get_7(RvalueRef::bind(&mut __decomp_11))).as_ptr() as *mut i32);
    let b: *mut E = ((get_8(RvalueRef::bind(&mut __decomp_11))).as_ptr() as *mut E);
    let c: *mut G = ((get_9(RvalueRef::bind(&mut __decomp_11))).as_ptr() as *mut G);
    (*((get_5(LvalueRef::bind(&mut t))).as_ptr() as *mut i32)).postfix_inc();
    libc::printf(
        c"%d %d %d %d %zu\n".as_ptr() as *const libc::c_char,
        (*a),
        (E::f(LvalueRef::bind(&raw const (*b)))),
        (G::g(LvalueRef::bind(&raw const (*c)))),
        (*((get_5(LvalueRef::bind(&mut t))).as_ptr() as *mut i32)),
        (::std::mem::size_of::<std_unique_ptr_int__std_default_delete_int__>()),
    );
    object!(u, (std_tuple_E__int_), |u| {
        temporary!(__tmp_3: E = ZeroInitialization::zero_init());
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        std_tuple_E__int_::constructor_3_1(
            u,
            RvalueRef::bind(temporary!(__tmp_3 = <E>::default())),
            RvalueRef::bind(temporary!(__tmp_4 = 8)),
        )
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*((get_6(LvalueRef::bind(&mut u))).as_ptr() as *mut i32))
            + (E::f(LvalueRef::bind(
                &raw const (*((get_10(LvalueRef::bind(&mut u))).as_ptr() as *mut E)),
            )))),
    );
    return 0;
}
impl CopyAssignable for std_tuple_E__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_E__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_E__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_E__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__E__G_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__E__G_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__E__G_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__E__G_::move_assign is never defined")
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::destroy is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
