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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_tuple_int__int__ {}
impl std_less_std_tuple_int__int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_tuple_int__int_>>,
        b: LvalueRef<Const<std_tuple_int__int_>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ operator_lt_1(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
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
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__std_basic_string_char___double_::constructor_7(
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
    pub fn constructor_7(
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
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__double__std_basic_string_char__::constructor_7(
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
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_2__std_basic_string_char__::constructor_7(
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
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_2__std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element)
            .write(field!(_a0, element).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: LvalueRef<i32 >, rest_2: LvalueRef<Vec<i8> >, rest_3: LvalueRef<Const<std___cpp2rust_ignore >>, ) { let first = first.as_pointer(); let rest_2 = rest_2.as_pointer(); let rest_3 = rest_3.const_cast(); std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::constructor_2_1(field_ptr!(this, __base), tag , LvalueRef::bind((rest_2 ).clone() ), LvalueRef::bind((rest_3 ).clone() )) ;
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
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__int_ref__long_refref_::constructor_7(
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
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_2__long_refref_::constructor_7(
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
    pub fn constructor_7(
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
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_::constructor_7(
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
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_::constructor_7(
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
    pub fn constructor_7(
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
    pub fn constructor_7(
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
libcc2rs::shared_static!(
    pub static value_2: Value<usize> = Rc::new(RefCell::new(2));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_std_tuple_int__int__ {}
libcc2rs::shared_static!(
    pub static value_3: Value<usize> = Rc::new(RefCell::new(1));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_std_tuple_long__ {}
libcc2rs::shared_static!(
    pub static value_4: Value<usize> = Rc::new(RefCell::new(2));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_std_tuple_const_int_ref__const_int_ref__ {}
pub fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__double__std_basic_string_char__>,
) -> LvalueRef<f64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__std_basic_string_char__>,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__const_std___cpp2rust_ignore_ref_>,
) -> LvalueRef<Const<std___cpp2rust_ignore>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__double_>,
) -> LvalueRef<f64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std_basic_string_char___double_>,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_12(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ >,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_13(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_14(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_15(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_16(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_17(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_18(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__long_>,
) -> LvalueRef<i64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_19(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_20(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_21(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__long_refref_>,
) -> LvalueRef<i64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_22(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_,
    >,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_23(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_24(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_25(
    elements: LvalueRef<std___cpp2rust_tuple_elements_3__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_26(
    elements: LvalueRef<std___cpp2rust_tuple_elements_4__int_ref_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_27(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__long__int__int_>,
) -> LvalueRef<i64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_28(
    elements: LvalueRef<std___cpp2rust_tuple_elements_4__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_29(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_,
    >,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_30(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_31(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__int__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_32(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__const_int_ref__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind((elements.with(|__s| __s.element.clone())).clone());
}
pub fn __cpp2rust_element_33(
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
        std___cpp2rust_tuple_elements_0__int__std_basic_string_char___double_::constructor_7(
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
        std___cpp2rust_tuple_elements_0__int__double__std_basic_string_char__::constructor_7(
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
    pub fn operator_assign_20_int_class_std_basic_string_char__double(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__std_basic_string_char___double_>,
    ) -> LvalueRef<std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_::__assign_moved_29_int_class_std_basic_string_char__double_0_1_2 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1__2_ >::default() , )
        });
        return LvalueRef::bind((this).clone());
    }
    fn __assign_moved_29_int_class_std_basic_string_char__double_0_1_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__std_basic_string_char___double_>,
        mut _a1: std___cpp2rust_indices_0__1__2_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            let __rhs =
                (({ __cpp2rust_element_13(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer()
                    .read());
            ({ __cpp2rust_element_12(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            {
                match (
                    ({
                        __cpp2rust_element_10(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __elements),
                            __base
                        )))
                    })
                    .as_pointer(),
                    ({
                        __cpp2rust_element_11(LvalueRef::bind(field_ptr!(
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
                            __cpp2rust_element_8(LvalueRef::bind(field_ptr!(
                                field_ptr!(field_ptr!(this, __elements), __base),
                                __base
                            )))
                        })
                        .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({
                            __cpp2rust_element_9(LvalueRef::bind(field_ptr!(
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
    pub fn operator_assign_20_int_int(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_int__int_>,
    ) -> LvalueRef<std_tuple_int_ref__int_ref_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_int_ref__int_ref_::__assign_moved_29_int_int_0_1(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
                <std___cpp2rust_indices_0__1_>::default(),
            )
        });
        return LvalueRef::bind((this).clone());
    }
    fn __assign_moved_29_int_int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            let __rhs =
                (({ __cpp2rust_element_17(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer()
                    .read());
            ({ __cpp2rust_element_16(LvalueRef::bind(field_ptr!(this, __elements))) })
                .as_pointer()
                .write(__rhs);
            let __rhs = (({
                __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .as_pointer()
            .read());
            ({
                __cpp2rust_element_14(LvalueRef::bind(field_ptr!(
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
            std_tuple_int__int_::__swap_30_0_1(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
                <std___cpp2rust_indices_0__1_>::default(),
            )
        });
    }
    fn __swap_30_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_int__int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            swap(
                (({ __cpp2rust_element_17(LvalueRef::bind(field_ptr!(this, __elements))) })
                    .as_pointer())
                .bind_lvalue(),
                (({ __cpp2rust_element_17(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer())
                .bind_lvalue(),
            );
            swap(
                (({
                    __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __elements),
                        __base
                    )))
                })
                .as_pointer())
                .bind_lvalue(),
                (({
                    __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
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
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref_::constructor_7(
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
        std___cpp2rust_tuple_elements_0__int_ref__int_ref__long_refref__int_ref__int_ref_::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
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
        std___cpp2rust_tuple_elements_0__std_unique_ptr_int__std_default_delete_int____int_::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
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
pub fn get_34(t: LvalueRef<std_tuple_int__double__std_basic_string_char__>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_5(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_35(t: LvalueRef<std_tuple_int__double__std_basic_string_char__>) -> LvalueRef<f64> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_6(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_36(t: LvalueRef<std_tuple_int__double__std_basic_string_char__>) -> LvalueRef<Vec<i8>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_7(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_37(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_17(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_38(t: LvalueRef<std_tuple_int__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_39(t: LvalueRef<std_tuple_int_ref__int_ref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_16(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_40(t: LvalueRef<std_tuple_int_ref__int_ref_>) -> LvalueRef<i32> {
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
pub fn get_41(t: LvalueRef<std_tuple_int_ref__int_ref__long_refref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_19(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_42(t: LvalueRef<std_tuple_int_ref__int_ref__long_refref_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_20(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_43(t: LvalueRef<std_tuple_int_ref__int_ref__long_refref_>) -> LvalueRef<i64> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_21(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_44(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_22(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_45(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_23(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_46(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i64> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_24(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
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
                field_ptr!(field_ptr!(field_ptr!(t, __elements), __base), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_48(
    t: LvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_26(LvalueRef::bind(field_ptr!(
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
pub fn get_49(t: LvalueRef<std_tuple_int__int__long__int__int_>) -> LvalueRef<i64> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_27(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_50(t: LvalueRef<std_tuple_int__int__long__int__int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_28(LvalueRef::bind(field_ptr!(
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
pub fn get_51(
    t: LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int____int_>,
) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_29(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_52(t: LvalueRef<Const<std_tuple_int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_31(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_53(t: LvalueRef<Const<std_tuple_int__int_>>) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_30(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_54(
    t: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_32(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_55(
    t: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_33(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn get_56(t: RvalueRef<std_tuple_int__double__std_basic_string_char__>) -> RvalueRef<i32> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_5(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_57(t: RvalueRef<std_tuple_int__double__std_basic_string_char__>) -> RvalueRef<f64> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_6(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_58(t: RvalueRef<std_tuple_int__double__std_basic_string_char__>) -> RvalueRef<Vec<i8>> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({
            __cpp2rust_element_7(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(t, __elements), __base),
                __base
            )))
        })
        .as_pointer(),
    );
}
pub fn get_59(t: RvalueRef<std_tuple_long_>) -> RvalueRef<i64> {
    let t = t.as_pointer();
    return RvalueRef::bind(
        ({ __cpp2rust_element_18(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_60(
    t: LvalueRef<std_tuple_std_unique_ptr_int__std_default_delete_int____int_>,
) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_15(LvalueRef::bind(field_ptr!(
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
libcc2rs::shared_static!(
    pub static ignore_61: Value<std___cpp2rust_ignore> =
        Rc::new(RefCell::new(<std___cpp2rust_ignore>::default()));
);
pub fn make_tuple_62(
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
pub fn make_tuple_63(values_0: LvalueRef<i32>, values_1: LvalueRef<i32>) -> std_tuple_int__int_ {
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
pub fn make_tuple_64(values: RvalueRef<i64>) -> std_tuple_long_ {
    let values = values.as_pointer();
    return {
        let __v: Value<std_tuple_long_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_long_::constructor_3_1(__v.as_pointer(), RvalueRef::bind((values).clone()));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_tuple_65(values_0: RvalueRef<i32>, values_1: RvalueRef<i32>) -> std_tuple_int__int_ {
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
pub fn forward_as_tuple_66(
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
pub fn forward_as_tuple_67(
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
pub fn forward_as_tuple_68(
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
pub fn tie_69(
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
pub fn tie_70(values_0: LvalueRef<i32>, values_1: LvalueRef<i32>) -> std_tuple_int_ref__int_ref_ {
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
pub fn tie_71(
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
pub fn __cpp2rust_cat_72(
    done: RvalueRef<std_tuple_int_ref__int_ref__long_refref__int_ref__int_ref_>,
    mut _a1: std___cpp2rust_indices_0__1__2__3__4_,
) -> std_tuple_int__int__long__int__int_ {
    let done = done.as_pointer();
    return {
        let __v: Value<std_tuple_int__int__long__int__int_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int__int__long__int__int_::constructor_3_1(
            __v.as_pointer(),
            LvalueRef::bind(({ get_44(LvalueRef::bind((done).clone())) }).as_pointer()),
            LvalueRef::bind(({ get_45(LvalueRef::bind((done).clone())) }).as_pointer()),
            RvalueRef::bind(({ get_46(LvalueRef::bind((done).clone())) }).as_pointer()),
            LvalueRef::bind(({ get_47(LvalueRef::bind((done).clone())) }).as_pointer()),
            LvalueRef::bind(({ get_48(LvalueRef::bind((done).clone())) }).as_pointer()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn __cpp2rust_cat_73(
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
        __cpp2rust_cat_next_74(
            RvalueRef::bind((done).clone()),
            is,
            <std___cpp2rust_indices_0__1_>::default(),
            LvalueRef::bind((next).clone()),
            RvalueRef::bind((rest_3).clone()),
            LvalueRef::bind((rest_4).clone()),
        )
    });
}
pub fn __cpp2rust_cat_75(
    done: RvalueRef<std_tuple_int_ref__int_ref_>,
    mut is: std___cpp2rust_indices_0__1_,
    next: RvalueRef<std_tuple_long_>,
    rest: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = done.as_pointer();
    let next = next.as_pointer();
    let rest = rest.as_pointer();
    return ({
        __cpp2rust_cat_next_76(
            RvalueRef::bind((done).clone()),
            is,
            <std___cpp2rust_indices_0_>::default(),
            RvalueRef::bind((next).clone()),
            LvalueRef::bind((rest).clone()),
        )
    });
}
pub fn __cpp2rust_cat_77(
    done: RvalueRef<std_tuple_int_ref__int_ref__long_refref_>,
    mut is: std___cpp2rust_indices_0__1__2_,
    next: LvalueRef<std_tuple_int__int_>,
) -> std_tuple_int__int__long__int__int_ {
    let done = done.as_pointer();
    let next = next.as_pointer();
    return ({
        __cpp2rust_cat_next_78(
            RvalueRef::bind((done).clone()),
            is,
            <std___cpp2rust_indices_0__1_>::default(),
            LvalueRef::bind((next).clone()),
        )
    });
}
pub fn __cpp2rust_cat_next_74(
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
                        forward_as_tuple_66(
                            LvalueRef::bind(
                                ({ get_37(LvalueRef::bind((next).clone())) }).as_pointer(),
                            ),
                            LvalueRef::bind(
                                ({ get_38(LvalueRef::bind((next).clone())) }).as_pointer(),
                            ),
                        )
                    })
                ))
            );
            __cpp2rust_cat_75(
                RvalueRef::bind(__tmp_2.as_pointer()),
                <std___cpp2rust_indices_0__1_>::default(),
                RvalueRef::bind((rest_4).clone()),
                LvalueRef::bind((rest_5).clone()),
            )
        })
    };
}
pub fn __cpp2rust_cat_next_76(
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
                        forward_as_tuple_67(
                            LvalueRef::bind(
                                ({ get_39(LvalueRef::bind((done).clone())) }).as_pointer(),
                            ),
                            LvalueRef::bind(
                                ({ get_40(LvalueRef::bind((done).clone())) }).as_pointer(),
                            ),
                            RvalueRef::bind(
                                ({ get_59(RvalueRef::bind((next).clone())) }).as_pointer(),
                            ),
                        )
                    })
                ))
            );
            __cpp2rust_cat_77(
                RvalueRef::bind(__tmp_3.as_pointer()),
                <std___cpp2rust_indices_0__1__2_>::default(),
                LvalueRef::bind((rest).clone()),
            )
        })
    };
}
pub fn __cpp2rust_cat_next_78(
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
                        forward_as_tuple_68(
                            LvalueRef::bind(
                                ({ get_41(LvalueRef::bind((done).clone())) }).as_pointer(),
                            ),
                            LvalueRef::bind(
                                ({ get_42(LvalueRef::bind((done).clone())) }).as_pointer(),
                            ),
                            RvalueRef::bind(
                                ({ get_43(LvalueRef::bind((done).clone())) }).as_pointer(),
                            ),
                            LvalueRef::bind(
                                ({ get_37(LvalueRef::bind((next).clone())) }).as_pointer(),
                            ),
                            LvalueRef::bind(
                                ({ get_38(LvalueRef::bind((next).clone())) }).as_pointer(),
                            ),
                        )
                    })
                ))
            );
            __cpp2rust_cat_72(
                RvalueRef::bind(__tmp_4.as_pointer()),
                <std___cpp2rust_indices_0__1__2__3__4_>::default(),
            )
        })
    };
}
pub fn tuple_cat_79(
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
            __cpp2rust_cat_73(
                RvalueRef::bind(__tmp_5.as_pointer()),
                <std___cpp2rust_indices__>::default(),
                LvalueRef::bind((tuples_0).clone()),
                RvalueRef::bind((tuples_1).clone()),
                LvalueRef::bind((tuples_2).clone()),
            )
        })
    };
}
pub fn __cpp2rust_apply_80(
    f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    t: LvalueRef<std_tuple_int__int_>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> i32 {
    let f = f.as_pointer();
    let t = t.as_pointer();
    return ({
        __invoke_0(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind(({ get_37(LvalueRef::bind((t).clone())) }).as_pointer()),
            LvalueRef::bind(({ get_38(LvalueRef::bind((t).clone())) }).as_pointer()),
        )
    });
}
pub fn apply_81(
    f: RvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    t: LvalueRef<std_tuple_int__int_>,
) -> i32 {
    let f = f.as_pointer();
    let t = t.as_pointer();
    return ({
        __cpp2rust_apply_80(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    });
}
pub fn __cpp2rust_make_from_tuple_82(
    t: LvalueRef<std_tuple_int__int_>,
    mut _a1: std___cpp2rust_indices_0__1_,
) -> Pt {
    let t = t.as_pointer();
    return {
        let __v: Value<Pt> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Pt::constructor_1(
            __v.as_pointer(),
            (({ get_37(LvalueRef::bind((t).clone())) })
                .as_pointer()
                .read()),
            (({ get_38(LvalueRef::bind((t).clone())) })
                .as_pointer()
                .read()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn make_from_tuple_83(t: LvalueRef<std_tuple_int__int_>) -> Pt {
    let t = t.as_pointer();
    return ({
        __cpp2rust_make_from_tuple_82(
            LvalueRef::bind((t).clone()),
            <std___cpp2rust_indices_0__1_>::default(),
        )
    });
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
        return ({
            (({ get_53(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        } == {
            (({ get_53(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        }) && ({
            __cpp2rust_tuple_equal_86(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_equal_86(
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
            __cpp2rust_tuple_less_89(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_less_89(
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
        return ({
            (({ get_55(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        } < {
            (({ get_55(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        }) || ((!({
            (({ get_55(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        } < {
            (({ get_55(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        })) && ({
            __cpp2rust_tuple_less_92(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_less_92(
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
pub fn operator_eq_93(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_tuple_equal_84(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_ne_94(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_93(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn operator_lt_1(
    a: LvalueRef<Const<std_tuple_int__int_>>,
    b: LvalueRef<Const<std_tuple_int__int_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_tuple_less_87(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_lt_95(
    a: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
    b: LvalueRef<Const<std_tuple_const_int_ref__const_int_ref_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_tuple_less_90(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false__ { type DifferenceType = isize ; type ValueType = (Value<std_tuple_int__int_>, Value<i32>) ; type Pointer = Ptr< (Value<std_tuple_int__int_>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_tuple_int__int_>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true__ { type DifferenceType = isize ; type ValueType = (Value<std_tuple_int__int_>, Value<i32>) ; type Pointer = Ptr< (Value<std_tuple_int__int_>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_tuple_int__int_>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_97(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<std_tuple_int__int_>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_98(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<std_tuple_int__int_>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_99(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>>,
    args: RvalueRef<(Value<std_tuple_int__int_>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_100(
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_101(
    __return: Ptr<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_102(
    a: LvalueRef<Const<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_103(
    a: LvalueRef<Const<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_104(
    allocator: LvalueRef<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_105(
    allocator: LvalueRef<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_tuple_int__int___int_ {}
impl std___cpp2rust_key_of_map_std_tuple_int__int___int_ {
    pub fn key(
        value: LvalueRef<Const<(Value<std_tuple_int__int_>, Value<i32>)>>,
    ) -> LvalueRef<Const<std_tuple_int__int_>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_100 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int____std_pair_const_std_tuple_int__int___int___std_allocator_std_pair_const_std_tuple_int__int___int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<Const<(Value<std_tuple_int__int_>, Value<i32>)>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ {
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: RvalueRef<(Value<std_tuple_int__int_>, Value<i32>)>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<std_tuple_int__int_>,
    ) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()))
                .write((*key.upgrade().deref()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(12)]
    pub value: (Value<std_tuple_int__int_>, Value<i32>),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>,
    ) -> Ptr<std___cpp2rust_tree_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>
    for std___cpp2rust_tree_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tree_link>,
    ) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>(
                offset_of_field!(
                    std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__,
                    __base
                ),
            )
        })
    }
}
pub fn __cpp2rust_tree_next_106(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((link.with(|__s| __s.right.clone())).is_null()) {
        link = link.with(|__s| __s.right.clone());
        'loop_: while !((link.with(|__s| __s.left.clone())).is_null()) {
            link = link.with(|__s| __s.left.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return if ({ link.with(|__s| __s.right.clone()) } != { (parent).clone() }) {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_107(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (link.with(|__s| __s.red))
        && (((link.with(|__s| __s.parent.clone())).is_null())
            || ({
                link.with(|__s| __s.parent.clone())
                    .with(|__s| __s.parent.clone())
            } == { (link).clone() }))
    {
        return link.with(|__s| __s.right.clone());
    }
    if !((link.with(|__s| __s.left.clone())).is_null()) {
        link = link.with(|__s| __s.left.clone());
        'loop_: while !((link.with(|__s| __s.right.clone())).is_null()) {
            link = link.with(|__s| __s.right.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_108(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = from.with(|__s| __s.parent.clone());
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((to).clone());
    } else if ({ (from).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_109(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_108((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_110(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_108((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_111(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.left.clone()) }) {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.right.clone()) }) {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { header.with(|__s| __s.parent.clone()) })
        && (link.with(|__s| __s.parent.clone()).with(|__s| __s.red))
    {
        parent = link.with(|__s| __s.parent.clone());
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.parent.clone());
        let mut parent_left: bool =
            ({ (parent).clone() } == { grandparent.with(|__s| __s.left.clone()) });
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            grandparent.with(|__s| __s.right.clone())
        } else {
            grandparent.with(|__s| __s.left.clone())
        };
        if (!((uncle).is_null())) && (uncle.with(|__s| __s.red)) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
                ({ __cpp2rust_tree_rotate_left_109((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_110((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_110((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_109((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<std_tuple_int__int_>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__, __base))) , value) ) ;
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<(Value<std_tuple_int__int_>, Value<i32>)> {
        let this = this.const_cast();
        return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>
    {
        let this = this.as_pointer();
        let __rhs = ({ __cpp2rust_tree_next_106(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = ({ __cpp2rust_tree_next_106(this.with(|__s| __s.__link_.clone())) });
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<std_tuple_int__int_>, Value<i32>);
    type Pointer = Ptr<(Value<std_tuple_int__int_>, Value<i32>)>;
    type Reference = LvalueRef<(Value<std_tuple_int__int_>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<std_tuple_int__int_>, Value<i32>);
    type Pointer = Ptr<(Value<std_tuple_int__int_>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<std_tuple_int__int_>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_112(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_tuple_int__int__,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<std_tuple_int__int_>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_tuple_int__int__ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_101 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_tuple_int__int_ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__lower_bound_79_class_std_tuple_int__int_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_100 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_102 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_6: Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_6 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_112 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_6.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__new_75_struct_std_pair_const_class_std_tuple_int__int___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_tuple_int__int_ >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_tuple_int__int___int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_tuple_int__int_ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_tuple_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_107 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_tuple_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_tuple_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_tuple_int__int___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_111 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_tuple_int__int___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ = ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_tuple_int__int___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_8: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_8, ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_8.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__new_75_const_struct_std_pair_const_class_std_tuple_int__int___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_tuple_int__int_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_tuple_int__int_ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_97 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_tuple_int__int___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<std_tuple_int__int_>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_98 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_tuple_int__int___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_tuple_int__int_>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_tuple_int__int___int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_99 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_tuple_int__int_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_tuple_int__int_ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_tuple_int__int__ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_105 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_103 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_104 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_tuple_int__int___int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_tuple_int__int__,
}
impl std_map_std_tuple_int__int___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ , }
impl Upcast<std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_> for std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ {  fn upcast(__p: Ptr< std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ > ) -> Ptr< std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___> for std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_ > ) -> Ptr< std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___>(offset_of_field!(std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___, __base))) } }
impl std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_tuple_int__int_ >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_10: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(((*((*temporary!(__tmp_10, ( { std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_10.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>, Value<bool>) > , key: RvalueRef<std_tuple_int__int_ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___::__try_emplace_12_class_std_tuple_int__int_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_tuple_int__int_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_>, Value<bool>) > , key: RvalueRef<std_tuple_int__int_ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_11: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_11 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_tuple_int__int_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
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
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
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
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_int__std_default_delete_int__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_113(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn make_unique_114(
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
pub fn mk_115(__return: Ptr<std_tuple_int__std_basic_string_char___double_>) {
    {
        temporary!(__tmp_12: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_int__std_basic_string_char___double_::constructor_3_1(
            __return.clone(),
            RvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(1)))),
            Ptr::<i8>::from_string_literal(b"one"),
            RvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(1.5_f64)))),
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
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_14 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_15 = Rc::new(RefCell::new(2.5_f64)));
            temporary!(
                __tmp_16 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            make_tuple_62(
                t.clone(),
                RvalueRef::bind(__tmp_14.as_pointer()),
                RvalueRef::bind(__tmp_15.as_pointer()),
                RvalueRef::bind(__tmp_16.as_pointer()),
            )
        })
    });
    printf!(
        b"%d %g %s\n",
        (({ get_34(LvalueRef::bind(t.as_pointer()),) })
            .as_pointer()
            .read()),
        (({ get_35(LvalueRef::bind(t.as_pointer()),) })
            .as_pointer()
            .read()),
        (({ get_36(LvalueRef::bind(t.as_pointer()),) })
            .as_pointer()
            .decay())
    );
    ({ get_34(LvalueRef::bind(t.as_pointer())) })
        .as_pointer()
        .write(7);
    let __decomp_116: Value<std_tuple_int__double__std_basic_string_char__> =
        Rc::new(RefCell::new((*t.borrow()).clone()));
    let _dtor___decomp_116 = DestroyGuard::new(&__decomp_116);
    let a: Ptr<i32> = ({ get_56(RvalueRef::bind(__decomp_116.as_pointer())) }).as_pointer();
    let b: Ptr<f64> = ({ get_57(RvalueRef::bind(__decomp_116.as_pointer())) }).as_pointer();
    let c: Ptr<Vec<i8>> = ({ get_58(RvalueRef::bind(__decomp_116.as_pointer())) }).as_pointer();
    printf!(b"%d %g %s\n", (a.read()), (b.read()), (c.decay()));
    let i: Value<i32> = Rc::new(RefCell::new(0_i32));
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_17: Value<std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<std_tuple_int__std_basic_string_char___double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_18, ({ mk_115(__tmp_18.as_pointer(),) }));
            std_tuple_int_ref__std_basic_string_char__ref__const_std___cpp2rust_ignore_ref_ :: operator_assign_20_int_class_std_basic_string_char__double ( LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(( { tie_69 ( LvalueRef ::bind ( i .as_pointer() ) , LvalueRef ::bind ( s .as_pointer() ) , LvalueRef ::bind ( ignore_61.with(|v| v.as_pointer()) ) , ) } ) )))) , RvalueRef ::bind ( __tmp_18.as_pointer() ) , )
        })
    };
    printf!(b"%d %s\n", (*i.borrow()), (s.decay()));
    let p: Value<i32> = Rc::new(RefCell::new(1));
    let q: Value<i32> = Rc::new(RefCell::new(2));
    {
        temporary!(__tmp_19: Value<std_tuple_int_ref__int_ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<std_tuple_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_20 = Rc::new(RefCell::new(
                    ({
                        make_tuple_63(
                            LvalueRef::bind(q.as_pointer()),
                            LvalueRef::bind(p.as_pointer()),
                        )
                    })
                ))
            );
            std_tuple_int_ref__int_ref_::operator_assign_20_int_int(
                LvalueRef::bind(temporary!(
                    __tmp_19 = Rc::new(RefCell::new(
                        ({
                            tie_70(
                                LvalueRef::bind(p.as_pointer()),
                                LvalueRef::bind(q.as_pointer()),
                            )
                        })
                    ))
                )),
                RvalueRef::bind(__tmp_20.as_pointer()),
            )
        })
    };
    printf!(b"%d %d\n", (*p.borrow()), (*q.borrow()));
    object!(u, (std_tuple_int__int_), |u| {
        temporary!(__tmp_21: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_int__int_::constructor_3_2(
            u.clone(),
            RvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(1)))),
            RvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(2)))),
        )
    });
    object!(v, (std_tuple_int__int_), |v| {
        temporary!(__tmp_23: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_int__int_::constructor_3_2(
            v.clone(),
            RvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(1)))),
            RvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(3)))),
        )
    });
    printf!(
        b"%d%d%d %zu\n",
        (({
            operator_lt_1(
                LvalueRef::bind(u.as_pointer()),
                LvalueRef::bind(v.as_pointer()),
            )
        }) as i32),
        (({
            operator_eq_93(
                LvalueRef::bind(u.as_pointer()),
                LvalueRef::bind(v.as_pointer()),
            )
        }) as i32),
        (({
            operator_ne_94(
                LvalueRef::bind(u.as_pointer()),
                LvalueRef::bind(v.as_pointer()),
            )
        }) as i32),
        (2 as usize)
    );
    let w: Value<std_tuple_int__int__long__int__int_> = Rc::new(RefCell::new({
        temporary!(__tmp_26: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<std_tuple_long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_25 = Rc::new(RefCell::new(
                    ({
                        temporary!(__tmp_26 = Rc::new(RefCell::new(9_i64)));
                        make_tuple_64(RvalueRef::bind(__tmp_26.as_pointer()))
                    })
                ))
            );
            tuple_cat_79(
                LvalueRef::bind(u.as_pointer()),
                RvalueRef::bind(__tmp_25.as_pointer()),
                LvalueRef::bind(v.as_pointer()),
            )
        })
    }));
    printf!(
        b"%ld %d\n",
        (({ get_49(LvalueRef::bind(w.as_pointer()),) })
            .as_pointer()
            .read()),
        (({ get_50(LvalueRef::bind(w.as_pointer()),) })
            .as_pointer()
            .read())
    );
    {
        temporary!(__tmp_27: Value<FnPtr<fn(i32 ,i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_27 = Rc::new(RefCell::new(FnPtr::<fn(i32, i32) -> i32>::new(
                        |mut x: i32, mut y: i32| -> i32 {
                            {
                                return ((x * 10) + y);
                            }
                        }
                    )))
                );
                apply_81(
                    RvalueRef::bind(__tmp_27.as_pointer()),
                    LvalueRef::bind(v.as_pointer()),
                )
            })
        )
    };
    let mut pt: Pt = ({ make_from_tuple_83(LvalueRef::bind(v.as_pointer())) });
    printf!(b"%d\n", pt.y);
    object!(
        up,
        (std_tuple_std_unique_ptr_int__std_default_delete_int____int_),
        |up| {
            temporary!(__tmp_29: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_28: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_30: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_tuple_std_unique_ptr_int__std_default_delete_int____int_::constructor_3_1(
                up.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_28,
                    ({
                        temporary!(__tmp_29 = Rc::new(RefCell::new(3)));
                        make_unique_114(
                            __tmp_28.as_pointer(),
                            RvalueRef::bind(__tmp_29.as_pointer()),
                        )
                    })
                )),
                RvalueRef::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(4)))),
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
                ({ get_51(LvalueRef::bind(uq.as_pointer())) }).as_pointer(),
            ))
        })
        .as_pointer()
        .read()),
        (({
            operator_eq_113(
                LvalueRef::bind(({ get_51(LvalueRef::bind(up.as_pointer())) }).as_pointer()),
                Ptr::<()>::null().to_any(),
            )
        }) as i32)
    );
    printf!(
        b"%d\n",
        (({ get_60(LvalueRef::bind(uq.as_pointer()),) })
            .as_pointer()
            .read())
    );
    object!(m, std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___::constructor_1());
    {
        temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<std_tuple_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_31, std_tuple_int__int_::constructor_3_2(__tmp_31.as_pointer(), RvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(1 ))) ), RvalueRef::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(2 ))) )) ); std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_31.as_pointer() ) , ) } ) ).as_pointer() .write( 3 )
    };
    {
        temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<std_tuple_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_34 = Rc::new(RefCell::new(( { temporary!(__tmp_35 = Rc::new(RefCell::new(0 ))); temporary!(__tmp_36 = Rc::new(RefCell::new(5 ))); make_tuple_65 ( RvalueRef ::bind ( __tmp_35.as_pointer() ) , RvalueRef ::bind ( __tmp_36.as_pointer() ) , ) } ) ))); std_map_std_tuple_int__int___int__std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int___ :: operator_index_4 ( LvalueRef::bind(m .as_pointer() ) , RvalueRef ::bind ( __tmp_34.as_pointer() ) , ) } ) ).as_pointer() .write( 4 )
    };
    {
        let __begin1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::begin_18 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<
            std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_,
        > = Rc::new(RefCell::new(
            ({
                std___cpp2rust_tree_std_tuple_int__int___std_pair_const_std_tuple_int__int___int___std___cpp2rust_key_of_map_std_tuple_int__int___int___std_less_std_tuple_int__int____std_allocator_std_pair_const_std_tuple_int__int___int____true_::end_21 ( LvalueRef::bind(field_ptr!(m .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while ({
            operator_ne_112(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let __decomp_117 : Ptr< (Value<std_tuple_int__int_>, Value<i32>) > = (( { std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                let k: Ptr<std_tuple_int__int_> = ({
                    (*__decomp_117.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                });
                let x: Ptr<i32> = ({
                    (*__decomp_117.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                });
                printf!(
                    b"%d:%d ",
                    (({ get_52(LvalueRef::bind((k).clone()),) })
                        .const_cast()
                        .read()),
                    (x.read())
                );
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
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
        (({ get_38(LvalueRef::bind(u.as_pointer()),) })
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
                        temporary!(__tmp_37: Value<std_tuple_const_int_ref__const_int_ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_38: Value<std_tuple_const_int_ref__const_int_ref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            temporary!(
                                __tmp_37 = Rc::new(RefCell::new(
                                    ({
                                        tie_71(
                                            LvalueRef::bind(field_ptr!(a, x)),
                                            LvalueRef::bind(field_ptr!(a, y)),
                                        )
                                    })
                                ))
                            );
                            temporary!(
                                __tmp_38 = Rc::new(RefCell::new(
                                    ({
                                        tie_71(
                                            LvalueRef::bind(field_ptr!(b, x)),
                                            LvalueRef::bind(field_ptr!(b, y)),
                                        )
                                    })
                                ))
                            );
                            operator_lt_95(
                                LvalueRef::bind(__tmp_37.as_pointer()),
                                LvalueRef::bind(__tmp_38.as_pointer()),
                            )
                        })
                    };
                }
            },
        )),
    );
    {
        temporary!(__tmp_39: Value<Pt > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<Pt > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (({
                temporary!(__tmp_39, Pt::constructor_1(__tmp_39.as_pointer(), 1, 2));
                temporary!(__tmp_40, Pt::constructor_1(__tmp_40.as_pointer(), 1, 3));
                (*lt.borrow()).call(
                    LvalueRef::bind(__tmp_39.as_pointer()),
                    LvalueRef::bind(__tmp_40.as_pointer()),
                )
            }) as i32)
        )
    };
    return 0;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_
{
    type IndirectionResult = LvalueRef<(Value<std_tuple_int__int_>, Value<i32>)>;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Value<std_tuple_int__int_>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_tuple_int__int_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write((*args.upgrade().deref()));
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for std_tuple_int__int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write((*args.upgrade().deref()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_tuple_int__int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_tuple_int__int___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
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
pub fn __cpp2rust_init_globals() {
    let _ = value_2.with(|_| ());
    let _ = value_3.with(|_| ());
    let _ = value_4.with(|_| ());
    let _ = ignore_61.with(|_| ());
}
