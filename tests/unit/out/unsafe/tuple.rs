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
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_);
        std___cpp2rust_tuple_elements_1__std_basic_string_char___double_::constructor_5(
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
    pub unsafe fn constructor_5(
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
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__);
        std___cpp2rust_tuple_elements_1__double__std_basic_string_char__::constructor_5(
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
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__);
        std___cpp2rust_tuple_elements_2__std_basic_string_char__::constructor_5(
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
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_2__std_basic_string_char__>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write(std::mem::replace((&mut (*_a0).element), vec![0]));
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { pub unsafe fn constructor_2_1 ( this: *mut Self , mut tag: std___cpp2rust_elements_tag , first: LvalueRef<i32 >, rest_2: LvalueRef<Vec<libc::c_char> >, rest_3: LvalueRef<Const<std___cpp2rust_ignore >>, ) { let first = (first.as_ptr() as *mut i32 ); let rest_2 = (rest_2.as_ptr() as *mut Vec<libc::c_char> ); let rest_3 = (rest_3.as_ptr() as *const std___cpp2rust_ignore ); std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::constructor_2_1(&raw mut (*this).__base, tag , LvalueRef::bind(rest_2 ), LvalueRef::bind(rest_3 )) ;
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
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_);
        std___cpp2rust_tuple_elements_1__int_ref__long_refref_::constructor_5(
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
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_);
        std___cpp2rust_tuple_elements_2__long_refref_::constructor_5(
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
    pub unsafe fn constructor_5(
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
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ );
        std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_::constructor_5(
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
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_);
        std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_::constructor_5(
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
    pub unsafe fn constructor_5(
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
    pub unsafe fn constructor_5(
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
pub static mut value_1: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_int__int__ {
    __empty: u8,
}
pub static mut value_2: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 1 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_long__ {
    __empty: u8,
}
pub static mut value_3: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple_const_int_ref__const_int_ref__ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>,
) -> LvalueRef<f64> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_1__double__std_basic_string_char__);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__std_basic_string_char__>,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__std_basic_string_char__);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_>,
) -> LvalueRef<Const<std___cpp2rust_ignore>> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__double_>,
) -> LvalueRef<f64> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__double_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ );
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_1__std_basic_string_char___double_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ );
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_12(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_13(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_14(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_15(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_16(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_17(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__long_>,
) -> LvalueRef<i64> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__long_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_18(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>,
) -> LvalueRef<i32> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_19(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>,
) -> LvalueRef<i32> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_20(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__long_refref_>,
) -> LvalueRef<i64> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__long_refref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_21(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
    >,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_22(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_23(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i64> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_24(
    elements: LvalueRef<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_3__int_ref__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_25(
    elements: LvalueRef<std___cpp2rust_tuple_elements_4__int_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_4__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_26(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__long__int__int_>,
) -> LvalueRef<i64> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__long__int__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_27(
    elements: LvalueRef<std___cpp2rust_tuple_elements_4__int_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_4__int_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_28(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_,
    >,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_29(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__int_);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_30(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__int__int_);
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_31(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let elements = (elements.as_ptr()
        as *const std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_32(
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
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_::constructor_5(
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
        std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__::constructor_5(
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
    pub unsafe fn operator_assign_13_int_class_std_basic_string_char__double(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__std_basic_string_char___double_>,
    ) -> LvalueRef<std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_>
    {
        let this = (this.as_ptr() as *mut std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ );
        let other = (other.as_ptr() as *mut std_tuple_int__std_basic_string_char___double_);
        std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ :: __assign_moved_20_int_class_std_basic_string_char__double_0_1_2 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1__2_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn __assign_moved_20_int_class_std_basic_string_char__double_0_1_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__std_basic_string_char___double_>,
        mut _a1: std___cpp2rust_indices_0__1__2_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ );
        let other = (other.as_ptr() as *mut std_tuple_int__std_basic_string_char___double_);
        {
            (*((__cpp2rust_element_11(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_12(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut i32));
            {
                match (
                    (((__cpp2rust_element_9(LvalueRef::bind(&mut (*this).__elements.__base)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>),
                    (((__cpp2rust_element_10(LvalueRef::bind(&mut (*other).__elements.__base)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>),
                ) {
                    (__tmp_1, __tmp_2) => {
                        (*__tmp_1) = std::mem::replace((&mut (*__tmp_2)), vec![0]);
                    }
                };
                std___cpp2rust_ignore::operator_assign_1_double(
                    LvalueRef::bind(
                        &raw const (*((__cpp2rust_element_7(LvalueRef::bind(
                            &mut (*this).__elements.__base.__base,
                        )))
                        .as_ptr()
                            as *const std___cpp2rust_ignore)),
                    ),
                    LvalueRef::bind(
                        ((__cpp2rust_element_8(LvalueRef::bind(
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
    pub unsafe fn operator_assign_13_int_int(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__int_>,
    ) -> LvalueRef<std_tuple_int_ref__int_ref_> {
        let this = (this.as_ptr() as *mut std_tuple_int_ref__int_ref_);
        let other = (other.as_ptr() as *mut std_tuple_int__int_);
        std_tuple_int_ref__int_ref_::__assign_moved_20_int_int_0_1(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn __assign_moved_20_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_int_ref__int_ref_);
        let other = (other.as_ptr() as *mut std_tuple_int__int_);
        {
            (*((__cpp2rust_element_15(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_16(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut i32));
            (*((__cpp2rust_element_13(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                (*((__cpp2rust_element_14(LvalueRef::bind(&mut (*other).__elements.__base)))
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
        std_tuple_int__int_::__swap_21_0_1(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1_>::default(),
        );
    }
    unsafe fn __swap_21_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = (this.as_ptr() as *mut std_tuple_int__int_);
        let other = (other.as_ptr() as *mut std_tuple_int__int_);
        {
            swap(
                ((__cpp2rust_element_16(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut i32)
                    .bind_lvalue(),
                ((__cpp2rust_element_16(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut i32)
                    .bind_lvalue(),
            );
            swap(
                ((__cpp2rust_element_14(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                    as *mut i32)
                    .bind_lvalue(),
                ((__cpp2rust_element_14(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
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
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_::constructor_5(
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
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_::constructor_5(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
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
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_::constructor_5(&raw mut (*this).__elements, RvalueRef::bind(& mut ( * _a0 ) . __elements )) ;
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
pub unsafe fn get_33(
    t: LvalueRef<std_tuple_int__double__std_basic_string_char__>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
    return LvalueRef::bind(
        ((__cpp2rust_element_4(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_34(
    t: LvalueRef<std_tuple_int__double__std_basic_string_char__>,
) -> LvalueRef<f64> {
    let t = (t.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
    return LvalueRef::bind(
        ((__cpp2rust_element_5(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut f64),
    );
}
pub unsafe fn get_35(
    t: LvalueRef<std_tuple_int__double__std_basic_string_char__>,
) -> LvalueRef<Vec<libc::c_char>> {
    let t = (t.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
    return LvalueRef::bind(
        ((__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut Vec<libc::c_char>),
    );
}
pub unsafe fn get_36(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_16(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_37(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_14(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_38(t: LvalueRef<std_tuple_int_ref__int_ref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_15(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_39(t: LvalueRef<std_tuple_int_ref__int_ref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_13(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_40(t: LvalueRef<std_tuple_int_ref__int_ref__long_refref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_18(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_41(t: LvalueRef<std_tuple_int_ref__int_ref__long_refref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_19(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_42(t: LvalueRef<std_tuple_int_ref__int_ref__long_refref_>) -> LvalueRef<i64> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_20(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut i64),
    );
}
pub unsafe fn get_43(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_21(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_44(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_22(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_45(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i64> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_23(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut i64),
    );
}
pub unsafe fn get_46(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_24(LvalueRef::bind(&mut (*t).__elements.__base.__base.__base)))
            .as_ptr() as *mut i32),
    );
}
pub unsafe fn get_47(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_25(LvalueRef::bind(
            &mut (*t).__elements.__base.__base.__base.__base,
        )))
        .as_ptr() as *mut i32),
    );
}
pub unsafe fn get_48(t: LvalueRef<std_tuple_int__int__long__int__int_>) -> LvalueRef<i64> {
    let t = (t.as_ptr() as *mut std_tuple_int__int__long__int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_26(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut i64),
    );
}
pub unsafe fn get_49(t: LvalueRef<std_tuple_int__int__long__int__int_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__int__long__int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_27(LvalueRef::bind(
            &mut (*t).__elements.__base.__base.__base.__base,
        )))
        .as_ptr() as *mut i32),
    );
}
pub unsafe fn get_50(
    t: LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int____int_>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let t = (t.as_ptr() as *mut std_tuple_std_unique_ptr_int__std_default_delete_int____int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_28(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut std_unique_ptr_int__std_default_delete_int__),
    );
}
pub unsafe fn get_51(t: LvalueRef<Const<std_tuple_int__int_>>) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_30(LvalueRef::bind(&(*t).__elements))).as_ptr() as *const i32),
    );
}
pub unsafe fn get_52(t: LvalueRef<Const<std_tuple_int__int_>>) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_int__int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_29(LvalueRef::bind(&(*t).__elements.__base))).as_ptr() as *const i32),
    );
}
pub unsafe fn get_53(
    t: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_31(LvalueRef::bind(&(*t).__elements))).as_ptr() as *const i32),
    );
}
pub unsafe fn get_54(
    t: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let t = (t.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_32(LvalueRef::bind(&(*t).__elements.__base))).as_ptr() as *const i32),
    );
}
pub unsafe fn get_55(
    t: RvalueRef<std_tuple_int__double__std_basic_string_char__>,
) -> RvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
    return RvalueRef::bind(
        ((__cpp2rust_element_4(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_56(
    t: RvalueRef<std_tuple_int__double__std_basic_string_char__>,
) -> RvalueRef<f64> {
    let t = (t.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
    return RvalueRef::bind(
        ((__cpp2rust_element_5(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr() as *mut f64),
    );
}
pub unsafe fn get_57(
    t: RvalueRef<std_tuple_int__double__std_basic_string_char__>,
) -> RvalueRef<Vec<libc::c_char>> {
    let t = (t.as_ptr() as *mut std_tuple_int__double__std_basic_string_char__);
    return RvalueRef::bind(
        ((__cpp2rust_element_6(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut Vec<libc::c_char>),
    );
}
pub unsafe fn get_58(t: RvalueRef<std_tuple_long_>) -> RvalueRef<i64> {
    let t = (t.as_ptr() as *mut std_tuple_long_);
    return RvalueRef::bind(
        ((__cpp2rust_element_17(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i64),
    );
}
pub unsafe fn get_59(
    t: LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int____int_>,
) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_std_unique_ptr_int__std_default_delete_int____int_);
    return LvalueRef::bind(
        ((__cpp2rust_element_14(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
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
pub static mut ignore_60: std::cell::LazyCell<std___cpp2rust_ignore> =
    std::cell::LazyCell::new(|| unsafe { <std___cpp2rust_ignore>::default() });
pub unsafe fn make_tuple_61(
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
pub unsafe fn make_tuple_62(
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
pub unsafe fn make_tuple_63(values: RvalueRef<i64>) -> std_tuple_long_ {
    let values = (values.as_ptr() as *mut i64);
    return {
        let mut __v: std_tuple_long_ = ZeroInitialization::zero_init();
        std_tuple_long_::constructor_3_1(&raw mut __v, RvalueRef::bind(values));
        __v
    };
}
pub unsafe fn make_tuple_64(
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
pub unsafe fn forward_as_tuple_65(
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
pub unsafe fn forward_as_tuple_66(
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
pub unsafe fn forward_as_tuple_67(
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
pub unsafe fn tie_68(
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
pub unsafe fn tie_69(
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
pub unsafe fn tie_70(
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
pub unsafe fn __cpp2rust_cat_71(
    done: RvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
    mut _a1: std___cpp2rust_indices_0__1__2__3__4_,
) -> std_tuple_int__int__long__int__int_ {
    let done = (done.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_);
    return {
        let mut __v: std_tuple_int__int__long__int__int_ = ZeroInitialization::zero_init();
        std_tuple_int__int__long__int__int_::constructor_3_1(
            &raw mut __v,
            LvalueRef::bind(((get_43(LvalueRef::bind(done))).as_ptr() as *mut i32)),
            LvalueRef::bind(((get_44(LvalueRef::bind(done))).as_ptr() as *mut i32)),
            RvalueRef::bind(((get_45(LvalueRef::bind(done))).as_ptr() as *mut i64)),
            LvalueRef::bind(((get_46(LvalueRef::bind(done))).as_ptr() as *mut i32)),
            LvalueRef::bind(((get_47(LvalueRef::bind(done))).as_ptr() as *mut i32)),
        );
        __v
    };
}
pub unsafe fn __cpp2rust_cat_72(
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
        __cpp2rust_cat_next_73(
            RvalueRef::bind(done),
            is,
            <std___cpp2rust_indices_0__1_>::default(),
            LvalueRef::bind(_next),
            RvalueRef::bind(rest_3),
            LvalueRef::bind(_rest_5),
        )
    });
}
pub unsafe fn __cpp2rust_cat_74(
    done: RvalueRef<std_tuple_int_ref__int_ref_>,
    mut is: std___cpp2rust_indices_0__1_,
    next: RvalueRef<std_tuple_long_>,
    rest: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = (done.as_ptr() as *mut std_tuple_int_ref__int_ref_);
    let next = (next.as_ptr() as *mut std_tuple_long_);
    let rest = (rest.as_ptr() as *mut std_tuple_int__int_);
    return __cpp2rust_cat_next_75(
        RvalueRef::bind(done),
        is,
        <std___cpp2rust_indices_0_>::default(),
        RvalueRef::bind(next),
        LvalueRef::bind(rest),
    );
}
pub unsafe fn __cpp2rust_cat_76(
    done: RvalueRef<std_tuple_int_ref__int_ref__long_refref_>,
    mut is: std___cpp2rust_indices_0__1__2_,
    next: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = (done.as_ptr() as *mut std_tuple_int_ref__int_ref__long_refref_);
    let next = (next.as_ptr() as *mut std_tuple_int__int_);
    return __cpp2rust_cat_next_77(
        RvalueRef::bind(done),
        is,
        <std___cpp2rust_indices_0__1_>::default(),
        LvalueRef::bind(next),
    );
}
pub unsafe fn __cpp2rust_cat_next_73(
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
                        ((get_36(LvalueRef::bind(next))).as_ptr() as *mut i32);
                    let _values_1: *mut i32 =
                        ((get_37(LvalueRef::bind(next))).as_ptr() as *mut i32);
                    forward_as_tuple_65(LvalueRef::bind(_values_0), LvalueRef::bind(_values_1))
                })
            );
            let _rest: *mut std_tuple_int__int_ = rest_5;
            __cpp2rust_cat_74(
                RvalueRef::bind(&mut __tmp_3),
                <std___cpp2rust_indices_0__1_>::default(),
                RvalueRef::bind(rest_4),
                LvalueRef::bind(_rest),
            )
        })
    };
}
pub unsafe fn __cpp2rust_cat_next_75(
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
                        ((get_38(LvalueRef::bind(done))).as_ptr() as *mut i32);
                    let _values_1: *mut i32 =
                        ((get_39(LvalueRef::bind(done))).as_ptr() as *mut i32);
                    forward_as_tuple_66(
                        LvalueRef::bind(_values_0),
                        LvalueRef::bind(_values_1),
                        RvalueRef::bind(((get_58(RvalueRef::bind(next))).as_ptr() as *mut i64)),
                    )
                })
            );
            __cpp2rust_cat_76(
                RvalueRef::bind(&mut __tmp_4),
                <std___cpp2rust_indices_0__1__2_>::default(),
                LvalueRef::bind(rest),
            )
        })
    };
}
pub unsafe fn __cpp2rust_cat_next_77(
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
                        ((get_40(LvalueRef::bind(done))).as_ptr() as *mut i32);
                    let _values_1: *mut i32 =
                        ((get_41(LvalueRef::bind(done))).as_ptr() as *mut i32);
                    let _values_2: *mut i64 =
                        ((get_42(LvalueRef::bind(done))).as_ptr() as *mut i64);
                    let _values_3: *mut i32 =
                        ((get_36(LvalueRef::bind(next))).as_ptr() as *mut i32);
                    let _values_4: *mut i32 =
                        ((get_37(LvalueRef::bind(next))).as_ptr() as *mut i32);
                    forward_as_tuple_67(
                        LvalueRef::bind(_values_0),
                        LvalueRef::bind(_values_1),
                        RvalueRef::bind(_values_2),
                        LvalueRef::bind(_values_3),
                        LvalueRef::bind(_values_4),
                    )
                })
            );
            __cpp2rust_cat_71(
                RvalueRef::bind(&mut __tmp_5),
                <std___cpp2rust_indices_0__1__2__3__4_>::default(),
            )
        })
    };
}
pub unsafe fn tuple_cat_78(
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
            __cpp2rust_cat_72(
                RvalueRef::bind(&mut __tmp_6),
                <std___cpp2rust_indices__>::default(),
                LvalueRef::bind(_next),
                RvalueRef::bind(tuples_1),
                LvalueRef::bind(_rest_4),
            )
        })
    };
}
pub unsafe fn __cpp2rust_apply_79(
    f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    t: LvalueRef<std_tuple_int__int_>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>);
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return ({
        let _args_1: *mut i32 = ((get_36(LvalueRef::bind(t))).as_ptr() as *mut i32);
        let _args_2: *mut i32 = ((get_37(LvalueRef::bind(t))).as_ptr() as *mut i32);
        __invoke_0(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn apply_80(
    f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    t: LvalueRef<std_tuple_int__int_>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>);
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return __cpp2rust_apply_79(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn __cpp2rust_make_from_tuple_81(
    t: LvalueRef<std_tuple_int__int_>,
    mut _a1: std___cpp2rust_indices_0__1_,
) -> Pt {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return {
        let mut __v: Pt = ZeroInitialization::zero_init();
        Pt::constructor_1(
            &raw mut __v,
            (*((get_36(LvalueRef::bind(t))).as_ptr() as *mut i32)),
            (*((get_37(LvalueRef::bind(t))).as_ptr() as *mut i32)),
        );
        __v
    };
}
pub unsafe fn make_from_tuple_82(t: LvalueRef<std_tuple_int__int_>) -> Pt {
    let t = (t.as_ptr() as *mut std_tuple_int__int_);
    return __cpp2rust_make_from_tuple_81(
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn __cpp2rust_tuple_equal_83(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    {
        return ((*((get_51(LvalueRef::bind(a))).as_ptr() as *const i32))
            == (*((get_51(LvalueRef::bind(b))).as_ptr() as *const i32)))
            && (__cpp2rust_tuple_equal_84(LvalueRef::bind(a), LvalueRef::bind(b)));
    }
    panic!("ub: non-void function does not return a value")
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
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_86(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    {
        return ((*((get_51(LvalueRef::bind(a))).as_ptr() as *const i32))
            < (*((get_51(LvalueRef::bind(b))).as_ptr() as *const i32)))
            || ((!((*((get_51(LvalueRef::bind(b))).as_ptr() as *const i32))
                < (*((get_51(LvalueRef::bind(a))).as_ptr() as *const i32))))
                && (__cpp2rust_tuple_less_87(LvalueRef::bind(a), LvalueRef::bind(b))));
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
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_less_89(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    let b = (b.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    {
        return ((*((get_53(LvalueRef::bind(a))).as_ptr() as *const i32))
            < (*((get_53(LvalueRef::bind(b))).as_ptr() as *const i32)))
            || ((!((*((get_53(LvalueRef::bind(b))).as_ptr() as *const i32))
                < (*((get_53(LvalueRef::bind(a))).as_ptr() as *const i32))))
                && (__cpp2rust_tuple_less_90(LvalueRef::bind(a), LvalueRef::bind(b))));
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
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_eq_92(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    return __cpp2rust_tuple_equal_83(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn operator_ne_93(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    return !({
        let _a: *const std_tuple_int__int_ = a;
        operator_eq_92(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
pub unsafe fn operator_lt_94(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_int__int_);
    let b = (b.as_ptr() as *const std_tuple_int__int_);
    return __cpp2rust_tuple_less_86(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn operator_lt_95(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    let b = (b.as_ptr() as *const std_tuple_const_int_ref__const_int_ref_);
    return __cpp2rust_tuple_less_89(LvalueRef::bind(a), LvalueRef::bind(b));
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
pub unsafe fn operator_eq_97(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = (p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__);
    return !(std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn make_unique_98(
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
pub unsafe fn mk_99(__return: *mut std_tuple_int__std_basic_string_char___double_) {
    {
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_8: f64 = ZeroInitialization::zero_init());
        std_tuple_int__std_basic_string_char___double_::constructor_3_1(
            __return,
            RvalueRef::bind(temporary!(__tmp_7 = 1)),
            &std::mem::transmute(*b"one\0"),
            RvalueRef::bind(temporary!(__tmp_8 = 1.5_f64)),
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
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_10: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_9 = 1);
            temporary!(__tmp_10 = 2.5_f64);
            temporary!(
                __tmp_11 = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            make_tuple_61(
                t,
                RvalueRef::bind(&mut __tmp_9),
                RvalueRef::bind(&mut __tmp_10),
                RvalueRef::bind(&mut __tmp_11),
            )
        })
    });
    libc::printf(
        c"%d %g %s\n".as_ptr() as *const libc::c_char,
        (*((get_33(LvalueRef::bind(&mut t))).as_ptr() as *mut i32)),
        (*((get_34(LvalueRef::bind(&mut t))).as_ptr() as *mut f64)),
        ((*((get_35(LvalueRef::bind(&mut t))).as_ptr() as *mut Vec<libc::c_char>)).as_ptr()),
    );
    (*((get_33(LvalueRef::bind(&mut t))).as_ptr() as *mut i32)) = 7;
    let mut __decomp_100: std_tuple_int__double__std_basic_string_char__ = t.clone();
    let _dtor___decomp_100 = DestroyGuard::new(&raw mut __decomp_100);
    let a: *mut i32 = ((get_55(RvalueRef::bind(&mut __decomp_100))).as_ptr() as *mut i32);
    let b: *mut f64 = ((get_56(RvalueRef::bind(&mut __decomp_100))).as_ptr() as *mut f64);
    let c: *mut Vec<libc::c_char> =
        ((get_57(RvalueRef::bind(&mut __decomp_100))).as_ptr() as *mut Vec<libc::c_char>);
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
        temporary!(__tmp_12: std_tuple_int__std_basic_string_char___double_ = ZeroInitialization::zero_init());
        temporary!(__tmp_13: std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_12, mk_99(&raw mut __tmp_12,));
            std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ :: operator_assign_13_int_class_std_basic_string_char__double ( LvalueRef::bind(&mut ( * (temporary!(__tmp_13 = tie_68 ( LvalueRef ::bind ( & mut i ) , LvalueRef ::bind ( & mut s ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut ignore_60)) ) , ) ) ) ) ) , RvalueRef ::bind ( & mut __tmp_12 ) , )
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
        temporary!(__tmp_14: std_tuple_int__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_15: std_tuple_int_ref__int_ref_ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_14 = make_tuple_62(LvalueRef::bind(&mut q), LvalueRef::bind(&mut p),));
            std_tuple_int_ref__int_ref_::operator_assign_13_int_int(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_15 = tie_69(LvalueRef::bind(&mut p), LvalueRef::bind(&mut q),)
                    ))),
                ),
                RvalueRef::bind(&mut __tmp_14),
            )
        })
    };
    libc::printf(c"%d %d\n".as_ptr() as *const libc::c_char, (p), (q));
    object!(u, (std_tuple_int__int_), |u| {
        temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_17: i32 = ZeroInitialization::zero_init());
        std_tuple_int__int_::constructor_3_2(
            u,
            RvalueRef::bind(temporary!(__tmp_16 = 1)),
            RvalueRef::bind(temporary!(__tmp_17 = 2)),
        )
    });
    object!(v, (std_tuple_int__int_), |v| {
        temporary!(__tmp_18: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
        std_tuple_int__int_::constructor_3_2(
            v,
            RvalueRef::bind(temporary!(__tmp_18 = 1)),
            RvalueRef::bind(temporary!(__tmp_19 = 3)),
        )
    });
    libc::printf(
        c"%d%d%d %zu\n".as_ptr() as *const libc::c_char,
        (({
            let _a: *const std_tuple_int__int_ = &u;
            operator_lt_94(LvalueRef::bind(_a), LvalueRef::bind(&v))
        }) as i32),
        (({
            let _a: *const std_tuple_int__int_ = &u;
            operator_eq_92(LvalueRef::bind(_a), LvalueRef::bind(&v))
        }) as i32),
        (({
            let _a: *const std_tuple_int__int_ = &u;
            operator_ne_93(LvalueRef::bind(_a), LvalueRef::bind(&v))
        }) as i32),
        (2 as usize),
    );
    let mut w: std_tuple_int__int__long__int__int_ = {
        temporary!(__tmp_21: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_20: std_tuple_long_ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_20 = ({
                    temporary!(__tmp_21 = 9_i64);
                    make_tuple_63(RvalueRef::bind(&mut __tmp_21))
                })
            );
            tuple_cat_78(
                LvalueRef::bind(&mut u),
                RvalueRef::bind(&mut __tmp_20),
                LvalueRef::bind(&mut v),
            )
        })
    };
    libc::printf(
        c"%ld %d\n".as_ptr() as *const libc::c_char,
        (*((get_48(LvalueRef::bind(&mut w))).as_ptr() as *mut i64)),
        (*((get_49(LvalueRef::bind(&mut w))).as_ptr() as *mut i32)),
    );
    {
        temporary!(__tmp_22: FnPtr<fn(i32 ,i32 ,) -> i32 > = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_22 = FnPtr::<fn(i32, i32) -> i32>::new(|mut x: i32, mut y: i32| -> i32 {
                        unsafe {
                            return (((x) * (10)) + (y));
                        }
                    })
                );
                apply_80(RvalueRef::bind(&mut __tmp_22), LvalueRef::bind(&mut v))
            }),
        )
    };
    let mut pt: Pt = make_from_tuple_82(LvalueRef::bind(&mut v));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (pt.y));
    object!(
        up,
        (std_tuple_std_unique_ptr_int__std_default_delete_int____int_),
        |up| {
            temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_23: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
            temporary!(__tmp_25: i32 = ZeroInitialization::zero_init());
            std_tuple_std_unique_ptr_int__std_default_delete_int____int_::constructor_3_1(
                up,
                RvalueRef::bind(temporary!(
                    __tmp_23,
                    ({
                        temporary!(__tmp_24 = 3);
                        make_unique_98(&raw mut __tmp_23, RvalueRef::bind(&mut __tmp_24))
                    })
                )),
                RvalueRef::bind(temporary!(__tmp_25 = 4)),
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
            &raw const (*((get_50(LvalueRef::bind(&mut uq))).as_ptr()
                as *mut std_unique_ptr_int__std_default_delete_int__)),
        )))
        .as_ptr() as *mut i32)),
        (({
            let _p: *const std_unique_ptr_int__std_default_delete_int__ =
                ((get_50(LvalueRef::bind(&mut up))).as_ptr()
                    as *mut std_unique_ptr_int__std_default_delete_int__);
            operator_eq_97(LvalueRef::bind(_p), std::ptr::null_mut())
        }) as i32),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((get_59(LvalueRef::bind(&mut uq))).as_ptr() as *mut i32)),
    );
    let mut m: Map<std_tuple_int__int_, (std_tuple_int__int_, i32)> = Map::new();
    let _dtor_m = DestroyGuard::new(&raw mut m);
    {
        temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_28: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_26: std_tuple_int__int_ = ZeroInitialization::zero_init());
        (*(m).subscript_move(
            (temporary!(
                __tmp_26,
                std_tuple_int__int_::constructor_3_2(
                    &raw mut __tmp_26,
                    RvalueRef::bind(temporary!(__tmp_27 = 1)),
                    RvalueRef::bind(temporary!(__tmp_28 = 2))
                )
            )),
            || 0_i32,
        )) = 3
    };
    (*(m).subscript_move(
        (&mut ({ make_tuple_64(RvalueRef::bind(&mut (0)), RvalueRef::bind(&mut (5))) })),
        || 0_i32,
    )) = 4;
    {
        let mut __begin1: BidirectionalIterator<(std_tuple_int__int_, i32)> = (m).begin();
        let mut __end1: BidirectionalIterator<(std_tuple_int__int_, i32)> = (m).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let __decomp_101: *mut (std_tuple_int__int_, i32) =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (std_tuple_int__int_, i32)));
            let k: *const std_tuple_int__int_ = &mut *(*__decomp_101).get_mut::<0>();
            let x: *mut i32 = &mut *(*__decomp_101).get_mut::<1>();
            libc::printf(
                c"%d:%d ".as_ptr() as *const libc::c_char,
                (*((get_51(LvalueRef::bind(&(*k)))).as_ptr() as *const i32)),
                (*x),
            );
        }
    }
    swap_96(LvalueRef::bind(&mut u), LvalueRef::bind(&mut v));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((get_37(LvalueRef::bind(&mut u))).as_ptr() as *mut i32)),
    );
    let mut lt: FnPtr<fn(LvalueRef<Const<Pt>>, LvalueRef<Const<Pt>>) -> bool> = FnPtr::<
        fn(LvalueRef<Const<Pt>>, LvalueRef<Const<Pt>>) -> bool,
    >::new(
        |a: LvalueRef<Const<Pt>>, b: LvalueRef<Const<Pt>>| -> bool {
            unsafe {
                let a = (a.as_ptr() as *const Pt);
                let b = (b.as_ptr() as *const Pt);
                return {
                    temporary!(__tmp_29: std_tuple_const_int_ref__const_int_ref_ = ZeroInitialization::zero_init());
                    temporary!(__tmp_30: std_tuple_const_int_ref__const_int_ref_ = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_29 = ({
                                let _values_0: *const i32 = &(*a).x;
                                let _values_1: *const i32 = &(*a).y;
                                tie_70(LvalueRef::bind(_values_0), LvalueRef::bind(_values_1))
                            })
                        );
                        temporary!(
                            __tmp_30 = ({
                                let _values_0: *const i32 = &(*b).x;
                                let _values_1: *const i32 = &(*b).y;
                                tie_70(LvalueRef::bind(_values_0), LvalueRef::bind(_values_1))
                            })
                        );
                        operator_lt_95(
                            LvalueRef::bind(&mut __tmp_29),
                            LvalueRef::bind(&mut __tmp_30),
                        )
                    })
                };
            }
        },
    );
    {
        temporary!(__tmp_31: Pt = ZeroInitialization::zero_init());
        temporary!(__tmp_32: Pt = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (({
                temporary!(__tmp_31, Pt::constructor_1(&raw mut __tmp_31, 1, 2));
                temporary!(__tmp_32, Pt::constructor_1(&raw mut __tmp_32, 1, 3));
                lt.call(
                    LvalueRef::bind(&mut __tmp_31),
                    LvalueRef::bind(&mut __tmp_32),
                )
            }) as i32),
        )
    };
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_tuple_int__int_
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_lt_94(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_tuple_int__int_ {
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
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const value_1);
    std::cell::LazyCell::force(&*&raw const value_2);
    std::cell::LazyCell::force(&*&raw const value_3);
    std::cell::LazyCell::force(&*&raw const ignore_60);
}
