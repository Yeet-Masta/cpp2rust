extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_6_data_member_of_repeated_base_RepeatedBase {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_6_data_member_of_repeated_base_FirstPath {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p4_6_data_member_of_repeated_base_RepeatedBase,
}
impl Upcast<p4_6_data_member_of_repeated_base_RepeatedBase>
    for p4_6_data_member_of_repeated_base_FirstPath
{
    fn upcast(
        __p: Ptr<p4_6_data_member_of_repeated_base_FirstPath>,
    ) -> Ptr<p4_6_data_member_of_repeated_base_RepeatedBase> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p4_6_data_member_of_repeated_base_FirstPath>
    for p4_6_data_member_of_repeated_base_RepeatedBase
{
    fn downcast(
        __p: Ptr<p4_6_data_member_of_repeated_base_RepeatedBase>,
    ) -> Ptr<p4_6_data_member_of_repeated_base_FirstPath> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p4_6_data_member_of_repeated_base_FirstPath>(offset_of_field!(
                p4_6_data_member_of_repeated_base_FirstPath,
                __base
            ))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_6_data_member_of_repeated_base_SecondPath {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p4_6_data_member_of_repeated_base_RepeatedBase,
}
impl Upcast<p4_6_data_member_of_repeated_base_RepeatedBase>
    for p4_6_data_member_of_repeated_base_SecondPath
{
    fn upcast(
        __p: Ptr<p4_6_data_member_of_repeated_base_SecondPath>,
    ) -> Ptr<p4_6_data_member_of_repeated_base_RepeatedBase> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p4_6_data_member_of_repeated_base_SecondPath>
    for p4_6_data_member_of_repeated_base_RepeatedBase
{
    fn downcast(
        __p: Ptr<p4_6_data_member_of_repeated_base_RepeatedBase>,
    ) -> Ptr<p4_6_data_member_of_repeated_base_SecondPath> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p4_6_data_member_of_repeated_base_SecondPath>(offset_of_field!(
                p4_6_data_member_of_repeated_base_SecondPath,
                __base
            ))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p4_6_data_member_of_repeated_base_JoinsPaths {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p4_6_data_member_of_repeated_base_FirstPath,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: p4_6_data_member_of_repeated_base_SecondPath,
}
impl Upcast<p4_6_data_member_of_repeated_base_FirstPath>
    for p4_6_data_member_of_repeated_base_JoinsPaths
{
    fn upcast(
        __p: Ptr<p4_6_data_member_of_repeated_base_JoinsPaths>,
    ) -> Ptr<p4_6_data_member_of_repeated_base_FirstPath> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p4_6_data_member_of_repeated_base_JoinsPaths>
    for p4_6_data_member_of_repeated_base_FirstPath
{
    fn downcast(
        __p: Ptr<p4_6_data_member_of_repeated_base_FirstPath>,
    ) -> Ptr<p4_6_data_member_of_repeated_base_JoinsPaths> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p4_6_data_member_of_repeated_base_JoinsPaths>(offset_of_field!(
                p4_6_data_member_of_repeated_base_JoinsPaths,
                __base
            ))
        })
    }
}
impl Upcast<p4_6_data_member_of_repeated_base_SecondPath>
    for p4_6_data_member_of_repeated_base_JoinsPaths
{
    fn upcast(
        __p: Ptr<p4_6_data_member_of_repeated_base_JoinsPaths>,
    ) -> Ptr<p4_6_data_member_of_repeated_base_SecondPath> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<p4_6_data_member_of_repeated_base_JoinsPaths>
    for p4_6_data_member_of_repeated_base_SecondPath
{
    fn downcast(
        __p: Ptr<p4_6_data_member_of_repeated_base_SecondPath>,
    ) -> Ptr<p4_6_data_member_of_repeated_base_JoinsPaths> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p4_6_data_member_of_repeated_base_JoinsPaths>(offset_of_field!(
                p4_6_data_member_of_repeated_base_JoinsPaths,
                __base_1
            ))
        })
    }
}
pub fn test_0() {
    let mut base_pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p4_6_data_member_of_repeated_base_RepeatedBase,
        value
    ) as isize);
    let mut first_pm: DataMemberPointer = (base_pm).convert(
        ((offset_of_field!(p4_6_data_member_of_repeated_base_FirstPath, __base)) as isize),
    );
    let mut second_pm: DataMemberPointer = (base_pm).convert(
        ((offset_of_field!(p4_6_data_member_of_repeated_base_SecondPath, __base)) as isize),
    );
    let mut through_first: DataMemberPointer = (first_pm).convert(
        ((offset_of_field!(p4_6_data_member_of_repeated_base_JoinsPaths, __base)) as isize),
    );
    let mut through_second: DataMemberPointer = (second_pm).convert(
        ((offset_of_field!(p4_6_data_member_of_repeated_base_JoinsPaths, __base_1)) as isize),
    );
    assert!(
        ((base_pm).convert(
            ((offset_of_field!(p4_6_data_member_of_repeated_base_FirstPath, __base)) as isize)
        ) == first_pm)
    );
    assert!((through_first != through_second));
    assert!((!(through_first == through_second)));
    let obj: Value<p4_6_data_member_of_repeated_base_JoinsPaths> = Rc::new(RefCell::new(
        <p4_6_data_member_of_repeated_base_JoinsPaths>::default(),
    ));
    (*obj.borrow_mut()).__base.__base.value = 3;
    (*obj.borrow_mut()).__base_1.__base.value = 4;
    assert!((((obj.as_pointer()).member::<i32>(through_first).read()) == 3));
    assert!((((obj.as_pointer()).member::<i32>(through_second).read()) == 4));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_6_member_function_of_repeated_base_RepeatedBase {
    #[offset(0)]
    pub value: i32,
}
impl p4_6_member_function_of_repeated_base_RepeatedBase {
    pub fn increment(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, value).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_6_member_function_of_repeated_base_FirstPath {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p4_6_member_function_of_repeated_base_RepeatedBase,
}
impl Upcast<p4_6_member_function_of_repeated_base_RepeatedBase>
    for p4_6_member_function_of_repeated_base_FirstPath
{
    fn upcast(
        __p: Ptr<p4_6_member_function_of_repeated_base_FirstPath>,
    ) -> Ptr<p4_6_member_function_of_repeated_base_RepeatedBase> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p4_6_member_function_of_repeated_base_FirstPath>
    for p4_6_member_function_of_repeated_base_RepeatedBase
{
    fn downcast(
        __p: Ptr<p4_6_member_function_of_repeated_base_RepeatedBase>,
    ) -> Ptr<p4_6_member_function_of_repeated_base_FirstPath> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p4_6_member_function_of_repeated_base_FirstPath>(offset_of_field!(
                p4_6_member_function_of_repeated_base_FirstPath,
                __base
            ))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_6_member_function_of_repeated_base_SecondPath {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p4_6_member_function_of_repeated_base_RepeatedBase,
}
impl Upcast<p4_6_member_function_of_repeated_base_RepeatedBase>
    for p4_6_member_function_of_repeated_base_SecondPath
{
    fn upcast(
        __p: Ptr<p4_6_member_function_of_repeated_base_SecondPath>,
    ) -> Ptr<p4_6_member_function_of_repeated_base_RepeatedBase> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p4_6_member_function_of_repeated_base_SecondPath>
    for p4_6_member_function_of_repeated_base_RepeatedBase
{
    fn downcast(
        __p: Ptr<p4_6_member_function_of_repeated_base_RepeatedBase>,
    ) -> Ptr<p4_6_member_function_of_repeated_base_SecondPath> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p4_6_member_function_of_repeated_base_SecondPath>(offset_of_field!(
                p4_6_member_function_of_repeated_base_SecondPath,
                __base
            ))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p4_6_member_function_of_repeated_base_JoinsPaths {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p4_6_member_function_of_repeated_base_FirstPath,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: p4_6_member_function_of_repeated_base_SecondPath,
}
impl Upcast<p4_6_member_function_of_repeated_base_FirstPath>
    for p4_6_member_function_of_repeated_base_JoinsPaths
{
    fn upcast(
        __p: Ptr<p4_6_member_function_of_repeated_base_JoinsPaths>,
    ) -> Ptr<p4_6_member_function_of_repeated_base_FirstPath> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p4_6_member_function_of_repeated_base_JoinsPaths>
    for p4_6_member_function_of_repeated_base_FirstPath
{
    fn downcast(
        __p: Ptr<p4_6_member_function_of_repeated_base_FirstPath>,
    ) -> Ptr<p4_6_member_function_of_repeated_base_JoinsPaths> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p4_6_member_function_of_repeated_base_JoinsPaths>(offset_of_field!(
                p4_6_member_function_of_repeated_base_JoinsPaths,
                __base
            ))
        })
    }
}
impl Upcast<p4_6_member_function_of_repeated_base_SecondPath>
    for p4_6_member_function_of_repeated_base_JoinsPaths
{
    fn upcast(
        __p: Ptr<p4_6_member_function_of_repeated_base_JoinsPaths>,
    ) -> Ptr<p4_6_member_function_of_repeated_base_SecondPath> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<p4_6_member_function_of_repeated_base_JoinsPaths>
    for p4_6_member_function_of_repeated_base_SecondPath
{
    fn downcast(
        __p: Ptr<p4_6_member_function_of_repeated_base_SecondPath>,
    ) -> Ptr<p4_6_member_function_of_repeated_base_JoinsPaths> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p4_6_member_function_of_repeated_base_JoinsPaths>(offset_of_field!(
                p4_6_member_function_of_repeated_base_JoinsPaths,
                __base_1
            ))
        })
    }
}
pub fn test_1() {
    let mut base_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p4_6_member_function_of_repeated_base_RepeatedBase>)>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p4_6_member_function_of_repeated_base_RepeatedBase>),
    >::new(
        p4_6_member_function_of_repeated_base_RepeatedBase::increment,
    ));
    let mut first_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p4_6_member_function_of_repeated_base_FirstPath>)>,
    > = ((base_pmf).clone()).with_object(
        |__this: LvalueRef<p4_6_member_function_of_repeated_base_FirstPath>| {
            LvalueRef::bind((__this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)))
        },
        ((offset_of_field!(p4_6_member_function_of_repeated_base_FirstPath, __base)) as isize),
    );
    let mut second_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p4_6_member_function_of_repeated_base_SecondPath>)>,
    > = ((base_pmf).clone()).with_object(
        |__this: LvalueRef<p4_6_member_function_of_repeated_base_SecondPath>| {
            LvalueRef::bind((__this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)))
        },
        ((offset_of_field!(p4_6_member_function_of_repeated_base_SecondPath, __base)) as isize),
    );
    let mut through_first: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p4_6_member_function_of_repeated_base_JoinsPaths>)>,
    > = ((first_pmf).clone()).with_object(
        |__this: LvalueRef<p4_6_member_function_of_repeated_base_JoinsPaths>| {
            LvalueRef::bind((__this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)))
        },
        ((offset_of_field!(p4_6_member_function_of_repeated_base_JoinsPaths, __base)) as isize),
    );
    let mut through_second: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p4_6_member_function_of_repeated_base_JoinsPaths>)>,
    > = ((second_pmf).clone()).with_object(
        |__this: LvalueRef<p4_6_member_function_of_repeated_base_JoinsPaths>| {
            LvalueRef::bind((__this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base_1)))
        },
        ((offset_of_field!(p4_6_member_function_of_repeated_base_JoinsPaths, __base_1)) as isize),
    );
    assert!(
        (((base_pmf).clone()).with_object(
            |__this: LvalueRef<p4_6_member_function_of_repeated_base_FirstPath>| LvalueRef::bind(
                (__this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))
            ),
            ((offset_of_field!(p4_6_member_function_of_repeated_base_FirstPath, __base)) as isize)
        ) == first_pmf)
    );
    assert!((through_first != through_second));
    assert!((!(through_first == through_second)));
    let obj: Value<p4_6_member_function_of_repeated_base_JoinsPaths> = Rc::new(RefCell::new(
        <p4_6_member_function_of_repeated_base_JoinsPaths>::default(),
    ));
    (*obj.borrow_mut()).__base.__base.value = 3;
    (*obj.borrow_mut()).__base_1.__base.value = 5;
    ({ through_first.call(LvalueRef::bind(obj.as_pointer())) });
    assert!(({ { { (*obj.borrow()).__base }.__base }.value } == 4));
    assert!(({ { { (*obj.borrow()).__base_1 }.__base }.value } == 5));
    ({ through_second.call(LvalueRef::bind(obj.as_pointer())) });
    assert!(({ { { (*obj.borrow()).__base }.__base }.value } == 4));
    assert!(({ { { (*obj.borrow()).__base_1 }.__base }.value } == 6));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p4_6_member_functions_HasTwoMemberFunctions {}
impl p4_6_member_functions_HasTwoMemberFunctions {
    pub fn first(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn second(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
pub fn test_2() {
    let mut first_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p4_6_member_functions_HasTwoMemberFunctions>)>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p4_6_member_functions_HasTwoMemberFunctions>),
    >::new(
        p4_6_member_functions_HasTwoMemberFunctions::first
    ));
    let mut also_first_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p4_6_member_functions_HasTwoMemberFunctions>)>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p4_6_member_functions_HasTwoMemberFunctions>),
    >::new(
        p4_6_member_functions_HasTwoMemberFunctions::first
    ));
    let mut second_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p4_6_member_functions_HasTwoMemberFunctions>)>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p4_6_member_functions_HasTwoMemberFunctions>),
    >::new(
        p4_6_member_functions_HasTwoMemberFunctions::second
    ));
    assert!((first_pmf == also_first_pmf));
    assert!((!(first_pmf != also_first_pmf)));
    assert!((first_pmf != second_pmf));
    assert!((!(first_pmf == second_pmf)));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
