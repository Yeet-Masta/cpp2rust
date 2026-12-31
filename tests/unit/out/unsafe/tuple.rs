#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __invoke_0(
    f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return ({
            let _x: i32 = (*args_1);
            let _y: i32 = (*args_2);
            (*f).call(_x, _y)
        });
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_tuple_int__int__ {
    __empty: u8,
}
impl std_less_std_tuple_int__int__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_tuple_int__int_>>,
        b: LvalueRef<Const<std_tuple_int__int_>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_tuple_int__int__);
        let a = (a.as_ptr() as *const std_tuple_int__int_);
        let b = (b.as_ptr() as *const std_tuple_int__int_);
        return ({
            let _a: *const std_tuple_int__int_ = a;
            operator_lt_1(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: *const [libc::c_char; 4],
        rest_3: RvalueRef<f64>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest_3 = (rest_3.as_ptr() as *mut f64);
        std___cpp2rust_tuple_elements_1__std_basic_string_char___double_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            rest_2,
            RvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_ {
    pub __base: std___cpp2rust_tuple_elements_1__std_basic_string_char___double_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>
    for std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_,
    ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char___double_ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char___double_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>
    for std___cpp2rust_tuple_elements_1__std_basic_string_char___double_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char___double_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__double_>
    for std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_,
    ) -> *mut std___cpp2rust_tuple_elements_2__double_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2__double_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>
    for std___cpp2rust_tuple_elements_2__double_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__double_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_,
            __base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_)
    }
}
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_);
        std___cpp2rust_tuple_elements_1__std_basic_string_char___double_::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_1__std_basic_string_char___double_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: *const [libc::c_char; 4],
        rest: RvalueRef<f64>,
    ) {
        let rest = (rest.as_ptr() as *mut f64);
        std___cpp2rust_tuple_elements_2__double_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write({
            let mut __tmp_0 = { (*first).as_ptr() };
            std::slice::from_raw_parts(
                (__tmp_0),
                (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char___double_ {
    pub __base: std___cpp2rust_tuple_elements_2__double_,
    pub element: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_tuple_elements_2__double_>
    for std___cpp2rust_tuple_elements_1__std_basic_string_char___double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char___double_,
    ) -> *mut std___cpp2rust_tuple_elements_2__double_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2__double_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>
    for std___cpp2rust_tuple_elements_2__double_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__double_,
    ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char___double_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__std_basic_string_char___double_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char___double_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_1__std_basic_string_char___double_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char___double_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char___double_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__std_basic_string_char___double_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char___double_)
    }
}
impl std___cpp2rust_tuple_elements_1__std_basic_string_char___double_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char___double_);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write(std::mem::replace((&mut (*_a0).element), vec![0]));
    }
}
impl std___cpp2rust_tuple_elements_2__double_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<f64>,
    ) {
        let first = (first.as_ptr() as *mut f64);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__double_ {
    pub __base: std___cpp2rust_tuple_elements_3_,
    pub element: f64,
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__double_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__double_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__double_> for std___cpp2rust_tuple_elements_3_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_2__double_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_2__double_, __base)
            as *mut std___cpp2rust_tuple_elements_2__double_)
    }
}
impl std___cpp2rust_tuple_elements_2__double_ {}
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
impl std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<f64>,
        rest_3: RvalueRef<Vec<libc::c_char>>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest_2 = (rest_2.as_ptr() as *mut f64);
        let rest_3 = (rest_3.as_ptr() as *mut Vec<libc::c_char>);
        std___cpp2rust_tuple_elements_1__double__std_basic_string_char__::constructor_2_1(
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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__ {
    pub __base: std___cpp2rust_tuple_elements_1__double__std_basic_string_char__,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__,
    ) -> *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_1__double__std_basic_string_char__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__,
    ) -> *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__ {
        (base_ptr!(__p, __base.__base)
            as *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_2__std_basic_string_char__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__,
            __base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__)
    }
}
impl std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__);
        std___cpp2rust_tuple_elements_1__double__std_basic_string_char__::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_1__double__std_basic_string_char__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<f64>,
        rest: RvalueRef<Vec<libc::c_char>>,
    ) {
        let first = (first.as_ptr() as *mut f64);
        let rest = (rest.as_ptr() as *mut Vec<libc::c_char>);
        std___cpp2rust_tuple_elements_2__std_basic_string_char__::constructor_2_1(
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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_1__double__std_basic_string_char__ {
    pub __base: std___cpp2rust_tuple_elements_2__std_basic_string_char__,
    pub element: f64,
}
impl Upcast<std___cpp2rust_tuple_elements_2__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_1__double__std_basic_string_char__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__,
    ) -> *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_2__std_basic_string_char__
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__,
    ) -> *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__double__std_basic_string_char__,
            __base
        ) as *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_1__double__std_basic_string_char__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__double__std_basic_string_char__,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__)
    }
}
impl std___cpp2rust_tuple_elements_1__double__std_basic_string_char__ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__);
        std___cpp2rust_tuple_elements_2__std_basic_string_char__::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_2__std_basic_string_char__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<Vec<libc::c_char>>,
    ) {
        let first = (first.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_>::default());
        (&raw mut (*this).element).write(std::mem::replace((&mut (*first)), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_2__std_basic_string_char__ {
    pub __base: std___cpp2rust_tuple_elements_3_,
    pub element: Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_2__std_basic_string_char__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_2__std_basic_string_char__,
            __base
        ) as *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__)
    }
}
impl std___cpp2rust_tuple_elements_2__std_basic_string_char__ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_2__std_basic_string_char__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write(std::mem::replace((&mut (*_a0).element), vec![0]));
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: LvalueRef<i32 >, rest_2: LvalueRef<Vec<libc::c_char> >, rest_3: LvalueRef<Const<std___cpp2rust_ignore >>, ) { let first = (first.as_ptr() as *mut i32 ); let rest_2 = (rest_2.as_ptr() as *mut Vec<libc::c_char> ); let rest_3 = (rest_3.as_ptr() as *const std___cpp2rust_ignore ); std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::constructor_2_1(&raw mut (*this).__base, tag , LvalueRef::bind(rest_2 ), LvalueRef::bind(rest_3 )) ;
(&raw mut (*this).element).write(first ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ , pub element : *mut i32 , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_, __base) as *mut std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ ) -> *mut std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_, __base.__base) as *mut std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ ) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ ) -> *mut std___cpp2rust_tuple_elements_3_  { (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_3_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_3_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_3_ ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ ) } }
impl std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Vec<libc::c_char>>,
        rest: LvalueRef<Const<std___cpp2rust_ignore>>,
    ) {
        let first = (first.as_ptr() as *mut Vec<libc::c_char>);
        let rest = (rest.as_ptr() as *const std___cpp2rust_ignore);
        std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_::constructor_2_1(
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
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_
{
    pub __base: std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_,
    pub element: *mut Vec<libc::c_char>,
}
impl Upcast<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ ) -> *mut std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_, __base) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ ) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ ) -> *mut std___cpp2rust_tuple_elements_3_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_3_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_3_ ) -> *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_, __base.__base) as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ ) } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {}
impl std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_ignore>>,
    ) {
        let first = (first.as_ptr() as *const std___cpp2rust_ignore);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ {
    pub __base: std___cpp2rust_tuple_elements_3_,
    pub element: *const std___cpp2rust_ignore,
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_)
    }
}
impl std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ {}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut i32);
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
impl Upcast<std___cpp2rust_tuple_elements_1__int_ref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_1__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_)
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {}
impl std___cpp2rust_tuple_elements_1__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__int_ref_, __base)
            as *mut std___cpp2rust_tuple_elements_1__int_ref_)
    }
}
impl std___cpp2rust_tuple_elements_1__int_ref_ {}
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
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_::constructor_2_2(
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
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int__int_, __base)
            as *mut std___cpp2rust_tuple_elements_0__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__int_)
    }
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_2_2(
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
impl std___cpp2rust_tuple_elements_0__long_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
    ) {
        let first = (first.as_ptr() as *mut i64);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__long_ {
    pub __base: std___cpp2rust_tuple_elements_1_,
    pub element: i64,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__long_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__long_,
    ) -> *mut std___cpp2rust_tuple_elements_1_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__long_> for std___cpp2rust_tuple_elements_1_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1_,
    ) -> *mut std___cpp2rust_tuple_elements_0__long_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__long_, __base)
            as *mut std___cpp2rust_tuple_elements_0__long_)
    }
}
impl std___cpp2rust_tuple_elements_0__long_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_1_ { __empty: 0 } }
    }
}
impl std___cpp2rust_tuple_elements_0__int__int__long__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest_2: LvalueRef<i32>,
        rest_3: RvalueRef<i64>,
        rest_4: LvalueRef<i32>,
        rest_5: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest_2 = (rest_2.as_ptr() as *mut i32);
        let rest_3 = (rest_3.as_ptr() as *mut i64);
        let rest_4 = (rest_4.as_ptr() as *mut i32);
        let rest_5 = (rest_5.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int__long__int__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest_2),
            RvalueRef::bind(rest_3),
            LvalueRef::bind(rest_4),
            LvalueRef::bind(rest_5),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__int__long__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int__long__int__int_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int__long__int__int_>
    for std___cpp2rust_tuple_elements_0__int__int__long__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int__long__int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int__long__int__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>
    for std___cpp2rust_tuple_elements_1__int__long__int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__long__int__int_>
    for std___cpp2rust_tuple_elements_0__int__int__long__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long__int__int_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2__long__int__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>
    for std___cpp2rust_tuple_elements_2__long__int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3__int__int_>
    for std___cpp2rust_tuple_elements_0__int__int__long__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_3__int__int_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_3__int__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>
    for std___cpp2rust_tuple_elements_3__int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
            __base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_>
    for std___cpp2rust_tuple_elements_0__int__int__long__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_4__int_ {
        (base_ptr!(__p, __base.__base.__base.__base) as *mut std___cpp2rust_tuple_elements_4__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>
    for std___cpp2rust_tuple_elements_4__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_4__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
            __base.__base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_>
    for std___cpp2rust_tuple_elements_0__int__int__long__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_5_ {
        (base_ptr!(__p, __base.__base.__base.__base.__base)
            as *mut std___cpp2rust_tuple_elements_5_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>
    for std___cpp2rust_tuple_elements_5_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_5_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
            __base.__base.__base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int__int__long__int__int_)
    }
}
impl std___cpp2rust_tuple_elements_0__int__int__long__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int__long__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest_2: RvalueRef<i64>,
        rest_3: LvalueRef<i32>,
        rest_4: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest_2 = (rest_2.as_ptr() as *mut i64);
        let rest_3 = (rest_3.as_ptr() as *mut i32);
        let rest_4 = (rest_4.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_2__long__int__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest_2),
            LvalueRef::bind(rest_3),
            LvalueRef::bind(rest_4),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int__long__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_2__long__int__int_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2__long__int__int_>
    for std___cpp2rust_tuple_elements_1__int__long__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long__int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2__long__int__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__long__int__int_>
    for std___cpp2rust_tuple_elements_2__long__int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int__long__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int__long__int__int_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_1__int__long__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3__int__int_>
    for std___cpp2rust_tuple_elements_1__int__long__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_3__int__int_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3__int__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__long__int__int_>
    for std___cpp2rust_tuple_elements_3__int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int__long__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int__long__int__int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_1__int__long__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_>
    for std___cpp2rust_tuple_elements_1__int__long__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_4__int_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_4__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__long__int__int_>
    for std___cpp2rust_tuple_elements_4__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_4__int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int__long__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int__long__int__int_,
            __base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_1__int__long__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_>
    for std___cpp2rust_tuple_elements_1__int__long__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_5_ {
        (base_ptr!(__p, __base.__base.__base.__base) as *mut std___cpp2rust_tuple_elements_5_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__long__int__int_>
    for std___cpp2rust_tuple_elements_5_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_5_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int__long__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int__long__int__int_,
            __base.__base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_1__int__long__int__int_)
    }
}
impl std___cpp2rust_tuple_elements_1__int__long__int__int_ {}
impl std___cpp2rust_tuple_elements_2__long__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
        rest_2: LvalueRef<i32>,
        rest_3: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i64);
        let rest_2 = (rest_2.as_ptr() as *mut i32);
        let rest_3 = (rest_3.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_3__int__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest_2),
            LvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__long__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_3__int__int_,
    pub element: i64,
}
impl Upcast<std___cpp2rust_tuple_elements_3__int__int_>
    for std___cpp2rust_tuple_elements_2__long__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_3__int__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3__int__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long__int__int_>
    for std___cpp2rust_tuple_elements_3__int__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_2__long__int__int_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_2__long__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_>
    for std___cpp2rust_tuple_elements_2__long__int__int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_4__int_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_4__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long__int__int_>
    for std___cpp2rust_tuple_elements_4__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_4__int_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_2__long__int__int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_2__long__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_> for std___cpp2rust_tuple_elements_2__long__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_5_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_5_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long__int__int_>
    for std___cpp2rust_tuple_elements_5_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_5_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_2__long__int__int_,
            __base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_2__long__int__int_)
    }
}
impl std___cpp2rust_tuple_elements_2__long__int__int_ {}
impl std___cpp2rust_tuple_elements_3__int__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_4__int_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_3__int__int_ {
    pub __base: std___cpp2rust_tuple_elements_4__int_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_> for std___cpp2rust_tuple_elements_3__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_3__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_4__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_4__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_3__int__int_>
    for std___cpp2rust_tuple_elements_4__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_4__int_,
    ) -> *mut std___cpp2rust_tuple_elements_3__int__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_3__int__int_, __base)
            as *mut std___cpp2rust_tuple_elements_3__int__int_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_> for std___cpp2rust_tuple_elements_3__int__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_3__int__int_,
    ) -> *mut std___cpp2rust_tuple_elements_5_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_5_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_3__int__int_> for std___cpp2rust_tuple_elements_5_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_5_,
    ) -> *mut std___cpp2rust_tuple_elements_3__int__int_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_3__int__int_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_3__int__int_)
    }
}
impl std___cpp2rust_tuple_elements_3__int__int_ {}
impl std___cpp2rust_tuple_elements_4__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_5_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_4__int_ {
    pub __base: std___cpp2rust_tuple_elements_5_,
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_5_> for std___cpp2rust_tuple_elements_4__int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_4__int_,
    ) -> *mut std___cpp2rust_tuple_elements_5_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_5_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_4__int_> for std___cpp2rust_tuple_elements_5_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_5_,
    ) -> *mut std___cpp2rust_tuple_elements_4__int_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_4__int_, __base)
            as *mut std___cpp2rust_tuple_elements_4__int_)
    }
}
impl std___cpp2rust_tuple_elements_4__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_5_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_5_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_5_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_5_ { __empty: 0 } }
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest_2: LvalueRef<i32>,
        rest_3: RvalueRef<i64>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest_2 = (rest_2.as_ptr() as *mut i32);
        let rest_3 = (rest_3.as_ptr() as *mut i64);
        std___cpp2rust_tuple_elements_1__int_ref__long_refref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest_2),
            RvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_ref__long_refref_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__long_refref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long_refref_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2__long_refref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>
    for std___cpp2rust_tuple_elements_2__long_refref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_,
            __base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_)
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_);
        std___cpp2rust_tuple_elements_1__int_ref__long_refref_::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_1__int_ref__long_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: RvalueRef<i64>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut i64);
        std___cpp2rust_tuple_elements_2__long_refref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_1__int_ref__long_refref_ {
    pub __base: std___cpp2rust_tuple_elements_2__long_refref_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2__long_refref_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long_refref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2__long_refref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>
    for std___cpp2rust_tuple_elements_2__long_refref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int_ref__long_refref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>
    for std___cpp2rust_tuple_elements_3_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int_ref__long_refref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_)
    }
}
impl std___cpp2rust_tuple_elements_1__int_ref__long_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_);
        std___cpp2rust_tuple_elements_2__long_refref_::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_2__long_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
    ) {
        let first = (first.as_ptr() as *mut i64);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_3_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_2__long_refref_ {
    pub __base: std___cpp2rust_tuple_elements_3_,
    pub element: *mut i64,
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__long_refref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_3_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long_refref_> for std___cpp2rust_tuple_elements_3_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long_refref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_2__long_refref_, __base)
            as *mut std___cpp2rust_tuple_elements_2__long_refref_)
    }
}
impl std___cpp2rust_tuple_elements_2__long_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_2__long_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_2__long_refref_);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest_2: LvalueRef<i32>,
        rest_3: RvalueRef<i64>,
        rest_4: LvalueRef<i32>,
        rest_5: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest_2 = (rest_2.as_ptr() as *mut i32);
        let rest_3 = (rest_3.as_ptr() as *mut i64);
        let rest_4 = (rest_4.as_ptr() as *mut i32);
        let rest_5 = (rest_5.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest_2),
            RvalueRef::bind(rest_3),
            LvalueRef::bind(rest_4),
            LvalueRef::bind(rest_5),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
    {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_, __base) as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ )
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_ {
        (base_ptr!(__p, __base.__base)
            as *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
    {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_, __base.__base) as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ )
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_ {
        (base_ptr!(__p, __base.__base.__base)
            as *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_3__int_ref__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
    {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ )
    }
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_ref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_4__int_ref_ {
        (base_ptr!(__p, __base.__base.__base.__base)
            as *mut std___cpp2rust_tuple_elements_4__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_4__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_4__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
    {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_, __base.__base.__base.__base) as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ )
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_5_ {
        (base_ptr!(__p, __base.__base.__base.__base.__base)
            as *mut std___cpp2rust_tuple_elements_5_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_5_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_5_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
    {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_, __base.__base.__base.__base.__base) as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ )
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ );
        std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest_2: RvalueRef<i64>,
        rest_3: LvalueRef<i32>,
        rest_4: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest_2 = (rest_2.as_ptr() as *mut i64);
        let rest_3 = (rest_3.as_ptr() as *mut i32);
        let rest_4 = (rest_4.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest_2),
            LvalueRef::bind(rest_3),
            LvalueRef::bind(rest_4),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_ {
        (base_ptr!(__p, __base)
            as *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_3__int_ref__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_ref_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_4__int_ref_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_4__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_4__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_4__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_,
            __base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_5_ {
        (base_ptr!(__p, __base.__base.__base.__base) as *mut std___cpp2rust_tuple_elements_5_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_5_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_5_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_,
            __base.__base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_)
    }
}
impl std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_);
        std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
        rest_2: LvalueRef<i32>,
        rest_3: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i64);
        let rest_2 = (rest_2.as_ptr() as *mut i32);
        let rest_3 = (rest_3.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_3__int_ref__int_ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest_2),
            LvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
    pub element: *mut i64,
}
impl Upcast<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_3__int_ref__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_ref_>
    for std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_4__int_ref_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_4__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_4__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_4__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_>
    for std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_5_ {
        (base_ptr!(__p, __base.__base.__base) as *mut std___cpp2rust_tuple_elements_5_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_5_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_5_,
    ) -> *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
            __base.__base.__base
        ) as *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_)
    }
}
impl std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_3__int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_4__int_ref_::constructor_2_1(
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
pub struct std___cpp2rust_tuple_elements_3__int_ref__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_4__int_ref_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_ref_>
    for std___cpp2rust_tuple_elements_3__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_4__int_ref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_4__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_4__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_4__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_>
    for std___cpp2rust_tuple_elements_3__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_5_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_5_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_5_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_5_,
    ) -> *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_)
    }
}
impl std___cpp2rust_tuple_elements_3__int_ref__int_ref_ {}
impl std___cpp2rust_tuple_elements_4__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_5_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_4__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_5_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_5_> for std___cpp2rust_tuple_elements_4__int_ref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_4__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_5_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_5_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_4__int_ref_> for std___cpp2rust_tuple_elements_5_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_5_,
    ) -> *mut std___cpp2rust_tuple_elements_4__int_ref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_4__int_ref_, __base)
            as *mut std___cpp2rust_tuple_elements_4__int_ref_)
    }
}
impl std___cpp2rust_tuple_elements_4__int_ref_ {}
impl std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
        rest: RvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_::constructor_2_2(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).element,
            RvalueRef::bind(first),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: std_unique_ptr_int__std_default_delete_int__,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_>
    for std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_
    {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_, __base) as *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_ )
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_
    {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_, __base.__base) as *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_ )
    }
}
impl std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_ );
        (&raw mut (*this).__base).write((*_a0).__base);
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).element,
            RvalueRef::bind(&mut (*_a0).element),
        );
    }
}
impl std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<i32>>,
        rest: LvalueRef<Const<i32>>,
    ) {
        let first = (first.as_ptr() as *const i32);
        let rest = (rest.as_ptr() as *const i32);
        std___cpp2rust_tuple_elements_1__const_int_ref_::constructor_2_1(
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
pub struct std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__const_int_ref_,
    pub element: *const i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__const_int_ref_>
    for std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__const_int_ref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__const_int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_>
    for std___cpp2rust_tuple_elements_1__const_int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__const_int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_)
    }
}
impl std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_ {}
impl std___cpp2rust_tuple_elements_1__const_int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<i32>>,
    ) {
        let first = (first.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__const_int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: *const i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__const_int_ref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__const_int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__const_int_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__const_int_ref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__const_int_ref_, __base)
            as *mut std___cpp2rust_tuple_elements_1__const_int_ref_)
    }
}
impl std___cpp2rust_tuple_elements_1__const_int_ref_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1__2_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1__2__3__4_ {
    __empty: u8,
}
pub static mut value_2: libcc2rs::LazyStatic<usize> = libcc2rs::LazyStatic::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_int__int__ {
    __empty: u8,
}
pub static mut value_3: libcc2rs::LazyStatic<usize> = libcc2rs::LazyStatic::new(|| unsafe { 1 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_long__ {
    __empty: u8,
}
pub static mut value_4: libcc2rs::LazyStatic<usize> = libcc2rs::LazyStatic::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_const_int_ref__const_int_ref__ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>,
) -> LvalueRef<f64> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__std_basic_string_char__>,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_>,
) -> LvalueRef<Const<std___cpp2rust_ignore>> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__double_>,
) -> LvalueRef<f64> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__double_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ );
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char___double_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_12(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ );
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_13(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_14(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_15(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_16(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_17(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_18(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__long_>,
) -> LvalueRef<i64> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__long_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_19(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>,
) -> LvalueRef<i32> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_20(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>,
) -> LvalueRef<i32> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_21(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__long_refref_>,
) -> LvalueRef<i64> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__long_refref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_22(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
    >,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_23(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_24(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i64> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_25(
    elements: LvalueRef<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_26(
    elements: LvalueRef<std___cpp2rust_tuple_elements_4__int_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_4__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_27(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__long__int__int_>,
) -> LvalueRef<i64> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__long__int__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_28(
    elements: LvalueRef<std___cpp2rust_tuple_elements_4__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_4__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_29(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_,
    >,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_30(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__int_);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_31(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__int__int_);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_32(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr()
        as *const std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_33(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__const_int_ref_);
    return LvalueRef::bind((*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_tuple__ {
    __empty: u8,
}
impl std_tuple__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = (this.as_ptr() as *mut std_tuple__);
        let _a0 = (_a0.as_ptr() as *mut std_tuple__);
    }
}
impl Default for std_tuple__ {
    fn default() -> Self {
        unsafe { std_tuple__ { __empty: 0 } }
    }
}
impl std_tuple_int__std_basic_string_char___double_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: *const [libc::c_char; 4],
        values_2: RvalueRef<f64>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_2 = (values_2.as_ptr() as *mut f64);
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            values_1,
            RvalueRef::bind(values_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible)]
pub struct std_tuple_int__std_basic_string_char___double_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_,
}
impl std_tuple_int__std_basic_string_char___double_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_int__std_basic_string_char___double_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_int__std_basic_string_char___double_);
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
impl std_tuple_int__double__std_basic_string_char__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<f64>,
        values_2: RvalueRef<Vec<libc::c_char>>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut f64);
        let values_2 = (values_2.as_ptr() as *mut Vec<libc::c_char>);
        std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__::constructor_2_1(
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
#[derive(Clone, VaArg, CppRecord, Destructible)]
pub struct std_tuple_int__double__std_basic_string_char__ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__,
}
impl std_tuple_int__double__std_basic_string_char__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_int__double__std_basic_string_char__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
        std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
impl std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<Vec<libc::c_char>>,
        values_2: LvalueRef<Const<std___cpp2rust_ignore>>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut Vec<libc::c_char>);
        let values_2 = (values_2.as_ptr() as *const std___cpp2rust_ignore);
        std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , LvalueRef::bind(values_0 ), LvalueRef::bind(values_1 ), LvalueRef::bind(values_2 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { pub __elements : std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ , }
impl std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {
    pub unsafe fn operator_assign_20_int_class_std_basic_string_char__double(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__std_basic_string_char___double_>,
    ) -> LvalueRef<std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_>
    {
        let this = (this.as_ptr() as *mut std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ );
        let other = (other.as_ptr() as *mut std_tuple_int__std_basic_string_char___double_);
        std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::__assign_moved_29_int_class_std_basic_string_char__double_0_1_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1__2_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn __assign_moved_29_int_class_std_basic_string_char__double_0_1_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__std_basic_string_char___double_>,
        mut _a1: std___cpp2rust_indices_0__1__2_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ );
        let other = (other.as_ptr() as *mut std_tuple_int__std_basic_string_char___double_);
        {
            (*((__cpp2rust_element_12(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_13(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut i32));
            {
                match (
                    (((__cpp2rust_element_10(LvalueRef::bind(&mut (*this).__elements.__base)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>),
                    (((__cpp2rust_element_11(LvalueRef::bind(&mut (*other).__elements.__base)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>),
                ) {
                    (__tmp_1, __tmp_2) => {
                        (*__tmp_1) = std::mem::replace((&mut (*__tmp_2)), vec![0]);
                    }
                };
                std___cpp2rust_ignore::operator_assign_1_double(
                    LvalueRef::bind(
                        &raw const (*((__cpp2rust_element_8(LvalueRef::bind(
                            &mut (*this).__elements.__base.__base,
                        )))
                        .as_ptr()
                            as *const std___cpp2rust_ignore)),
                    ),
                    LvalueRef::bind(
                        ((__cpp2rust_element_9(LvalueRef::bind(
                            &mut (*other).__elements.__base.__base,
                        )))
                        .as_ptr() as *mut f64),
                    ),
                )
            }
        };
    }
}
impl std_tuple_int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut i32);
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
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ref__int_ref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
}
impl std_tuple_int_ref__int_ref_ {
    pub unsafe fn operator_assign_20_int_int(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__int_>,
    ) -> LvalueRef<std_tuple_int_ref__int_ref_> {
        let this = (this.as_ptr() as *mut std_tuple_int_ref__int_ref_);
        let other = (other.as_ptr() as *mut std_tuple_int__int_);
        std_tuple_int_ref__int_ref_::__assign_moved_29_int_int_0_1(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn __assign_moved_29_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_int_ref__int_ref_);
        let other = (other.as_ptr() as *mut std_tuple_int__int_);
        {
            (*((__cpp2rust_element_16(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_17(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut i32));
            (*((__cpp2rust_element_14(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_15(LvalueRef::bind(&mut (*other).__elements.__base)))
                    .as_ptr() as *mut i32))
        };
    }
}
impl std_tuple_int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
impl std_tuple_int__int_ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_2(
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
pub struct std_tuple_int__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
impl std_tuple_int__int_ {
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_tuple_int__int_>) {
        let this = (this.as_ptr() as *mut std_tuple_int__int_);
        let other = (other.as_ptr() as *mut std_tuple_int__int_);
        std_tuple_int__int_::__swap_30_0_1(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1_>::default(),
        );
    }
    unsafe fn __swap_30_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_int__int_);
        let other = (other.as_ptr() as *mut std_tuple_int__int_);
        {
            swap(
                ((__cpp2rust_element_17(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut i32)
                    .bind_lvalue(),
                ((__cpp2rust_element_17(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut i32)
                    .bind_lvalue(),
            );
            swap(
                ((__cpp2rust_element_15(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                    as *mut i32)
                    .bind_lvalue(),
                ((__cpp2rust_element_15(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
                    as *mut i32)
                    .bind_lvalue(),
            )
        };
    }
}
impl std_tuple_long_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<i64>) {
        let values = (values.as_ptr() as *mut i64);
        std___cpp2rust_tuple_elements_0__long_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_long_ {
    pub __elements: std___cpp2rust_tuple_elements_0__long_,
}
impl std_tuple_int__int__long__int__int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
        values_2: RvalueRef<i64>,
        values_3: LvalueRef<i32>,
        values_4: LvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut i32);
        let values_2 = (values_2.as_ptr() as *mut i64);
        let values_3 = (values_3.as_ptr() as *mut i32);
        let values_4 = (values_4.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__int__int__long__int__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
            LvalueRef::bind(values_3),
            LvalueRef::bind(values_4),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__int__long__int__int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
}
impl std_tuple_int_ref__int_ref__long_refref_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
        values_2: RvalueRef<i64>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut i32);
        let values_2 = (values_2.as_ptr() as *mut i64);
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ref__int_ref__long_refref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_,
}
impl std_tuple_int_ref__int_ref__long_refref_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_int_ref__int_ref__long_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref_);
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
impl std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
        values_2: RvalueRef<i64>,
        values_3: LvalueRef<i32>,
        values_4: LvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut i32);
        let values_2 = (values_2.as_ptr() as *mut i64);
        let values_3 = (values_3.as_ptr() as *mut i32);
        let values_4 = (values_4.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , LvalueRef::bind(values_0 ), LvalueRef::bind(values_1 ), RvalueRef::bind(values_2 ), LvalueRef::bind(values_3 ), LvalueRef::bind(values_4 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ {
    pub __elements:
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
}
impl std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
}
impl std_tuple_std_unique_ptr_int__std_default_delete_int____int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values_0 ), RvalueRef::bind(values_1 )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_tuple_std_unique_ptr_int__std_default_delete_int____int_ {
    pub __elements:
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_,
}
impl std_tuple_std_unique_ptr_int__std_default_delete_int____int_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int____int_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std_tuple_std_unique_ptr_int__std_default_delete_int____int_);
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_::constructor_7(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
    }
}
impl std_tuple_const_int_ref__const_int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<Const<i32>>,
        values_1: LvalueRef<Const<i32>>,
    ) {
        let values_0 = (values_0.as_ptr() as *const i32);
        let values_1 = (values_1.as_ptr() as *const i32);
        std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_::constructor_2_1(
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
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_const_int_ref__const_int_ref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_,
}
pub unsafe fn get_34(
    t: LvalueRef<std_tuple_int__double__std_basic_string_char__>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
    return LvalueRef::bind(
        ((__cpp2rust_element_5(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_35(
    t: LvalueRef<std_tuple_int__double__std_basic_string_char__>,
) -> LvalueRef<f64> {
    let t = (t.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
    return LvalueRef::bind(
        ((__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut f64),
    );
}
pub unsafe fn get_36(
    t: LvalueRef<std_tuple_int__double__std_basic_string_char__>,
) -> LvalueRef<Vec<libc::c_char>> {
    let t = (t.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
    return LvalueRef::bind(
        ((__cpp2rust_element_7(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut Vec<libc::c_char>),
    );
}
pub unsafe fn get_37(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_17(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_38(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_15(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_39(t: LvalueRef<std_tuple_int_ref__int_ref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_16(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_40(t: LvalueRef<std_tuple_int_ref__int_ref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_14(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_41(t: LvalueRef<std_tuple_int_ref__int_ref__long_refref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_19(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_42(t: LvalueRef<std_tuple_int_ref__int_ref__long_refref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_20(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_43(t: LvalueRef<std_tuple_int_ref__int_ref__long_refref_>) -> LvalueRef<i64> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_21(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut i64),
    );
}
pub unsafe fn get_44(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_22(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_45(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_23(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_46(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i64> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_24(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut i64),
    );
}
pub unsafe fn get_47(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_25(LvalueRef::bind(&mut (*t).__elements.__base.__base.__base)))
            .as_ptr() as *mut i32),
    );
}
pub unsafe fn get_48(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_26(LvalueRef::bind(
            &mut (*t).__elements.__base.__base.__base.__base,
        )))
        .as_ptr() as *mut i32),
    );
}
pub unsafe fn get_49(t: LvalueRef<std_tuple_int__int__long__int__int_>) -> LvalueRef<i64> {
    let t = (t.as_ptr() as *mut std_tuple_int__int__long__int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_27(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut i64),
    );
}
pub unsafe fn get_50(t: LvalueRef<std_tuple_int__int__long__int__int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int__long__int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_28(LvalueRef::bind(
            &mut (*t).__elements.__base.__base.__base.__base,
        )))
        .as_ptr() as *mut i32),
    );
}
pub unsafe fn get_51(
    t: LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int____int_>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let t = (t.as_ptr() as *mut std_tuple_std_unique_ptr_int__std_default_delete_int____int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_29(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std_unique_ptr_int__std_default_delete_int__),
    );
}
pub unsafe fn get_52(t: LvalueRef<Const<std_tuple_int__int_>>) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_31(LvalueRef::bind(&(*t).__elements))).as_ptr() as *const i32),
    );
}
pub unsafe fn get_53(t: LvalueRef<Const<std_tuple_int__int_>>) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_30(LvalueRef::bind(&(*t).__elements.__base))).as_ptr() as *const i32),
    );
}
pub unsafe fn get_54(
    t: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_32(LvalueRef::bind(&(*t).__elements))).as_ptr() as *const i32),
    );
}
pub unsafe fn get_55(
    t: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_33(LvalueRef::bind(&(*t).__elements.__base))).as_ptr() as *const i32),
    );
}
pub unsafe fn get_56(
    t: RvalueRef<std_tuple_int__double__std_basic_string_char__>,
) -> RvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
    return RvalueRef::bind(
        ((__cpp2rust_element_5(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_57(
    t: RvalueRef<std_tuple_int__double__std_basic_string_char__>,
) -> RvalueRef<f64> {
    let t = (t.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
    return RvalueRef::bind(
        ((__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut f64),
    );
}
pub unsafe fn get_58(
    t: RvalueRef<std_tuple_int__double__std_basic_string_char__>,
) -> RvalueRef<Vec<libc::c_char>> {
    let t = (t.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
    return RvalueRef::bind(
        ((__cpp2rust_element_7(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut Vec<libc::c_char>),
    );
}
pub unsafe fn get_59(t: RvalueRef<std_tuple_long_>) -> RvalueRef<i64> {
    let t = (t.as_ptr() as *mut std_tuple_long_);
    return RvalueRef::bind(
        ((__cpp2rust_element_18(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i64),
    );
}
pub unsafe fn get_60(
    t: LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int____int_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_std_unique_ptr_int__std_default_delete_int____int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_15(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_ignore {
    __empty: u8,
}
impl std___cpp2rust_ignore {
    pub unsafe fn operator_assign_1_double(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<f64>>,
    ) -> LvalueRef<Const<std___cpp2rust_ignore>> {
        let this = (this.as_ptr() as *const std___cpp2rust_ignore);
        let _a0 = (_a0.as_ptr() as *const f64);
        return LvalueRef::bind(&(*this));
    }
}
pub static mut ignore_61: libcc2rs::LazyStatic<std___cpp2rust_ignore> =
    libcc2rs::LazyStatic::new(|| unsafe { <std___cpp2rust_ignore>::default() });
pub unsafe fn make_tuple_62(
    __return: *mut std_tuple_int__double__std_basic_string_char__,
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<f64>,
    values_2: RvalueRef<Vec<libc::c_char>>,
) {
    let values_0 = (values_0.as_ptr() as *mut i32);
    let values_1 = (values_1.as_ptr() as *mut f64);
    let values_2 = (values_2.as_ptr() as *mut Vec<libc::c_char>);
    std_tuple_int__double__std_basic_string_char__::constructor_3_1(
        __return,
        RvalueRef::bind(values_0),
        RvalueRef::bind(values_1),
        RvalueRef::bind(values_2),
    );
    return;
}
pub unsafe fn make_tuple_63(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<i32>,
) -> std_tuple_int__int_ {
    let values_0 = (values_0.as_ptr() as *mut i32);
    let values_1 = (values_1.as_ptr() as *mut i32);
    return {
        let mut __v: std_tuple_int__int_ = ZeroInitialization::zero_init();
        std_tuple_int__int_::constructor_3_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn make_tuple_64(values: RvalueRef<i64>) -> std_tuple_long_ {
    let values = (values.as_ptr() as *mut i64);
    return {
        let mut __v: std_tuple_long_ = ZeroInitialization::zero_init();
        std_tuple_long_::constructor_3_1(&raw mut __v, RvalueRef::bind(values));
        __v
    };
}
pub unsafe fn make_tuple_65(
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<i32>,
) -> std_tuple_int__int_ {
    let values_0 = (values_0.as_ptr() as *mut i32);
    let values_1 = (values_1.as_ptr() as *mut i32);
    return {
        let mut __v: std_tuple_int__int_ = ZeroInitialization::zero_init();
        std_tuple_int__int_::constructor_3_2(
            &raw mut __v,
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn forward_as_tuple_66(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<i32>,
) -> std_tuple_int_ref__int_ref_ {
    let values_0 = (values_0.as_ptr() as *mut i32);
    let values_1 = (values_1.as_ptr() as *mut i32);
    return {
        let mut __v: std_tuple_int_ref__int_ref_ = ZeroInitialization::zero_init();
        std_tuple_int_ref__int_ref_::constructor_2_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn forward_as_tuple_67(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<i32>,
    values_2: RvalueRef<i64>,
) -> std_tuple_int_ref__int_ref__long_refref_ {
    let values_0 = (values_0.as_ptr() as *mut i32);
    let values_1 = (values_1.as_ptr() as *mut i32);
    let values_2 = (values_2.as_ptr() as *mut i64);
    return {
        let mut __v: std_tuple_int_ref__int_ref__long_refref_ = ZeroInitialization::zero_init();
        std_tuple_int_ref__int_ref__long_refref_::constructor_3_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
        );
        __v
    };
}
pub unsafe fn forward_as_tuple_68(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<i32>,
    values_2: RvalueRef<i64>,
    values_3: LvalueRef<i32>,
    values_4: LvalueRef<i32>,
) -> std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ {
    let values_0 = (values_0.as_ptr() as *mut i32);
    let values_1 = (values_1.as_ptr() as *mut i32);
    let values_2 = (values_2.as_ptr() as *mut i64);
    let values_3 = (values_3.as_ptr() as *mut i32);
    let values_4 = (values_4.as_ptr() as *mut i32);
    return {
        let mut __v: std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ =
            ZeroInitialization::zero_init();
        std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_::constructor_3_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
            RvalueRef::bind(values_2),
            LvalueRef::bind(values_3),
            LvalueRef::bind(values_4),
        );
        __v
    };
}
pub unsafe fn tie_69(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<Vec<libc::c_char>>,
    values_2: LvalueRef<Const<std___cpp2rust_ignore>>,
) -> std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {
    let values_0 = (values_0.as_ptr() as *mut i32);
    let values_1 = (values_1.as_ptr() as *mut Vec<libc::c_char>);
    let values_2 = (values_2.as_ptr() as *const std___cpp2rust_ignore);
    return {
        let mut __v: std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_  = ZeroInitialization::zero_init();
        std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::constructor_2_1(&raw mut __v, LvalueRef::bind(values_0 ), LvalueRef::bind(values_1 ), LvalueRef::bind(values_2 )) ;
        __v
    };
}
pub unsafe fn tie_70(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<i32>,
) -> std_tuple_int_ref__int_ref_ {
    let values_0 = (values_0.as_ptr() as *mut i32);
    let values_1 = (values_1.as_ptr() as *mut i32);
    return {
        let mut __v: std_tuple_int_ref__int_ref_ = ZeroInitialization::zero_init();
        std_tuple_int_ref__int_ref_::constructor_2_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn tie_71(
    values_0: LvalueRef<Const<i32>>,
    values_1: LvalueRef<Const<i32>>,
) -> std_tuple_const_int_ref__const_int_ref_ {
    let values_0 = (values_0.as_ptr() as *const i32);
    let values_1 = (values_1.as_ptr() as *const i32);
    return {
        let mut __v: std_tuple_const_int_ref__const_int_ref_ = ZeroInitialization::zero_init();
        std_tuple_const_int_ref__const_int_ref_::constructor_2_1(
            &raw mut __v,
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_cat_72(
    done: RvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
    mut _a1: std___cpp2rust_indices_0__1__2__3__4_,
) -> std_tuple_int__int__long__int__int_ {
    let done = (done.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
    return {
        let mut __v: std_tuple_int__int__long__int__int_ = ZeroInitialization::zero_init();
        std_tuple_int__int__long__int__int_::constructor_3_1(
            &raw mut __v,
            LvalueRef::bind(((get_44(LvalueRef::bind(done))).as_ptr() as *mut i32)),
            LvalueRef::bind(((get_45(LvalueRef::bind(done))).as_ptr() as *mut i32)),
            RvalueRef::bind(((get_46(LvalueRef::bind(done))).as_ptr() as *mut i64)),
            LvalueRef::bind(((get_47(LvalueRef::bind(done))).as_ptr() as *mut i32)),
            LvalueRef::bind(((get_48(LvalueRef::bind(done))).as_ptr() as *mut i32)),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_cat_73(
    done: RvalueRef<std_tuple__>,
    mut is: std___cpp2rust_indices__,
    next: LvalueRef<std_tuple_int__int_>,
    rest_3: RvalueRef<std_tuple_long_>,
    rest_4: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = (done.as_ptr() as *mut std_tuple__);
    let next = (next.as_ptr() as *mut std_tuple_int__int_);
    let rest_3 = (rest_3.as_ptr() as *mut std_tuple_long_);
    let rest_4 = (rest_4.as_ptr() as *mut std_tuple_int__int_);
    return ({
        let _next: *mut std_tuple_int__int_ = next;
        let _rest_5: *mut std_tuple_int__int_ = rest_4;
        __cpp2rust_cat_next_74(
            RvalueRef::bind(done),
            is,
            <std___cpp2rust_indices_0__1_>::default(),
            LvalueRef::bind(_next),
            RvalueRef::bind(rest_3),
            LvalueRef::bind(_rest_5),
        )
    });
}
pub unsafe fn __cpp2rust_cat_75(
    done: RvalueRef<std_tuple_int_ref__int_ref_>,
    mut is: std___cpp2rust_indices_0__1_,
    next: RvalueRef<std_tuple_long_>,
    rest: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = (done.as_ptr() as *mut std_tuple_int_ref__int_ref_);
    let next = (next.as_ptr() as *mut std_tuple_long_);
    let rest = (rest.as_ptr() as *mut std_tuple_int__int_);
    return __cpp2rust_cat_next_76(
        RvalueRef::bind(done),
        is,
        <std___cpp2rust_indices_0_>::default(),
        RvalueRef::bind(next),
        LvalueRef::bind(rest),
    );
}
pub unsafe fn __cpp2rust_cat_77(
    done: RvalueRef<std_tuple_int_ref__int_ref__long_refref_>,
    mut is: std___cpp2rust_indices_0__1__2_,
    next: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = (done.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref_);
    let next = (next.as_ptr() as *mut std_tuple_int__int_);
    return __cpp2rust_cat_next_78(
        RvalueRef::bind(done),
        is,
        <std___cpp2rust_indices_0__1_>::default(),
        LvalueRef::bind(next),
    );
}
pub unsafe fn __cpp2rust_cat_next_74(
    done: RvalueRef<std_tuple__>,
    mut _a1: std___cpp2rust_indices__,
    mut _a2: std___cpp2rust_indices_0__1_,
    next: LvalueRef<std_tuple_int__int_>,
    rest_4: RvalueRef<std_tuple_long_>,
    rest_5: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = (done.as_ptr() as *mut std_tuple__);
    let next = (next.as_ptr() as *mut std_tuple_int__int_);
    let rest_4 = (rest_4.as_ptr() as *mut std_tuple_long_);
    let rest_5 = (rest_5.as_ptr() as *mut std_tuple_int__int_);
    return {
        temporary!(__tmp_3: std_tuple_int_ref__int_ref_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_3 = ({
                    let _values_0: *mut i32 =
                        ((get_37(LvalueRef::bind(next))).as_ptr() as *mut i32);
                    let _values_1: *mut i32 =
                        ((get_38(LvalueRef::bind(next))).as_ptr() as *mut i32);
                    forward_as_tuple_66(LvalueRef::bind(_values_0), LvalueRef::bind(_values_1))
                })
            );
            let _rest: *mut std_tuple_int__int_ = rest_5;
            __cpp2rust_cat_75(
                RvalueRef::bind(&mut __tmp_3),
                <std___cpp2rust_indices_0__1_>::default(),
                RvalueRef::bind(rest_4),
                LvalueRef::bind(_rest),
            )
        })
    };
}
pub unsafe fn __cpp2rust_cat_next_76(
    done: RvalueRef<std_tuple_int_ref__int_ref_>,
    mut _a1: std___cpp2rust_indices_0__1_,
    mut _a2: std___cpp2rust_indices_0_,
    next: RvalueRef<std_tuple_long_>,
    rest: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = (done.as_ptr() as *mut std_tuple_int_ref__int_ref_);
    let next = (next.as_ptr() as *mut std_tuple_long_);
    let rest = (rest.as_ptr() as *mut std_tuple_int__int_);
    return {
        temporary!(__tmp_4: std_tuple_int_ref__int_ref__long_refref_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_4 = ({
                    let _values_0: *mut i32 =
                        ((get_39(LvalueRef::bind(done))).as_ptr() as *mut i32);
                    let _values_1: *mut i32 =
                        ((get_40(LvalueRef::bind(done))).as_ptr() as *mut i32);
                    forward_as_tuple_67(
                        LvalueRef::bind(_values_0),
                        LvalueRef::bind(_values_1),
                        RvalueRef::bind(((get_59(RvalueRef::bind(next))).as_ptr() as *mut i64)),
                    )
                })
            );
            __cpp2rust_cat_77(
                RvalueRef::bind(&mut __tmp_4),
                <std___cpp2rust_indices_0__1__2_>::default(),
                LvalueRef::bind(rest),
            )
        })
    };
}
pub unsafe fn __cpp2rust_cat_next_78(
    done: RvalueRef<std_tuple_int_ref__int_ref__long_refref_>,
    mut _a1: std___cpp2rust_indices_0__1__2_,
    mut _a2: std___cpp2rust_indices_0__1_,
    next: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = (done.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref_);
    let next = (next.as_ptr() as *mut std_tuple_int__int_);
    return {
        temporary!(__tmp_5: std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_5 = ({
                    let _values_0: *mut i32 =
                        ((get_41(LvalueRef::bind(done))).as_ptr() as *mut i32);
                    let _values_1: *mut i32 =
                        ((get_42(LvalueRef::bind(done))).as_ptr() as *mut i32);
                    let _values_2: *mut i64 =
                        ((get_43(LvalueRef::bind(done))).as_ptr() as *mut i64);
                    let _values_3: *mut i32 =
                        ((get_37(LvalueRef::bind(next))).as_ptr() as *mut i32);
                    let _values_4: *mut i32 =
                        ((get_38(LvalueRef::bind(next))).as_ptr() as *mut i32);
                    forward_as_tuple_68(
                        LvalueRef::bind(_values_0),
                        LvalueRef::bind(_values_1),
                        RvalueRef::bind(_values_2),
                        LvalueRef::bind(_values_3),
                        LvalueRef::bind(_values_4),
                    )
                })
            );
            __cpp2rust_cat_72(
                RvalueRef::bind(&mut __tmp_5),
                <std___cpp2rust_indices_0__1__2__3__4_>::default(),
            )
        })
    };
}
pub unsafe fn tuple_cat_79(
    tuples_0: LvalueRef<std_tuple_int__int_>,
    tuples_1: RvalueRef<std_tuple_long_>,
    tuples_2: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let tuples_0 = (tuples_0.as_ptr() as *mut std_tuple_int__int_);
    let tuples_1 = (tuples_1.as_ptr() as *mut std_tuple_long_);
    let tuples_2 = (tuples_2.as_ptr() as *mut std_tuple_int__int_);
    return {
        temporary!(__tmp_6: std_tuple__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_6 = <std_tuple__>::default());
            let _next: *mut std_tuple_int__int_ = tuples_0;
            let _rest_4: *mut std_tuple_int__int_ = tuples_2;
            __cpp2rust_cat_73(
                RvalueRef::bind(&mut __tmp_6),
                <std___cpp2rust_indices__>::default(),
                LvalueRef::bind(_next),
                RvalueRef::bind(tuples_1),
                LvalueRef::bind(_rest_4),
            )
        })
    };
}
pub unsafe fn __cpp2rust_apply_80(
    f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    t: LvalueRef<std_tuple_int__int_>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>);
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return ({
        let _args_1: *mut i32 = ((get_37(LvalueRef::bind(t))).as_ptr() as *mut i32);
        let _args_2: *mut i32 = ((get_38(LvalueRef::bind(t))).as_ptr() as *mut i32);
        __invoke_0(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn apply_81(
    f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    t: LvalueRef<std_tuple_int__int_>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>);
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return __cpp2rust_apply_80(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn __cpp2rust_make_from_tuple_82(
    t: LvalueRef<std_tuple_int__int_>,
    mut _a1: std___cpp2rust_indices_0__1_,
) -> Pt {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return {
        let mut __v: Pt = ZeroInitialization::zero_init();
        Pt::constructor_1(
            &raw mut __v,
            (*((get_37(LvalueRef::bind(t))).as_ptr() as *mut i32)),
            (*((get_38(LvalueRef::bind(t))).as_ptr() as *mut i32)),
        );
        __v
    };
}
pub unsafe fn make_from_tuple_83(t: LvalueRef<std_tuple_int__int_>) -> Pt {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return __cpp2rust_make_from_tuple_82(
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn __cpp2rust_tuple_equal_84(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    {
        return ((*((get_52(LvalueRef::bind(a))).as_ptr() as *const i32))
            == (*((get_52(LvalueRef::bind(b))).as_ptr() as *const i32)))
            && (__cpp2rust_tuple_equal_85(LvalueRef::bind(a), LvalueRef::bind(b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_equal_85(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    {
        return ((*((get_53(LvalueRef::bind(a))).as_ptr() as *const i32))
            == (*((get_53(LvalueRef::bind(b))).as_ptr() as *const i32)))
            && (__cpp2rust_tuple_equal_86(LvalueRef::bind(a), LvalueRef::bind(b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_equal_86(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_87(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    {
        return ((*((get_52(LvalueRef::bind(a))).as_ptr() as *const i32))
            < (*((get_52(LvalueRef::bind(b))).as_ptr() as *const i32)))
            || ((!((*((get_52(LvalueRef::bind(b))).as_ptr() as *const i32))
                < (*((get_52(LvalueRef::bind(a))).as_ptr() as *const i32))))
                && (__cpp2rust_tuple_less_88(LvalueRef::bind(a), LvalueRef::bind(b))));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_88(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    {
        return ((*((get_53(LvalueRef::bind(a))).as_ptr() as *const i32))
            < (*((get_53(LvalueRef::bind(b))).as_ptr() as *const i32)))
            || ((!((*((get_53(LvalueRef::bind(b))).as_ptr() as *const i32))
                < (*((get_53(LvalueRef::bind(a))).as_ptr() as *const i32))))
                && (__cpp2rust_tuple_less_89(LvalueRef::bind(a), LvalueRef::bind(b))));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_89(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_90(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    let b = (b.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    {
        return ((*((get_54(LvalueRef::bind(a))).as_ptr() as *const i32))
            < (*((get_54(LvalueRef::bind(b))).as_ptr() as *const i32)))
            || ((!((*((get_54(LvalueRef::bind(b))).as_ptr() as *const i32))
                < (*((get_54(LvalueRef::bind(a))).as_ptr() as *const i32))))
                && (__cpp2rust_tuple_less_91(LvalueRef::bind(a), LvalueRef::bind(b))));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_91(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    let b = (b.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    {
        return ((*((get_55(LvalueRef::bind(a))).as_ptr() as *const i32))
            < (*((get_55(LvalueRef::bind(b))).as_ptr() as *const i32)))
            || ((!((*((get_55(LvalueRef::bind(b))).as_ptr() as *const i32))
                < (*((get_55(LvalueRef::bind(a))).as_ptr() as *const i32))))
                && (__cpp2rust_tuple_less_92(LvalueRef::bind(a), LvalueRef::bind(b))));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_92(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    let b = (b.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_eq_93(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    return __cpp2rust_tuple_equal_84(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn operator_ne_94(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    return !({
        let _a: *const std_tuple_int__int_ = a;
        operator_eq_93(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
pub unsafe fn operator_lt_1(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    return __cpp2rust_tuple_less_87(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn operator_lt_95(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    let b = (b.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    return __cpp2rust_tuple_less_90(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn swap_96(a: LvalueRef<std_tuple_int__int_>, b: LvalueRef<std_tuple_int__int_>) {
    let a = (a.as_ptr() as *mut std_tuple_int__int_);
    let b = (b.as_ptr() as *mut std_tuple_int__int_);
    std_tuple_int__int_::swap(LvalueRef::bind(&raw mut (*a)), LvalueRef::bind(b));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false__ { type DifferenceType = isize ; type ValueType = (std_tuple_int__int_, i32) ; type Pointer = *mut (std_tuple_int__int_, i32) ; type Reference = LvalueRef<(std_tuple_int__int_, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true__ { type DifferenceType = isize ; type ValueType = (std_tuple_int__int_, i32) ; type Pointer = *const (std_tuple_int__int_, i32) ; type Reference = LvalueRef<Const<(std_tuple_int__int_, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
pub unsafe fn __cpp2rust_new_node_97(
    allocator: LvalueRef<Const<CxxAllocator<(std_tuple_int__int_, i32)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<std_tuple_int__int_>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_tuple_int__int_, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut std_tuple_int__int_);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>::zero_init(
                    ),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__::constructor_2_1(
                __p,
                (*args_1),
                RvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_98(
    allocator: LvalueRef<Const<CxxAllocator<(std_tuple_int__int_, i32)>>>,
    args: LvalueRef<Const<(std_tuple_int__int_, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_tuple_int__int_, i32)>);
    let args = (args.as_ptr() as *const (std_tuple_int__int_, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>::zero_init(
                    ),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_99(
    allocator: LvalueRef<Const<CxxAllocator<(std_tuple_int__int_, i32)>>>,
    args: RvalueRef<(std_tuple_int__int_, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_tuple_int__int_, i32)>);
    let args = (args.as_ptr() as *mut (std_tuple_int__int_, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ =
                Box::leak(Box::new(
                    <std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>::zero_init(
                    ),
                ));
            std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_100(
    allocator: LvalueRef<Const<CxxAllocator<(std_tuple_int__int_, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_tuple_int__int_, i32)>);
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_101(
    __return: *mut CxxAllocator<(std_tuple_int__int_, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(std_tuple_int__int_, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_tuple_int__int_, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_102(
    a: LvalueRef<Const<CxxAllocator<(std_tuple_int__int_, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_tuple_int__int_, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(std_tuple_int__int_, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(std_tuple_int__int_, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_103(
    a: LvalueRef<Const<CxxAllocator<(std_tuple_int__int_, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(std_tuple_int__int_, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(std_tuple_int__int_, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(std_tuple_int__int_, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_104(
    allocator: LvalueRef<CxxAllocator<(std_tuple_int__int_, i32)>>,
    other: LvalueRef<CxxAllocator<(std_tuple_int__int_, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(std_tuple_int__int_, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(std_tuple_int__int_, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_105(
    allocator: LvalueRef<CxxAllocator<(std_tuple_int__int_, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(std_tuple_int__int_, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(std_tuple_int__int_, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(std_tuple_int__int_, i32)>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_tuple_int__int___int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_tuple_int__int___int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(std_tuple_int__int_, i32)>>,
    ) -> LvalueRef<Const<std_tuple_int__int_>> {
        let value = (value.as_ptr() as *const (std_tuple_int__int_, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__,
    pub __allocator_: *mut CxxAllocator<(std_tuple_int__int_, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_tuple_int__int_, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(std_tuple_int__int_, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__  = ( * this ) . __node_ ; __cpp2rust_delete_100 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<(std_tuple_int__int_, i32)>>,
    ) {
        let args = (args.as_ptr() as *const (std_tuple_int__int_, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(std_tuple_int__int_, i32)>) {
        let args = (args.as_ptr() as *mut (std_tuple_int__int_, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<std_tuple_int__int_>,
    ) {
        let key = (key.as_ptr() as *mut std_tuple_int__int_);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
            (&raw mut (*&raw mut (*this).value).1).write(0_i32);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (std_tuple_int__int_, i32),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__)
    }
}
pub unsafe fn __cpp2rust_tree_next_106(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).right)) {
        link = parent;
        parent = (*parent).parent;
    }
    return if (((*link).right) != (parent)) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_107(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).left)) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_108(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if ((parent) == (header)) {
        (*header).parent = to;
    } else if ((from) == ((*parent).left)) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_109(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_108(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_110(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_108(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_111(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if ((parent) == (header)) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if ((parent) == ((*header).left)) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if ((parent) == ((*header).right)) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = ((parent) == ((*grandparent).left));
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if ((link) == ((*parent).right)) {
                __cpp2rust_tree_rotate_left_109(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_110(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_110(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_109(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(std_tuple_int__int_, i32)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ );
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (std_tuple_int__int_, i32) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__))
            .value as *mut (std_tuple_int__int_, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>
    {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_);
        (*this).__link_ = __cpp2rust_tree_next_106((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ =
            (*this);
        (*this).__link_ = __cpp2rust_tree_next_106((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_
{
    type DifferenceType = isize;
    type ValueType = (std_tuple_int__int_, i32);
    type Pointer = *mut (std_tuple_int__int_, i32);
    type Reference = LvalueRef<(std_tuple_int__int_, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>,
        >,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_
{
    type DifferenceType = isize;
    type ValueType = (std_tuple_int__int_, i32);
    type Pointer = *const (std_tuple_int__int_, i32);
    type Reference = LvalueRef<Const<(std_tuple_int__int_, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_112(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_tuple_int__int__,
    allocator_: CxxAllocator<(std_tuple_int__int_, i32)>,
}
impl std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_tuple_int__int__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_101 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_tuple_int__int_ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); let key = (key.as_ptr() as *const std_tuple_int__int_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__lower_bound_79_class_std_tuple_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); __cpp2rust_delete_100 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); if ( { let _a: *const CxxAllocator<(std_tuple_int__int_, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_tuple_int__int_, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_102 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ = std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_  = & position ; temporary!(__tmp_7 = std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_112 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_7 ) , ) } ) } { 'for_body: { { temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_8 = std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__  = std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__new_75_struct_std_pair_const_class_std_tuple_int__int___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_tuple_int__int_, i32) ) ) ) , ) ; std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_tuple_int__int_ >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_tuple_int__int___int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ ) ) . value ) , ) ).as_ptr() as *const std_tuple_int__int_ ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_tuple_int__int_ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); let key = (key.as_ptr() as *const std_tuple_int__int_ ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_tuple_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_tuple_int__int_ ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_107 ( parent , ) ;
} return if std_less_std_tuple_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_tuple_int__int_ ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_tuple_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_tuple_int__int___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_tuple_int__int_ ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_tuple_int__int_ ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_111 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_tuple_int__int___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_tuple_int__int_ ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ = std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_tuple_int__int___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_tuple_int__int_ ) ) , ) ;
;
;
std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); { return { temporary!(__tmp_9: (std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_9, std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_9 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__new_75_const_struct_std_pair_const_class_std_tuple_int__int___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_tuple_int__int_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_tuple_int__int_ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut std_tuple_int__int_ ); return __cpp2rust_new_node_97 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_tuple_int__int___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(std_tuple_int__int_, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); let args = (args.as_ptr() as *const (std_tuple_int__int_, i32) ); return __cpp2rust_new_node_98 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_tuple_int__int___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_tuple_int__int_, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); let args = (args.as_ptr() as *mut (std_tuple_int__int_, i32) ); return __cpp2rust_new_node_99 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_tuple_int__int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_tuple_int__int_ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); let key = (key.as_ptr() as *const std_tuple_int__int_ ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_tuple_int__int__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_tuple_int__int_ ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(std_tuple_int__int_, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_tuple_int__int_, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_105 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(std_tuple_int__int_, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_tuple_int__int_, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_103 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(std_tuple_int__int_, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_tuple_int__int_, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_104 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_tuple_int__int___int__value_compare {
    compare_: std_less_std_tuple_int__int__,
}
impl std_map_std_tuple_int__int___int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ { pub __base : std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ , }
impl Upcast<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_> for std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ { unsafe fn upcast(__p: *mut std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ ) -> *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ) } }
impl Downcast<std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___> for std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ ) -> *mut std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___  { (derived_ptr!(__p, std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___, __base) as *mut std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ ) } }
impl std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::constructor_1(&raw mut (*this).__base) ;
} pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_tuple_int__int_ >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ ); let key = (key.as_ptr() as *mut std_tuple_int__int_ ); return LvalueRef ::bind ( { temporary!(__tmp_10: (std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_10, std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_10 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ ); std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ ); std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_, bool) , key: RvalueRef<std_tuple_int__int_ >, ) { let this = (this.as_ptr() as *mut std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ ); let key = (key.as_ptr() as *mut std_tuple_int__int_ ); std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___::__try_emplace_12_class_std_tuple_int__int_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_tuple_int__int_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_, bool) , key: RvalueRef<std_tuple_int__int_ >, ) { let this = (this.as_ptr() as *mut std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ ); let key = (key.as_ptr() as *mut std_tuple_int__int_ ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_11: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__  = ( { temporary!(__tmp_11 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_tuple_int__int_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_11 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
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
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = (this.as_ptr() as *const std_default_delete_int_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<i32>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this =
            (this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        let _a1 =
            (_a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_);
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = (this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        let other = (other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__);
        ({
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_113(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
    return !(std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn make_unique_114(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        (Box::leak(Box::new((*args))) as *mut i32),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Pt {
    pub x: i32,
    pub y: i32,
}
impl Pt {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32, mut y: i32) {
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).y).write(y);
    }
}
pub unsafe fn mk_115(__return: *mut std_tuple_int__std_basic_string_char___double_) {
    {
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_13: f64 = ZeroInitialization::zero_init());
        std_tuple_int__std_basic_string_char___double_::constructor_3_1(
            __return,
            RvalueRef::bind(temporary!(__tmp_12 = 1)),
            &std::mem::transmute(*b"one\0"),
            RvalueRef::bind(temporary!(__tmp_13 = 1.5_f64)),
        )
    };
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(t, (std_tuple_int__double__std_basic_string_char__), |t| {
        temporary!(__tmp_14: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_15: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_14 = 1);
            temporary!(__tmp_15 = 2.5_f64);
            temporary!(
                __tmp_16 = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            make_tuple_62(
                t,
                RvalueRef::bind(&mut __tmp_14),
                RvalueRef::bind(&mut __tmp_15),
                RvalueRef::bind(&mut __tmp_16),
            )
        })
    });
    libc::printf(
        c"%d %g %s\n".as_ptr() as *const libc::c_char,
        (*((get_34(LvalueRef::bind(&mut t))).as_ptr() as *mut i32)),
        (*((get_35(LvalueRef::bind(&mut t))).as_ptr() as *mut f64)),
        ((*((get_36(LvalueRef::bind(&mut t))).as_ptr() as *mut Vec<libc::c_char>)).as_ptr()),
    );
    (*((get_34(LvalueRef::bind(&mut t))).as_ptr() as *mut i32)) = 7;
    let mut __decomp_116: std_tuple_int__double__std_basic_string_char__ = t.clone();
    let _dtor___decomp_116 = DestroyGuard::new(&raw mut __decomp_116);
    let a: *mut i32 = ((get_56(RvalueRef::bind(&mut __decomp_116))).as_ptr() as *mut i32);
    let b: *mut f64 = ((get_57(RvalueRef::bind(&mut __decomp_116))).as_ptr() as *mut f64);
    let c: *mut Vec<libc::c_char> =
        ((get_58(RvalueRef::bind(&mut __decomp_116))).as_ptr() as *mut Vec<libc::c_char>);
    libc::printf(
        c"%d %g %s\n".as_ptr() as *const libc::c_char,
        (*a),
        (*b),
        ((*c).as_ptr()),
    );
    let mut i: i32 = 0_i32;
    let mut s: Vec<libc::c_char> = vec![0];
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_17: std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ = ZeroInitialization::zero_init());
        temporary!(__tmp_18: std_tuple_int__std_basic_string_char___double_ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_18, mk_115(&raw mut __tmp_18,));
            std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ :: operator_assign_20_int_class_std_basic_string_char__double ( LvalueRef::bind(&mut ( * (temporary!(__tmp_17 = tie_69 ( LvalueRef ::bind ( & mut i ) , LvalueRef ::bind ( & mut s ) , LvalueRef ::bind ( & (*libcc2rs::LazyStatic::get(&raw mut ignore_61)) ) , ) ) ) ) ) , RvalueRef ::bind ( & mut __tmp_18 ) , )
        })
    };
    libc::printf(
        c"%d %s\n".as_ptr() as *const libc::c_char,
        (i),
        ((s).as_ptr()),
    );
    let mut p: i32 = 1;
    let mut q: i32 = 2;
    {
        temporary!(__tmp_19: std_tuple_int_ref__int_ref_ = ZeroInitialization::zero_init());
        temporary!(__tmp_20: std_tuple_int__int_ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_20 = make_tuple_63(LvalueRef::bind(&mut q), LvalueRef::bind(&mut p),));
            std_tuple_int_ref__int_ref_::operator_assign_20_int_int(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_19 = tie_70(LvalueRef::bind(&mut p), LvalueRef::bind(&mut q),)
                    ))),
                ),
                RvalueRef::bind(&mut __tmp_20),
            )
        })
    };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (p), (q));
    object!(u, (std_tuple_int__int_), |u| {
        temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_22: i32 = ZeroInitialization::zero_init());
        std_tuple_int__int_::constructor_3_2(
            u,
            RvalueRef::bind(temporary!(__tmp_21 = 1)),
            RvalueRef::bind(temporary!(__tmp_22 = 2)),
        )
    });
    object!(v, (std_tuple_int__int_), |v| {
        temporary!(__tmp_23: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
        std_tuple_int__int_::constructor_3_2(
            v,
            RvalueRef::bind(temporary!(__tmp_23 = 1)),
            RvalueRef::bind(temporary!(__tmp_24 = 3)),
        )
    });
    libc::printf(
        c"%d%d%d %zu\n".as_ptr() as *const libc::c_char,
        (({
            let _a: *const std_tuple_int__int_ = &u;
            operator_lt_1(LvalueRef::bind(_a), LvalueRef::bind(&v))
        }) as i32),
        (({
            let _a: *const std_tuple_int__int_ = &u;
            operator_eq_93(LvalueRef::bind(_a), LvalueRef::bind(&v))
        }) as i32),
        (({
            let _a: *const std_tuple_int__int_ = &u;
            operator_ne_94(LvalueRef::bind(_a), LvalueRef::bind(&v))
        }) as i32),
        (2 as usize),
    );
    let mut w: std_tuple_int__int__long__int__int_ = {
        temporary!(__tmp_26: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_25: std_tuple_long_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_25 = ({
                    temporary!(__tmp_26 = 9_i64);
                    make_tuple_64(RvalueRef::bind(&mut __tmp_26))
                })
            );
            tuple_cat_79(
                LvalueRef::bind(&mut u),
                RvalueRef::bind(&mut __tmp_25),
                LvalueRef::bind(&mut v),
            )
        })
    };
    libc::printf(
        c"%ld %d\n".as_ptr() as *const libc::c_char,
        (*((get_49(LvalueRef::bind(&mut w))).as_ptr() as *mut i64)),
        (*((get_50(LvalueRef::bind(&mut w))).as_ptr() as *mut i32)),
    );
    {
        temporary!(__tmp_27: FnPtr<fn(i32 ,i32 ,) -> i32 > = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_27 = FnPtr::<fn(i32, i32) -> i32>::new(|mut x: i32, mut y: i32| -> i32 {
                        unsafe {
                            return (((x) * (10)) + (y));
                        }
                    })
                );
                apply_81(RvalueRef::bind(&mut __tmp_27), LvalueRef::bind(&mut v))
            }),
        )
    };
    let mut pt: Pt = make_from_tuple_83(LvalueRef::bind(&mut v));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (pt.y));
    object!(
        up,
        (std_tuple_std_unique_ptr_int__std_default_delete_int____int_),
        |up| {
            temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_28: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            temporary!(__tmp_30: i32 = ZeroInitialization::zero_init());
            std_tuple_std_unique_ptr_int__std_default_delete_int____int_::constructor_3_1(
                up,
                RvalueRef::bind(temporary!(
                    __tmp_28,
                    ({
                        temporary!(__tmp_29 = 3);
                        make_unique_114(&raw mut __tmp_28, RvalueRef::bind(&mut __tmp_29))
                    })
                )),
                RvalueRef::bind(temporary!(__tmp_30 = 4)),
            )
        }
    );
    object!(
        uq,
        std_tuple_std_unique_ptr_int__std_default_delete_int____int_::constructor_5(
            RvalueRef::bind(&mut up)
        )
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (*((get_51(LvalueRef::bind(&mut uq))).as_ptr()
                as *mut std_unique_ptr_int__std_default_delete_int__)),
        )))
        .as_ptr() as *mut i32)),
        (({
            let _p: *const std_unique_ptr_int__std_default_delete_int__ =
                ((get_51(LvalueRef::bind(&mut up))).as_ptr()
                    as *mut std_unique_ptr_int__std_default_delete_int__);
            operator_eq_113(LvalueRef::bind(_p), std::ptr::null_mut())
        }) as i32),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((get_60(LvalueRef::bind(&mut uq))).as_ptr() as *mut i32)),
    );
    object!(m, std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___::constructor_1());
    {
        temporary!(__tmp_32: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_33: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_31: std_tuple_int__int_ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_31, std_tuple_int__int_::constructor_3_2(&raw mut __tmp_31, RvalueRef::bind(temporary!(__tmp_32 = 1 ) ), RvalueRef::bind(temporary!(__tmp_33 = 2 ) )) ); std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_31 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 3
    };
    {
        temporary!(__tmp_35: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_36: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_34: std_tuple_int__int_ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_34 = ( { temporary!(__tmp_35 = 0 ); temporary!(__tmp_36 = 5 ); make_tuple_65 ( RvalueRef ::bind ( & mut __tmp_35 ) , RvalueRef ::bind ( & mut __tmp_36 ) , ) } ) ); std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_34 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 4
    };
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ = std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ = std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_  = & __begin1 ;
            operator_ne_112(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let __decomp_117 : *mut (std_tuple_int__int_, i32) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (std_tuple_int__int_, i32) ) ) ;
                let k: *const std_tuple_int__int_ = &mut *(*__decomp_117).get_mut::<0>();
                let x: *mut i32 = &mut *(*__decomp_117).get_mut::<1>();
                libc::printf(
                    c"%d:%d ".as_ptr() as *const libc::c_char,
                    (*((get_52(LvalueRef::bind(&(*k)))).as_ptr() as *const i32)),
                    (*x),
                );
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    swap_96(LvalueRef::bind(&mut u), LvalueRef::bind(&mut v));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((get_38(LvalueRef::bind(&mut u))).as_ptr() as *mut i32)),
    );
    let mut lt: FnPtr<fn(LvalueRef<Const<Pt>>, LvalueRef<Const<Pt>>) -> bool> = FnPtr::<
        fn(LvalueRef<Const<Pt>>, LvalueRef<Const<Pt>>) -> bool,
    >::new(
        |a: LvalueRef<Const<Pt>>, b: LvalueRef<Const<Pt>>| -> bool {
            unsafe {
                let a = (a.as_ptr() as *const Pt);
                let b = (b.as_ptr() as *const Pt);
                return {
                    temporary!(__tmp_37: std_tuple_const_int_ref__const_int_ref_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_38: std_tuple_const_int_ref__const_int_ref_ = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_37 = ({
                                let _values_0: *const i32 = &(*a).x;
                                let _values_1: *const i32 = &(*a).y;
                                tie_71(LvalueRef::bind(_values_0), LvalueRef::bind(_values_1))
                            })
                        );
                        temporary!(
                            __tmp_38 = ({
                                let _values_0: *const i32 = &(*b).x;
                                let _values_1: *const i32 = &(*b).y;
                                tie_71(LvalueRef::bind(_values_0), LvalueRef::bind(_values_1))
                            })
                        );
                        operator_lt_95(
                            LvalueRef::bind(&mut __tmp_37),
                            LvalueRef::bind(&mut __tmp_38),
                        )
                    })
                };
            }
        },
    );
    {
        temporary!(__tmp_39: Pt = ZeroInitialization::zero_init());
        temporary!(__tmp_40: Pt = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (({
                temporary!(__tmp_39, Pt::constructor_1(&raw mut __tmp_39, 1, 2));
                temporary!(__tmp_40, Pt::constructor_1(&raw mut __tmp_40, 1, 3));
                lt.call(
                    LvalueRef::bind(&mut __tmp_39),
                    LvalueRef::bind(&mut __tmp_40),
                )
            }) as i32),
        )
    };
    return 0;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_
{
    type IndirectionResult = LvalueRef<(std_tuple_int__int_, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(std_tuple_int__int_, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (std_tuple_int__int_, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_tuple_int__int_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for std_tuple_int__int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_tuple_int__int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl CopyAssignable for std_tuple_const_int_ref__const_int_ref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_int_ref__const_int_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_const_int_ref__const_int_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_int_ref__const_int_ref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__double__std_basic_string_char__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__double__std_basic_string_char__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__double__std_basic_string_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__double__std_basic_string_char__::move_assign is never defined")
    }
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
impl CopyAssignable for std_tuple_int__int__long__int__int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__long__int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int__long__int__int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__long__int__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__std_basic_string_char___double_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__std_basic_string_char___double_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__std_basic_string_char___double_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__std_basic_string_char___double_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ref__int_ref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ref__int_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ref__int_ref__long_refref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref__long_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ref__int_ref__long_refref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref__long_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_long_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_long_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_long_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_long_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_unique_ptr_int__std_default_delete_int____int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_unique_ptr_int__std_default_delete_int____int_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_std_unique_ptr_int__std_default_delete_int____int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_unique_ptr_int__std_default_delete_int____int_::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut value_2);
    libcc2rs::LazyStatic::get(&raw mut value_3);
    libcc2rs::LazyStatic::get(&raw mut value_4);
    libcc2rs::LazyStatic::get(&raw mut ignore_61);
}
