extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __invoke_0(
    f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args_1.read()), (args_2.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: Ptr<i8>,
        rest_3: RvalueRef<f64>,
    ) {
        let first = first.as_pointer();
        let rest_3 = rest_3.as_pointer();
        std___cpp2rust_tuple_elements_1__std_basic_string_char___double_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            (rest_2).clone(),
            RvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___cpp2rust_tuple_elements_1__std_basic_string_char___double_,
    #[offset(40)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>
    for std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>
    for std___cpp2rust_tuple_elements_1__std_basic_string_char___double_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__double_>
    for std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__double_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>
    for std___cpp2rust_tuple_elements_2__double_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__double_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__std_basic_string_char___double_,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__double_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__double_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__std_basic_string_char___double_,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__std_basic_string_char___double_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write({ (*_a0.upgrade().deref()).element });
    }
}
impl std___cpp2rust_tuple_elements_1__std_basic_string_char___double_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: Ptr<i8>,
        rest: RvalueRef<f64>,
    ) {
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_2__double_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write({
            let mut __bytes = (first).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_2__double_,
    #[offset(8)]
    #[byte_size(32)]
    pub element: Vec<i8>,
}
impl Upcast<std___cpp2rust_tuple_elements_2__double_>
    for std___cpp2rust_tuple_elements_1__std_basic_string_char___double_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__double_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>
    for std___cpp2rust_tuple_elements_2__double_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__double_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__std_basic_string_char___double_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_1__std_basic_string_char___double_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__double_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__double_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__std_basic_string_char___double_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_1__std_basic_string_char___double_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element)
            .write(field!(_a0, element).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_tuple_elements_2__double_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<f64>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_2__double_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    pub element: f64,
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__double_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__double_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__double_> for std___cpp2rust_tuple_elements_3_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__double_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__double_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_2__double_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_3_ {}
impl std___cpp2rust_tuple_elements_3_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_3_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: RvalueRef<f64>,
        rest_3: RvalueRef<Vec<i8>>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        std___cpp2rust_tuple_elements_1__double__std_basic_string_char__::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest_2).clone()),
            RvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___cpp2rust_tuple_elements_1__double__std_basic_string_char__,
    #[offset(40)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_1__double__std_basic_string_char__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>(offset_of_field!(std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__std_basic_string_char__> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_2__std_basic_string_char__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__double__std_basic_string_char__,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_2__std_basic_string_char__,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__double__std_basic_string_char__,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__double__std_basic_string_char__::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write({ (*_a0.upgrade().deref()).element });
    }
}
impl std___cpp2rust_tuple_elements_1__double__std_basic_string_char__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<f64>,
        rest: RvalueRef<Vec<i8>>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_2__std_basic_string_char__::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tuple_elements_1__double__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tuple_elements_2__std_basic_string_char__,
    #[offset(32)]
    pub element: f64,
}
impl Upcast<std___cpp2rust_tuple_elements_2__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_1__double__std_basic_string_char__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__std_basic_string_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_2__std_basic_string_char__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__double__std_basic_string_char__,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_1__double__std_basic_string_char__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_2__std_basic_string_char__,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__double__std_basic_string_char__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_1__double__std_basic_string_char__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_2__std_basic_string_char__::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write({ (*_a0.upgrade().deref()).element });
    }
}
impl std___cpp2rust_tuple_elements_2__std_basic_string_char__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<Vec<i8>>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write(first.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_tuple_elements_2__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    #[byte_size(32)]
    pub element: Vec<i8>,
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_2__std_basic_string_char__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__std_basic_string_char__>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_2__std_basic_string_char__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_2__std_basic_string_char__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_2__std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element)
            .write(field!(_a0, element).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { pub fn constructor_2_1 ( this: Ptr<Self> , mut tag: std___cpp2rust_elements_tag , first: LvalueRef<i32 >, rest_2: LvalueRef<Vec<i8> >, rest_3: LvalueRef<Const<std___cpp2rust_ignore >>, ) { let first = first.as_pointer(); let rest_2 = rest_2.as_pointer(); let rest_3 = rest_3.const_cast(); std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::constructor_2_1(field_ptr!(this, __base), tag , LvalueRef::bind((rest_2 ).clone() ), LvalueRef::bind((rest_3 ).clone() )) ;
field!(this, element).write((first ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { #[offset(0)] #[byte_size(16)] pub __base : std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ , #[offset(16)] #[byte_size(8)] pub element : Ptr< i32 > , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ > ) -> Ptr< std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ > ) -> Ptr< std___cpp2rust_tuple_elements_3_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_3_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_3_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_, __base))) } }
impl std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Vec<i8>>,
        rest: LvalueRef<Const<std___cpp2rust_ignore>>,
    ) {
        let first = first.as_pointer();
        let rest = rest.const_cast();
        std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<Vec<i8>>,
}
impl Upcast<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ > ) -> Ptr< std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ > ) -> Ptr< std___cpp2rust_tuple_elements_3_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_> for std___cpp2rust_tuple_elements_3_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_3_ > ) -> Ptr< std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_, __base))) } }
impl std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {}
impl std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_ignore>>,
    ) {
        let first = first.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<std___cpp2rust_ignore>,
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_ {}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__int_ref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_ref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_1__int_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_ref_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {}
impl std___cpp2rust_tuple_elements_1__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__int_ref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ref_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_ref_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__int_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
impl std___cpp2rust_tuple_elements_0__int__int_ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_2(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__int__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(4)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__int__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first.read()));
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {}
impl std___cpp2rust_tuple_elements_0__long_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__long_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    pub element: i64,
}
impl Upcast<std___cpp2rust_tuple_elements_1_> for std___cpp2rust_tuple_elements_0__long_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__long_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__long_> for std___cpp2rust_tuple_elements_1_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__long_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__long_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__long_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__long_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1_ {}
impl std___cpp2rust_tuple_elements_1_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_1_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__int__int__long__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest_2: LvalueRef<i32>,
        rest_3: RvalueRef<i64>,
        rest_4: LvalueRef<i32>,
        rest_5: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        let rest_4 = rest_4.as_pointer();
        let rest_5 = rest_5.as_pointer();
        std___cpp2rust_tuple_elements_1__int__long__int__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest_2).clone()),
            RvalueRef::bind((rest_3).clone()),
            LvalueRef::bind((rest_4).clone()),
            LvalueRef::bind((rest_5).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_tuple_elements_0__int__int__long__int__int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___cpp2rust_tuple_elements_1__int__long__int__int_,
    #[offset(20)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int__long__int__int_>
    for std___cpp2rust_tuple_elements_0__int__int__long__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int__long__int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>
    for std___cpp2rust_tuple_elements_1__int__long__int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int__long__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__long__int__int_>
    for std___cpp2rust_tuple_elements_0__int__int__long__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long__int__int_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>
    for std___cpp2rust_tuple_elements_2__long__int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int__long__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int__long__int__int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__int__long__int__int_,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3__int__int_>
    for std___cpp2rust_tuple_elements_0__int__int__long__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3__int__int_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>
    for std___cpp2rust_tuple_elements_3__int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int__long__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__long__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__int__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int__long__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_>
    for std___cpp2rust_tuple_elements_0__int__int__long__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_4__int_> {
        (__p).map_non_null(|__p| {
            field_ptr!(
                field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base),
                __base
            )
        })
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>
    for std___cpp2rust_tuple_elements_4__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_4__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int__long__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_3__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_3__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_2__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__long__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__int__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int__long__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_>
    for std___cpp2rust_tuple_elements_0__int__int__long__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_5_> {
        (__p).map_non_null(|__p| {
            field_ptr!(
                field_ptr!(
                    field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base),
                    __base
                ),
                __base
            )
        })
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>
    for std___cpp2rust_tuple_elements_5_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_5_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int__int__long__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_4__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_4__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_3__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_3__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_2__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__long__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__int__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int__long__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int__int__long__int__int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int__int__long__int__int_ {}
impl std___cpp2rust_tuple_elements_1__int__long__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest_2: RvalueRef<i64>,
        rest_3: LvalueRef<i32>,
        rest_4: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        let rest_4 = rest_4.as_pointer();
        std___cpp2rust_tuple_elements_2__long__int__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest_2).clone()),
            LvalueRef::bind((rest_3).clone()),
            LvalueRef::bind((rest_4).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_tuple_elements_1__int__long__int__int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_tuple_elements_2__long__int__int_,
    #[offset(16)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2__long__int__int_>
    for std___cpp2rust_tuple_elements_1__int__long__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long__int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__long__int__int_>
    for std___cpp2rust_tuple_elements_2__long__int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int__long__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int__long__int__int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__int__long__int__int_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3__int__int_>
    for std___cpp2rust_tuple_elements_1__int__long__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3__int__int_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__long__int__int_>
    for std___cpp2rust_tuple_elements_3__int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int__long__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__long__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__int__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int__long__int__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_>
    for std___cpp2rust_tuple_elements_1__int__long__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_4__int_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__long__int__int_>
    for std___cpp2rust_tuple_elements_4__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_4__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int__long__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_3__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_3__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_2__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__long__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__int__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int__long__int__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_>
    for std___cpp2rust_tuple_elements_1__int__long__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_5_> {
        (__p).map_non_null(|__p| {
            field_ptr!(
                field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base),
                __base
            )
        })
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int__long__int__int_>
    for std___cpp2rust_tuple_elements_5_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_5_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int__long__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_4__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_4__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_3__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_3__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_2__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__long__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__int__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int__long__int__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__int__long__int__int_ {}
impl std___cpp2rust_tuple_elements_2__long__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
        rest_2: LvalueRef<i32>,
        rest_3: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        std___cpp2rust_tuple_elements_3__int__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest_2).clone()),
            LvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_2__long__int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_3__int__int_,
    #[offset(8)]
    pub element: i64,
}
impl Upcast<std___cpp2rust_tuple_elements_3__int__int_>
    for std___cpp2rust_tuple_elements_2__long__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3__int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long__int__int_>
    for std___cpp2rust_tuple_elements_3__int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__long__int__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_>
    for std___cpp2rust_tuple_elements_2__long__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_4__int_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long__int__int_>
    for std___cpp2rust_tuple_elements_4__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_4__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_3__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_3__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_2__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__long__int__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_> for std___cpp2rust_tuple_elements_2__long__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_5_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long__int__int_>
    for std___cpp2rust_tuple_elements_5_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_5_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_4__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_4__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_3__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_3__int__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_2__long__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__long__int__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_2__long__int__int_ {}
impl std___cpp2rust_tuple_elements_3__int__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_4__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_3__int__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_4__int_,
    #[offset(4)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_> for std___cpp2rust_tuple_elements_3__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_4__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_3__int__int_>
    for std___cpp2rust_tuple_elements_4__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_4__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_3__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_3__int__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_> for std___cpp2rust_tuple_elements_3__int__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3__int__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_5_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_3__int__int_> for std___cpp2rust_tuple_elements_5_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_5_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_4__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_4__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_3__int__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_3__int__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_3__int__int_ {}
impl std___cpp2rust_tuple_elements_4__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_5_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_4__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_5_,
    #[offset(0)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_5_> for std___cpp2rust_tuple_elements_4__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_4__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_5_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_4__int_> for std___cpp2rust_tuple_elements_5_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_5_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_4__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_4__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_4__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_4__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_5_ {}
impl std___cpp2rust_tuple_elements_5_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_5_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_5_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest_2: LvalueRef<i32>,
        rest_3: RvalueRef<i64>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        std___cpp2rust_tuple_elements_1__int_ref__long_refref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest_2).clone()),
            RvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_tuple_elements_1__int_ref__long_refref_,
    #[offset(16)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__long_refref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long_refref_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>
    for std___cpp2rust_tuple_elements_2__long_refref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__int_ref__long_refref_,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__long_refref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__long_refref_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__int_ref__long_refref_,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__int_ref__long_refref_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_1__int_ref__long_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: RvalueRef<i64>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_2__long_refref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_1__int_ref__long_refref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_2__long_refref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_2__long_refref_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long_refref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>
    for std___cpp2rust_tuple_elements_2__long_refref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__int_ref__long_refref_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>
    for std___cpp2rust_tuple_elements_3_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__long_refref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__long_refref_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__int_ref__long_refref_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_1__int_ref__long_refref_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_2__long_refref_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_2__long_refref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_3_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_2__long_refref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i64>,
}
impl Upcast<std___cpp2rust_tuple_elements_3_> for std___cpp2rust_tuple_elements_2__long_refref_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long_refref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long_refref_> for std___cpp2rust_tuple_elements_3_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long_refref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__long_refref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_2__long_refref_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_2__long_refref_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_2__long_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest_2: LvalueRef<i32>,
        rest_3: RvalueRef<i64>,
        rest_4: LvalueRef<i32>,
        rest_5: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        let rest_4 = rest_4.as_pointer();
        let rest_5 = rest_5.as_pointer();
        std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest_2).clone()),
            RvalueRef::bind((rest_3).clone()),
            LvalueRef::bind((rest_4).clone()),
            LvalueRef::bind((rest_5).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(40)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_,
    #[offset(32)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3__int_ref__int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_3__int_ref__int_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_ref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_4__int_ref_> {
        (__p).map_non_null(|__p| {
            field_ptr!(
                field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base),
                __base
            )
        })
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_4__int_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_4__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_3__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_5_> {
        (__p).map_non_null(|__p| {
            field_ptr!(
                field_ptr!(
                    field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base),
                    __base
                ),
                __base
            )
        })
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_5_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_5_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_4__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_4__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_3__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_, __base)))
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest_2: RvalueRef<i64>,
        rest_3: LvalueRef<i32>,
        rest_4: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        let rest_4 = rest_4.as_pointer();
        std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest_2).clone()),
            LvalueRef::bind((rest_3).clone()),
            LvalueRef::bind((rest_4).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(32)]
pub struct std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
    #[offset(24)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3__int_ref__int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_3__int_ref__int_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_ref_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_4__int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_4__int_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_4__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_3__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_>
    for std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_5_> {
        (__p).map_non_null(|__p| {
            field_ptr!(
                field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base),
                __base
            )
        })
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_5_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_5_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_4__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_4__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_3__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_, __base)))
    }
}
impl std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i64>,
        rest_2: LvalueRef<i32>,
        rest_3: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest_2 = rest_2.as_pointer();
        let rest_3 = rest_3.as_pointer();
        std___cpp2rust_tuple_elements_3__int_ref__int_ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest_2).clone()),
            LvalueRef::bind((rest_3).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
    #[offset(16)]
    #[byte_size(8)]
    pub element: Ptr<i64>,
}
impl Upcast<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3__int_ref__int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_3__int_ref__int_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_ref_>
    for std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_4__int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_4__int_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_4__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_>
    for std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_5_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_5_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_5_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_4__int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_4__int_ref_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, element).write(({ (*_a0.upgrade().deref()).element.clone() }).clone());
    }
}
impl std___cpp2rust_tuple_elements_3__int_ref__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_4__int_ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_3__int_ref__int_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_4__int_ref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_4__int_ref_>
    for std___cpp2rust_tuple_elements_3__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_4__int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_4__int_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_4__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3__int_ref__int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_5_>
    for std___cpp2rust_tuple_elements_3__int_ref__int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_5_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_5_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_5_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_3__int_ref__int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_4__int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_4__int_ref_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_3__int_ref__int_ref_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_3__int_ref__int_ref_ {}
impl std___cpp2rust_tuple_elements_4__int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_5_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_4__int_ref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_5_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_5_> for std___cpp2rust_tuple_elements_4__int_ref_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_4__int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_5_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_4__int_ref_> for std___cpp2rust_tuple_elements_5_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_5_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_4__int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_4__int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_4__int_ref_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_4__int_ref_ {}
impl std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_2(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, element),
            RvalueRef::bind((first).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: std_unique_ptr_int__std_default_delete_int__,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_>
    for std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_,
        >,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_,
        >,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_, __base)))
    }
}
impl std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, element),
            RvalueRef::bind(field_ptr!(_a0, element)),
        );
    }
}
impl std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<i32>>,
        rest: LvalueRef<Const<i32>>,
    ) {
        let first = first.const_cast();
        let rest = rest.const_cast();
        std___cpp2rust_tuple_elements_1__const_int_ref_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            LvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__const_int_ref_,
    #[offset(8)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__const_int_ref_>
    for std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__const_int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_>
    for std___cpp2rust_tuple_elements_1__const_int_ref_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__const_int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__const_int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__const_int_ref_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_ {}
impl std___cpp2rust_tuple_elements_1__const_int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<i32>>,
    ) {
        let first = first.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__const_int_ref_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<i32>,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__const_int_ref_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__const_int_ref_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__const_int_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__const_int_ref_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__const_int_ref_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__const_int_ref_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__const_int_ref_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1__2_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1__2__3__4_ {}
thread_local!(
    pub static value_1: Value<usize> = Rc::new(RefCell::new(2));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_std_tuple_int__int__ {}
thread_local!(
    pub static value_2: Value<usize> = Rc::new(RefCell::new(1));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_std_tuple_long__ {}
thread_local!(
    pub static value_3: Value<usize> = Rc::new(RefCell::new(2));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_std_tuple_const_int_ref__const_int_ref__ {}
pub fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>,
) -> LvalueRef<f64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__std_basic_string_char__>,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_>,
) -> LvalueRef<Const<std___cpp2rust_ignore>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__double_>,
) -> LvalueRef<f64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_12(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_13(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_14(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_15(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_16(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_17(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__long_>,
) -> LvalueRef<i64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_18(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_19(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_20(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__long_refref_>,
) -> LvalueRef<i64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_21(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
    >,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_22(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_23(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_24(
    elements: LvalueRef<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_25(
    elements: LvalueRef<std___cpp2rust_tuple_elements_4__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_26(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__long__int__int_>,
) -> LvalueRef<i64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_27(
    elements: LvalueRef<std___cpp2rust_tuple_elements_4__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_28(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_,
    >,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_29(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_30(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_31(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_32(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_tuple__ {}
impl std_tuple__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
    }
}
impl Default for std_tuple__ {
    fn default() -> Self {
        { std_tuple__ {} }
    }
}
impl std_tuple_int__std_basic_string_char___double_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<i32>,
        values_1: Ptr<i8>,
        values_2: RvalueRef<f64>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_2 = values_2.as_pointer();
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            (values_1).clone(),
            RvalueRef::bind((values_2).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible)]
#[byte_size(48)]
pub struct std_tuple_int__std_basic_string_char___double_ {
    #[offset(0)]
    #[byte_size(48)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_,
}
impl std_tuple_int__std_basic_string_char___double_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_int__std_basic_string_char___double_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_::constructor_5(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
impl std_tuple_int__double__std_basic_string_char__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<f64>,
        values_2: RvalueRef<Vec<i8>>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.as_pointer();
        std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
            RvalueRef::bind((values_2).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible)]
#[byte_size(48)]
pub struct std_tuple_int__double__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(48)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__,
}
impl std_tuple_int__double__std_basic_string_char__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_int__double__std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__::constructor_5(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
impl std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<Vec<i8>>,
        values_2: LvalueRef<Const<std___cpp2rust_ignore>>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.const_cast();
        std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , LvalueRef::bind((values_0 ).clone() ), LvalueRef::bind((values_1 ).clone() ), LvalueRef::bind((values_2 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { #[offset(0)] #[byte_size(24)] pub __elements : std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ , }
impl std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {
    pub fn operator_assign_13_int_class_std_basic_string_char__double(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__std_basic_string_char___double_>,
    ) -> LvalueRef<std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ :: __assign_moved_20_int_class_std_basic_string_char__double_0_1_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1__2_ >::default() , )
        });
        return LvalueRef::bind((this).clone());
    }
    fn __assign_moved_20_int_class_std_basic_string_char__double_0_1_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__std_basic_string_char___double_>,
        mut _a1: std___cpp2rust_indices_0__1__2_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            let __rhs =
                (({ __cpp2rust_element_12(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer()
                    .read());
            ({ __cpp2rust_element_11(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            {
                match (
                    ({
                        __cpp2rust_element_9(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __elements),
                            __base
                        )))
                    })
                    .as_pointer(),
                    ({
                        __cpp2rust_element_10(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __elements),
                            __base
                        )))
                    })
                    .as_pointer(),
                ) {
                    (__tmp_0, __tmp_1) => {
                        __tmp_0.write(__tmp_1.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                    }
                };
                std___cpp2rust_ignore::operator_assign_1_double(
                    LvalueRef::bind(
                        ({
                            __cpp2rust_element_7(LvalueRef::bind(field_ptr!(
                                field_ptr!(field_ptr!(this, __elements), __base),
                                __base
                            )))
                        })
                        .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({
                            __cpp2rust_element_8(LvalueRef::bind(field_ptr!(
                                field_ptr!(field_ptr!(other, __elements), __base),
                                __base
                            )))
                        })
                        .as_pointer(),
                    ),
                )
            }
        };
    }
}
impl std_tuple_int_ref__int_ref_ {
    pub fn constructor_2_1(this: Ptr<Self>, values_0: LvalueRef<i32>, values_1: LvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int_ref__int_ref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_int_ref__int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
}
impl std_tuple_int_ref__int_ref_ {
    pub fn operator_assign_13_int_int(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__int_>,
    ) -> LvalueRef<std_tuple_int_ref__int_ref_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_int_ref__int_ref_::__assign_moved_20_int_int_0_1(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
                <std___cpp2rust_indices_0__1_>::default(),
            )
        });
        return LvalueRef::bind((this).clone());
    }
    fn __assign_moved_20_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            let __rhs =
                (({ __cpp2rust_element_16(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer()
                    .read());
            ({ __cpp2rust_element_15(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            let __rhs = (({
                __cpp2rust_element_14(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .as_pointer()
            .read());
            ({
                __cpp2rust_element_13(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
}
impl std_tuple_int__int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: LvalueRef<i32>, values_1: LvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
    }
}
impl std_tuple_int__int_ {
    pub fn constructor_3_2(this: Ptr<Self>, values_0: RvalueRef<i32>, values_1: RvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__int__int_::constructor_2_2(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__int_,
}
impl std_tuple_int__int_ {
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_tuple_int__int_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_int__int_::__swap_21_0_1(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
                <std___cpp2rust_indices_0__1_>::default(),
            )
        });
    }
    fn __swap_21_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            swap(
                (({ __cpp2rust_element_16(LvalueRef::bind(field_ptr!(this, __elements))) })
                    .as_pointer())
                .bind_lvalue(),
                (({ __cpp2rust_element_16(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer())
                .bind_lvalue(),
            );
            swap(
                (({
                    __cpp2rust_element_14(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __elements),
                        __base
                    )))
                })
                .as_pointer())
                .bind_lvalue(),
                (({
                    __cpp2rust_element_14(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __elements),
                        __base
                    )))
                })
                .as_pointer())
                .bind_lvalue(),
            )
        };
    }
}
impl std_tuple_long_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<i64>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__long_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_long_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__long_,
}
impl std_tuple_int__int__long__int__int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
        values_2: RvalueRef<i64>,
        values_3: LvalueRef<i32>,
        values_4: LvalueRef<i32>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.as_pointer();
        let values_3 = values_3.as_pointer();
        let values_4 = values_4.as_pointer();
        std___cpp2rust_tuple_elements_0__int__int__long__int__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
            RvalueRef::bind((values_2).clone()),
            LvalueRef::bind((values_3).clone()),
            LvalueRef::bind((values_4).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std_tuple_int__int__long__int__int_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __elements: std___cpp2rust_tuple_elements_0__int__int__long__int__int_,
}
impl std_tuple_int_ref__int_ref__long_refref_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
        values_2: RvalueRef<i64>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.as_pointer();
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
            RvalueRef::bind((values_2).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(24)]
pub struct std_tuple_int_ref__int_ref__long_refref_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_,
}
impl std_tuple_int_ref__int_ref__long_refref_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_int_ref__int_ref__long_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_::constructor_5(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
impl std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
        values_2: RvalueRef<i64>,
        values_3: LvalueRef<i32>,
        values_4: LvalueRef<i32>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        let values_2 = values_2.as_pointer();
        let values_3 = values_3.as_pointer();
        let values_4 = values_4.as_pointer();
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , LvalueRef::bind((values_0 ).clone() ), LvalueRef::bind((values_1 ).clone() ), RvalueRef::bind((values_2 ).clone() ), LvalueRef::bind((values_3 ).clone() ), LvalueRef::bind((values_4 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(40)]
pub struct std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __elements:
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
}
impl std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_::constructor_5(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
}
impl std_tuple_std_unique_ptr_int__std_default_delete_int____int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values_0 ).clone() ), RvalueRef::bind((values_1 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_tuple_std_unique_ptr_int__std_default_delete_int____int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements:
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_,
}
impl std_tuple_std_unique_ptr_int__std_default_delete_int____int_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int____int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_::constructor_5(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
}
impl std_tuple_const_int_ref__const_int_ref_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        values_0: LvalueRef<Const<i32>>,
        values_1: LvalueRef<Const<i32>>,
    ) {
        let values_0 = values_0.const_cast();
        let values_1 = values_1.const_cast();
        std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_tuple_const_int_ref__const_int_ref_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __elements: std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_,
}
pub fn get_33(t: LvalueRef<std_tuple_int__double__std_basic_string_char__>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_4(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_34(t: LvalueRef<std_tuple_int__double__std_basic_string_char__>) -> LvalueRef<f64> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_5(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_35(t: LvalueRef<std_tuple_int__double__std_basic_string_char__>) -> LvalueRef<Vec<i8>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_6(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_36(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_16(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_37(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_14(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_38(t: LvalueRef<std_tuple_int_ref__int_ref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_15(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_39(t: LvalueRef<std_tuple_int_ref__int_ref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_13(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_40(t: LvalueRef<std_tuple_int_ref__int_ref__long_refref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_18(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_41(t: LvalueRef<std_tuple_int_ref__int_ref__long_refref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_19(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_42(t: LvalueRef<std_tuple_int_ref__int_ref__long_refref_>) -> LvalueRef<i64> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_20(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_43(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_21(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_44(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_22(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_45(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i64> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_23(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_46(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_24(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(field_ptr!(t, __elements), __base), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_47(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_25(LvalueRef::bind(field_ptr!(
                field_ptr!(
                    field_ptr!(field_ptr!(field_ptr!(t, __elements), __base), __base),
                    __base
                ),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_48(t: LvalueRef<std_tuple_int__int__long__int__int_>) -> LvalueRef<i64> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_26(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_49(t: LvalueRef<std_tuple_int__int__long__int__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_27(LvalueRef::bind(field_ptr!(
                field_ptr!(
                    field_ptr!(field_ptr!(field_ptr!(t, __elements), __base), __base),
                    __base
                ),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_50(
    t: LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int____int_>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_28(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_51(t: LvalueRef<Const<std_tuple_int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_30(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_52(t: LvalueRef<Const<std_tuple_int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_29(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_53(
    t: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_31(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_54(
    t: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_32(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_55(t: RvalueRef<std_tuple_int__double__std_basic_string_char__>) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_4(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_56(t: RvalueRef<std_tuple_int__double__std_basic_string_char__>) -> RvalueRef<f64> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_5(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_57(t: RvalueRef<std_tuple_int__double__std_basic_string_char__>) -> RvalueRef<Vec<i8>> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_6(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_58(t: RvalueRef<std_tuple_long_>) -> RvalueRef<i64> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_17(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_59(
    t: LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int____int_>,
) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_14(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_ignore {}
impl std___cpp2rust_ignore {
    pub fn operator_assign_1_double(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<f64>>,
    ) -> LvalueRef<Const<std___cpp2rust_ignore>> {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return LvalueRef::bind((this).clone());
    }
}
thread_local!(
    pub static ignore_60: Value<std___cpp2rust_ignore> =
        Rc::new(RefCell::new(<std___cpp2rust_ignore>::default()));
);
pub fn make_tuple_61(
    __return: Ptr<std_tuple_int__double__std_basic_string_char__>,
    values_0: RvalueRef<i32>,
    values_1: RvalueRef<f64>,
    values_2: RvalueRef<Vec<i8>>,
) {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    let values_2 = values_2.as_pointer();
    std_tuple_int__double__std_basic_string_char__::constructor_3_1(
        __return.clone(),
        RvalueRef::bind((values_0).clone()),
        RvalueRef::bind((values_1).clone()),
        RvalueRef::bind((values_2).clone()),
    );
    return;
}
pub fn make_tuple_62(values_0: LvalueRef<i32>, values_1: LvalueRef<i32>) -> std_tuple_int__int_ {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    return {
        let __v: Value<std_tuple_int__int_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int__int_::constructor_3_1(
            __v.as_pointer(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_tuple_63(values: RvalueRef<i64>) -> std_tuple_long_ {
    let values = values.as_pointer();
    return {
        let __v: Value<std_tuple_long_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_long_::constructor_3_1(__v.as_pointer(), RvalueRef::bind((values).clone()));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_tuple_64(values_0: RvalueRef<i32>, values_1: RvalueRef<i32>) -> std_tuple_int__int_ {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    return {
        let __v: Value<std_tuple_int__int_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int__int_::constructor_3_2(
            __v.as_pointer(),
            RvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_as_tuple_65(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<i32>,
) -> std_tuple_int_ref__int_ref_ {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    return {
        let __v: Value<std_tuple_int_ref__int_ref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_ref__int_ref_::constructor_2_1(
            __v.as_pointer(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_as_tuple_66(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<i32>,
    values_2: RvalueRef<i64>,
) -> std_tuple_int_ref__int_ref__long_refref_ {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    let values_2 = values_2.as_pointer();
    return {
        let __v: Value<std_tuple_int_ref__int_ref__long_refref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_ref__int_ref__long_refref_::constructor_3_1(
            __v.as_pointer(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
            RvalueRef::bind((values_2).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn forward_as_tuple_67(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<i32>,
    values_2: RvalueRef<i64>,
    values_3: LvalueRef<i32>,
    values_4: LvalueRef<i32>,
) -> std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    let values_2 = values_2.as_pointer();
    let values_3 = values_3.as_pointer();
    let values_4 = values_4.as_pointer();
    return {
        let __v: Value<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_::constructor_3_1(
            __v.as_pointer(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
            RvalueRef::bind((values_2).clone()),
            LvalueRef::bind((values_3).clone()),
            LvalueRef::bind((values_4).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn tie_68(
    values_0: LvalueRef<i32>,
    values_1: LvalueRef<Vec<i8>>,
    values_2: LvalueRef<Const<std___cpp2rust_ignore>>,
) -> std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    let values_2 = values_2.const_cast();
    return {
        let __v: Value<
            std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::constructor_2_1(__v.as_pointer(), LvalueRef::bind((values_0 ).clone() ), LvalueRef::bind((values_1 ).clone() ), LvalueRef::bind((values_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn tie_69(values_0: LvalueRef<i32>, values_1: LvalueRef<i32>) -> std_tuple_int_ref__int_ref_ {
    let values_0 = values_0.as_pointer();
    let values_1 = values_1.as_pointer();
    return {
        let __v: Value<std_tuple_int_ref__int_ref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_ref__int_ref_::constructor_2_1(
            __v.as_pointer(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn tie_70(
    values_0: LvalueRef<Const<i32>>,
    values_1: LvalueRef<Const<i32>>,
) -> std_tuple_const_int_ref__const_int_ref_ {
    let values_0 = values_0.const_cast();
    let values_1 = values_1.const_cast();
    return {
        let __v: Value<std_tuple_const_int_ref__const_int_ref_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_const_int_ref__const_int_ref_::constructor_2_1(
            __v.as_pointer(),
            LvalueRef::bind((values_0).clone()),
            LvalueRef::bind((values_1).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn __cpp2rust_cat_71(
    done: RvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
    mut _a1: std___cpp2rust_indices_0__1__2__3__4_,
) -> std_tuple_int__int__long__int__int_ {
    let done = done.as_pointer();
    return {
        let __v: Value<std_tuple_int__int__long__int__int_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int__int__long__int__int_::constructor_3_1(
            __v.as_pointer(),
            LvalueRef::bind(({ get_43(LvalueRef::bind((done).clone())) }).as_pointer()),
            LvalueRef::bind(({ get_44(LvalueRef::bind((done).clone())) }).as_pointer()),
            RvalueRef::bind(({ get_45(LvalueRef::bind((done).clone())) }).as_pointer()),
            LvalueRef::bind(({ get_46(LvalueRef::bind((done).clone())) }).as_pointer()),
            LvalueRef::bind(({ get_47(LvalueRef::bind((done).clone())) }).as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn __cpp2rust_cat_72(
    done: RvalueRef<std_tuple__>,
    mut is: std___cpp2rust_indices__,
    next: LvalueRef<std_tuple_int__int_>,
    rest_3: RvalueRef<std_tuple_long_>,
    rest_4: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = done.as_pointer();
    let next = next.as_pointer();
    let rest_3 = rest_3.as_pointer();
    let rest_4 = rest_4.as_pointer();
    return ({
        __cpp2rust_cat_next_73(
            RvalueRef::bind((done).clone()),
            is,
            <std___cpp2rust_indices_0__1_>::default(),
            LvalueRef::bind((next).clone()),
            RvalueRef::bind((rest_3).clone()),
            LvalueRef::bind((rest_4).clone()),
        )
    });
}
pub fn __cpp2rust_cat_74(
    done: RvalueRef<std_tuple_int_ref__int_ref_>,
    mut is: std___cpp2rust_indices_0__1_,
    next: RvalueRef<std_tuple_long_>,
    rest: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = done.as_pointer();
    let next = next.as_pointer();
    let rest = rest.as_pointer();
    return ({
        __cpp2rust_cat_next_75(
            RvalueRef::bind((done).clone()),
            is,
            <std___cpp2rust_indices_0_>::default(),
            RvalueRef::bind((next).clone()),
            LvalueRef::bind((rest).clone()),
        )
    });
}
pub fn __cpp2rust_cat_76(
    done: RvalueRef<std_tuple_int_ref__int_ref__long_refref_>,
    mut is: std___cpp2rust_indices_0__1__2_,
    next: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = done.as_pointer();
    let next = next.as_pointer();
    return ({
        __cpp2rust_cat_next_77(
            RvalueRef::bind((done).clone()),
            is,
            <std___cpp2rust_indices_0__1_>::default(),
            LvalueRef::bind((next).clone()),
        )
    });
}
pub fn __cpp2rust_cat_next_73(
    done: RvalueRef<std_tuple__>,
    mut _a1: std___cpp2rust_indices__,
    mut _a2: std___cpp2rust_indices_0__1_,
    next: LvalueRef<std_tuple_int__int_>,
    rest_4: RvalueRef<std_tuple_long_>,
    rest_5: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = done.as_pointer();
    let next = next.as_pointer();
    let rest_4 = rest_4.as_pointer();
    let rest_5 = rest_5.as_pointer();
    return {
        temporary!(__tmp_2: Value<std_tuple_int_ref__int_ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new(
                    ({
                        forward_as_tuple_65(
                            LvalueRef::bind(
                                ({ get_36(LvalueRef::bind((next).clone())) }).as_pointer(),
                            ),
                            LvalueRef::bind(
                                ({ get_37(LvalueRef::bind((next).clone())) }).as_pointer(),
                            ),
                        )
                    })
                ))
            );
            __cpp2rust_cat_74(
                RvalueRef::bind(__tmp_2.as_pointer()),
                <std___cpp2rust_indices_0__1_>::default(),
                RvalueRef::bind((rest_4).clone()),
                LvalueRef::bind((rest_5).clone()),
            )
        })
    };
}
pub fn __cpp2rust_cat_next_75(
    done: RvalueRef<std_tuple_int_ref__int_ref_>,
    mut _a1: std___cpp2rust_indices_0__1_,
    mut _a2: std___cpp2rust_indices_0_,
    next: RvalueRef<std_tuple_long_>,
    rest: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = done.as_pointer();
    let next = next.as_pointer();
    let rest = rest.as_pointer();
    return {
        temporary!(__tmp_3: Value<std_tuple_int_ref__int_ref__long_refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_3 = Rc::new(RefCell::new(
                    ({
                        forward_as_tuple_66(
                            LvalueRef::bind(
                                ({ get_38(LvalueRef::bind((done).clone())) }).as_pointer(),
                            ),
                            LvalueRef::bind(
                                ({ get_39(LvalueRef::bind((done).clone())) }).as_pointer(),
                            ),
                            RvalueRef::bind(
                                ({ get_58(RvalueRef::bind((next).clone())) }).as_pointer(),
                            ),
                        )
                    })
                ))
            );
            __cpp2rust_cat_76(
                RvalueRef::bind(__tmp_3.as_pointer()),
                <std___cpp2rust_indices_0__1__2_>::default(),
                LvalueRef::bind((rest).clone()),
            )
        })
    };
}
pub fn __cpp2rust_cat_next_77(
    done: RvalueRef<std_tuple_int_ref__int_ref__long_refref_>,
    mut _a1: std___cpp2rust_indices_0__1__2_,
    mut _a2: std___cpp2rust_indices_0__1_,
    next: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = done.as_pointer();
    let next = next.as_pointer();
    return {
        temporary!(__tmp_4: Value<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new(
                    ({
                        forward_as_tuple_67(
                            LvalueRef::bind(
                                ({ get_40(LvalueRef::bind((done).clone())) }).as_pointer(),
                            ),
                            LvalueRef::bind(
                                ({ get_41(LvalueRef::bind((done).clone())) }).as_pointer(),
                            ),
                            RvalueRef::bind(
                                ({ get_42(LvalueRef::bind((done).clone())) }).as_pointer(),
                            ),
                            LvalueRef::bind(
                                ({ get_36(LvalueRef::bind((next).clone())) }).as_pointer(),
                            ),
                            LvalueRef::bind(
                                ({ get_37(LvalueRef::bind((next).clone())) }).as_pointer(),
                            ),
                        )
                    })
                ))
            );
            __cpp2rust_cat_71(
                RvalueRef::bind(__tmp_4.as_pointer()),
                <std___cpp2rust_indices_0__1__2__3__4_>::default(),
            )
        })
    };
}
pub fn tuple_cat_78(
    tuples_0: LvalueRef<std_tuple_int__int_>,
    tuples_1: RvalueRef<std_tuple_long_>,
    tuples_2: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let tuples_0 = tuples_0.as_pointer();
    let tuples_1 = tuples_1.as_pointer();
    let tuples_2 = tuples_2.as_pointer();
    return {
        temporary!(__tmp_5: Value<std_tuple__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_5 = Rc::new(RefCell::new(<std_tuple__>::default())));
            __cpp2rust_cat_72(
                RvalueRef::bind(__tmp_5.as_pointer()),
                <std___cpp2rust_indices__>::default(),
                LvalueRef::bind((tuples_0).clone()),
                RvalueRef::bind((tuples_1).clone()),
                LvalueRef::bind((tuples_2).clone()),
            )
        })
    };
}
pub fn __cpp2rust_apply_79(
    f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    t: LvalueRef<std_tuple_int__int_>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> i32 {
    let f = f.as_pointer();
    let t = t.as_pointer();
    return ({
        __invoke_0(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_36(LvalueRef::bind((t).clone())) }).as_pointer()),
            LvalueRef::bind(({ get_37(LvalueRef::bind((t).clone())) }).as_pointer()),
        )
    });
}
pub fn apply_80(
    f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    t: LvalueRef<std_tuple_int__int_>,
) -> i32 {
    let f = f.as_pointer();
    let t = t.as_pointer();
    return ({
        __cpp2rust_apply_79(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    });
}
pub fn __cpp2rust_make_from_tuple_81(
    t: LvalueRef<std_tuple_int__int_>,
    mut _a1: std___cpp2rust_indices_0__1_,
) -> Pt {
    let t = t.as_pointer();
    return {
        let __v: Value<Pt> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Pt::constructor_1(
            __v.as_pointer(),
            (({ get_36(LvalueRef::bind((t).clone())) })
                .as_pointer()
                .read()),
            (({ get_37(LvalueRef::bind((t).clone())) })
                .as_pointer()
                .read()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_from_tuple_82(t: LvalueRef<std_tuple_int__int_>) -> Pt {
    let t = t.as_pointer();
    return ({
        __cpp2rust_make_from_tuple_81(
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    });
}
pub fn __cpp2rust_tuple_equal_83(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            (({ get_51(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        } == {
            (({ get_51(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        }) && ({
            __cpp2rust_tuple_equal_84(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_equal_84(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            (({ get_52(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        } == {
            (({ get_52(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        }) && ({
            __cpp2rust_tuple_equal_85(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_equal_85(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_less_86(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            (({ get_51(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        } < {
            (({ get_51(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        }) || ((!({
            (({ get_51(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        } < {
            (({ get_51(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        })) && ({
            __cpp2rust_tuple_less_87(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_less_87(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            (({ get_52(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        } < {
            (({ get_52(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        }) || ((!({
            (({ get_52(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        } < {
            (({ get_52(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        })) && ({
            __cpp2rust_tuple_less_88(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_less_88(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_less_89(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            (({ get_53(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        } < {
            (({ get_53(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        }) || ((!({
            (({ get_53(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        } < {
            (({ get_53(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        })) && ({
            __cpp2rust_tuple_less_90(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_less_90(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            (({ get_54(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        } < {
            (({ get_54(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        }) || ((!({
            (({ get_54(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        } < {
            (({ get_54(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        })) && ({
            __cpp2rust_tuple_less_91(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_less_91(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_eq_92(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_tuple_equal_83(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_ne_93(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_92(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn operator_lt_94(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_tuple_less_86(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_lt_95(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_tuple_less_89(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn swap_96(a: LvalueRef<std_tuple_int__int_>, b: LvalueRef<std_tuple_int__int_>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({ std_tuple_int__int_::swap(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.data_.pointer_.clone())).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
pub fn operator_eq_97(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn make_unique_98(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc((args.read())),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Pt {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Pt {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(this, x).write(x);
        field!(this, y).write(y);
    }
}
pub fn mk_99(__return: Ptr<std_tuple_int__std_basic_string_char___double_>) {
    {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_int__std_basic_string_char___double_::constructor_3_1(
            __return.clone(),
            RvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(1)))),
            Ptr::<i8>::from_string_literal(b"one"),
            RvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(1.5_f64)))),
        )
    };
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(t, (std_tuple_int__double__std_basic_string_char__), |t| {
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_8 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_9 = Rc::new(RefCell::new(2.5_f64)));
            temporary!(
                __tmp_10 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            make_tuple_61(
                t.clone(),
                RvalueRef::bind(__tmp_8.as_pointer()),
                RvalueRef::bind(__tmp_9.as_pointer()),
                RvalueRef::bind(__tmp_10.as_pointer()),
            )
        })
    });
    printf!(
        b"%d %g %s\n",
        (({ get_33(LvalueRef::bind(t.as_pointer()),) })
            .as_pointer()
            .read()),
        (({ get_34(LvalueRef::bind(t.as_pointer()),) })
            .as_pointer()
            .read()),
        (({ get_35(LvalueRef::bind(t.as_pointer()),) })
            .as_pointer()
            .decay())
    );
    ({ get_33(LvalueRef::bind(t.as_pointer())) })
        .as_pointer()
        .write(7);
    let __decomp_100: Value<std_tuple_int__double__std_basic_string_char__> =
        Rc::new(RefCell::new((*t.borrow()).clone()));
    let _dtor___decomp_100 = DestroyGuard::new(&__decomp_100);
    let a: Ptr<i32> = ({ get_55(RvalueRef::bind(__decomp_100.as_pointer())) }).as_pointer();
    let b: Ptr<f64> = ({ get_56(RvalueRef::bind(__decomp_100.as_pointer())) }).as_pointer();
    let c: Ptr<Vec<i8>> = ({ get_57(RvalueRef::bind(__decomp_100.as_pointer())) }).as_pointer();
    printf!(b"%d %g %s\n", (a.read()), (b.read()), (c.decay()));
    let i: Value<i32> = Rc::new(RefCell::new(0_i32));
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_11: Value<std_tuple_int__std_basic_string_char___double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_11, ({ mk_99(__tmp_11.as_pointer(),) }));
            std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ :: operator_assign_13_int_class_std_basic_string_char__double ( LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(( { tie_68 ( LvalueRef ::bind ( i .as_pointer() ) , LvalueRef ::bind ( s .as_pointer() ) , LvalueRef ::bind ( ignore_60.with(|v| v.as_pointer()) ) , ) } ) )))) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , )
        })
    };
    printf!(b"%d %s\n", (*i.borrow()), (s.decay()));
    let p: Value<i32> = Rc::new(RefCell::new(1));
    let q: Value<i32> = Rc::new(RefCell::new(2));
    {
        temporary!(__tmp_13: Value<std_tuple_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<std_tuple_int_ref__int_ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_13 = Rc::new(RefCell::new(
                    ({
                        make_tuple_62(
                            LvalueRef::bind(q.as_pointer()),
                            LvalueRef::bind(p.as_pointer()),
                        )
                    })
                ))
            );
            std_tuple_int_ref__int_ref_::operator_assign_13_int_int(
                LvalueRef::bind(temporary!(
                    __tmp_14 = Rc::new(RefCell::new(
                        ({
                            tie_69(
                                LvalueRef::bind(p.as_pointer()),
                                LvalueRef::bind(q.as_pointer()),
                            )
                        })
                    ))
                )),
                RvalueRef::bind(__tmp_13.as_pointer()),
            )
        })
    };
    printf!(b"%d %d\n", (*p.borrow()), (*q.borrow()));
    object!(u, (std_tuple_int__int_), |u| {
        temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_int__int_::constructor_3_2(
            u.clone(),
            RvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(1)))),
            RvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(2)))),
        )
    });
    object!(v, (std_tuple_int__int_), |v| {
        temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_int__int_::constructor_3_2(
            v.clone(),
            RvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(1)))),
            RvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(3)))),
        )
    });
    printf!(
        b"%d%d%d %zu\n",
        ((operator_lt_94(
            LvalueRef::bind(u.as_pointer()),
            LvalueRef::bind(v.as_pointer()),
        )) as i32),
        ((operator_eq_92(
            LvalueRef::bind(u.as_pointer()),
            LvalueRef::bind(v.as_pointer()),
        )) as i32),
        ((operator_ne_93(
            LvalueRef::bind(u.as_pointer()),
            LvalueRef::bind(v.as_pointer()),
        )) as i32),
        (2 as usize)
    );
    let w: Value<std_tuple_int__int__long__int__int_> = Rc::new(RefCell::new({
        temporary!(__tmp_20: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<std_tuple_long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_19 = Rc::new(RefCell::new(
                    ({
                        temporary!(__tmp_20 = Rc::new(RefCell::new(9_i64)));
                        make_tuple_63(RvalueRef::bind(__tmp_20.as_pointer()))
                    })
                ))
            );
            tuple_cat_78(
                LvalueRef::bind(u.as_pointer()),
                RvalueRef::bind(__tmp_19.as_pointer()),
                LvalueRef::bind(v.as_pointer()),
            )
        })
    }));
    printf!(
        b"%ld %d\n",
        (({ get_48(LvalueRef::bind(w.as_pointer()),) })
            .as_pointer()
            .read()),
        (({ get_49(LvalueRef::bind(w.as_pointer()),) })
            .as_pointer()
            .read())
    );
    {
        temporary!(__tmp_21: Value<FnPtr<fn(i32 ,i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_21 = Rc::new(RefCell::new(FnPtr::<fn(i32, i32) -> i32>::new(
                        |mut x: i32, mut y: i32| -> i32 {
                            {
                                return ((x * 10) + y);
                            }
                        }
                    )))
                );
                apply_80(
                    RvalueRef::bind(__tmp_21.as_pointer()),
                    LvalueRef::bind(v.as_pointer()),
                )
            })
        )
    };
    let mut pt: Pt = ({ make_from_tuple_82(LvalueRef::bind(v.as_pointer())) });
    printf!(b"%d\n", pt.y);
    object!(
        up,
        (std_tuple_std_unique_ptr_int__std_default_delete_int____int_),
        |up| {
            temporary!(__tmp_23: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_22: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_24: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_tuple_std_unique_ptr_int__std_default_delete_int____int_::constructor_3_1(
                up.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_22,
                    ({
                        temporary!(__tmp_23 = Rc::new(RefCell::new(3)));
                        make_unique_98(
                            __tmp_22.as_pointer(),
                            RvalueRef::bind(__tmp_23.as_pointer()),
                        )
                    })
                )),
                RvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(4)))),
            )
        }
    );
    object!(
        uq,
        std_tuple_std_unique_ptr_int__std_default_delete_int____int_::constructor_5(
            RvalueRef::bind(up.as_pointer())
        )
    );
    printf!(
        b"%d %d\n",
        (({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                ({ get_50(LvalueRef::bind(uq.as_pointer())) }).as_pointer(),
            ))
        })
        .as_pointer()
        .read()),
        ((operator_eq_97(
            LvalueRef::bind(({ get_50(LvalueRef::bind(up.as_pointer()),) }).as_pointer()),
            Ptr::<()>::null().to_any(),
        )) as i32)
    );
    printf!(
        b"%d\n",
        (({ get_59(LvalueRef::bind(uq.as_pointer()),) })
            .as_pointer()
            .read())
    );
    let m: Value<Map<std_tuple_int__int_, (Value<std_tuple_int__int_>, Value<i32>)>> =
        Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    {
        temporary!(__tmp_27: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<std_tuple_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_26,
            std_tuple_int__int_::constructor_3_2(
                __tmp_26.as_pointer(),
                RvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(1)))),
                RvalueRef::bind(temporary!(__tmp_28 = Rc::new(RefCell::new(2))))
            )
        ),)
        {
            (__tmp_25,) => ({ (*m.borrow_mut()).subscript_move((__tmp_25), || 0_i32) }),
        }
        .write(3)
    };
    {
        temporary!(__tmp_31: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<std_tuple_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_30 = Rc::new(RefCell::new(
                ({
                    temporary!(__tmp_31 = Rc::new(RefCell::new(0)));
                    temporary!(__tmp_32 = Rc::new(RefCell::new(5)));
                    make_tuple_64(
                        RvalueRef::bind(__tmp_31.as_pointer()),
                        RvalueRef::bind(__tmp_32.as_pointer()),
                    )
                })
            ))
        ),)
        {
            (__tmp_29,) => ({ (*m.borrow_mut()).subscript_move((__tmp_29), || 0_i32) }),
        }
        .write(4)
    };
    {
        let __begin1: Value<BidirectionalIterator<(Value<std_tuple_int__int_>, Value<i32>)>> =
            Rc::new(RefCell::new(Map::begin((m.as_pointer()))));
        let __end1: Value<BidirectionalIterator<(Value<std_tuple_int__int_>, Value<i32>)>> =
            Rc::new(RefCell::new(Map::end((m.as_pointer()))));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let __decomp_101: Ptr<(Value<std_tuple_int__int_>, Value<i32>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            let k: Ptr<std_tuple_int__int_> = ({
                (*__decomp_101.upgrade().deref())
                    .get_value::<0>()
                    .as_pointer()
            });
            let x: Ptr<i32> = ({
                (*__decomp_101.upgrade().deref())
                    .get_value::<1>()
                    .as_pointer()
            });
            printf!(
                b"%d:%d ",
                (({ get_51(LvalueRef::bind((k).clone()),) })
                    .const_cast()
                    .read()),
                (x.read())
            );
        }
    }
    ({
        swap_96(
            LvalueRef::bind(u.as_pointer()),
            LvalueRef::bind(v.as_pointer()),
        )
    });
    printf!(
        b"%d\n",
        (({ get_37(LvalueRef::bind(u.as_pointer()),) })
            .as_pointer()
            .read())
    );
    let lt: Value<FnPtr<fn(LvalueRef<Const<Pt>>, LvalueRef<Const<Pt>>) -> bool>> = Rc::new(
        RefCell::new(FnPtr::<
            fn(LvalueRef<Const<Pt>>, LvalueRef<Const<Pt>>) -> bool,
        >::new(
            |a: LvalueRef<Const<Pt>>, b: LvalueRef<Const<Pt>>| -> bool {
                {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return {
                        temporary!(__tmp_33: Value<std_tuple_const_int_ref__const_int_ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_34: Value<std_tuple_const_int_ref__const_int_ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            temporary!(
                                __tmp_33 = Rc::new(RefCell::new(
                                    ({
                                        tie_70(
                                            LvalueRef::bind(field_ptr!(a, x)),
                                            LvalueRef::bind(field_ptr!(a, y)),
                                        )
                                    })
                                ))
                            );
                            temporary!(
                                __tmp_34 = Rc::new(RefCell::new(
                                    ({
                                        tie_70(
                                            LvalueRef::bind(field_ptr!(b, x)),
                                            LvalueRef::bind(field_ptr!(b, y)),
                                        )
                                    })
                                ))
                            );
                            operator_lt_95(
                                LvalueRef::bind(__tmp_33.as_pointer()),
                                LvalueRef::bind(__tmp_34.as_pointer()),
                            )
                        })
                    };
                }
            },
        )),
    );
    {
        temporary!(__tmp_35: Value<Pt > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<Pt > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (({
                temporary!(__tmp_35, Pt::constructor_1(__tmp_35.as_pointer(), 1, 2));
                temporary!(__tmp_36, Pt::constructor_1(__tmp_36.as_pointer(), 1, 3));
                (*lt.borrow()).call(
                    LvalueRef::bind(__tmp_35.as_pointer()),
                    LvalueRef::bind(__tmp_36.as_pointer()),
                )
            }) as i32)
        )
    };
    return 0;
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_tuple_int__int_
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ operator_lt_94(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_tuple_int__int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()));
    }
}
impl CopyAssignable for std_tuple_const_int_ref__const_int_ref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_int_ref__const_int_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_const_int_ref__const_int_ref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_const_int_ref__const_int_ref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__double__std_basic_string_char__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__double__std_basic_string_char__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__double__std_basic_string_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__double__std_basic_string_char__::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__int__long__int__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__long__int__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__int__long__int__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__int__long__int__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int__std_basic_string_char___double_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__std_basic_string_char___double_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__std_basic_string_char___double_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__std_basic_string_char___double_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ref__int_ref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ref__int_ref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ref__int_ref__long_refref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref__long_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ref__int_ref__long_refref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref__long_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_long_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_long_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_long_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_long_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_unique_ptr_int__std_default_delete_int____int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_unique_ptr_int__std_default_delete_int____int_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_std_unique_ptr_int__std_default_delete_int____int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_unique_ptr_int__std_default_delete_int____int_::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = value_1.with(|_| ());
    let _ = value_2.with(|_| ());
    let _ = value_3.with(|_| ());
    let _ = ignore_60.with(|_| ());
}
