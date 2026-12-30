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
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct p1_null_distinct_from_member_function_HasVirtualAndNonVirtual {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual_VTable>,
}
pub struct p1_null_distinct_from_member_function_HasVirtualAndNonVirtual_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub first_virtual: fn(LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>),
}
impl p1_null_distinct_from_member_function_HasVirtualAndNonVirtual {
    const __VTABLE_0: p1_null_distinct_from_member_function_HasVirtualAndNonVirtual_VTable =
        p1_null_distinct_from_member_function_HasVirtualAndNonVirtual_VTable {
            __type: TypeInfo::of::<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>(
                c"N37p1_null_distinct_from_member_function23HasVirtualAndNonVirtualE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        p1_null_distinct_from_member_function_HasVirtualAndNonVirtual,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            first_virtual: |__this| {
                p1_null_distinct_from_member_function_HasVirtualAndNonVirtual::first_virtual(
                    LvalueRef::bind(__this.as_pointer()),
                )
            },
        };
    pub fn first_virtual_virtual(
        this: LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().first_virtual;
        __f(this)
    }
}
impl Polymorphic for p1_null_distinct_from_member_function_HasVirtualAndNonVirtual {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl p1_null_distinct_from_member_function_HasVirtualAndNonVirtual {
    pub fn first_virtual(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn non_virtual(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &p1_null_distinct_from_member_function_HasVirtualAndNonVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &p1_null_distinct_from_member_function_HasVirtualAndNonVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &p1_null_distinct_from_member_function_HasVirtualAndNonVirtual::__VTABLE_0,
        ));
    }
}
pub fn test_0() {
    let mut null_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>)>,
    > = MemberFunctionPointer::null();
    let mut virtual_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>)>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>),
    >::new(
        p1_null_distinct_from_member_function_HasVirtualAndNonVirtual::first_virtual_virtual,
    ));
    let mut non_virtual_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>)>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p1_null_distinct_from_member_function_HasVirtualAndNonVirtual>),
    >::new(
        p1_null_distinct_from_member_function_HasVirtualAndNonVirtual::non_virtual,
    ));
    assert!((virtual_pmf != null_pmf));
    assert!((non_virtual_pmf != null_pmf));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_null_values_compare_equal_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn test_1() {
    let mut from_nullptr: DataMemberPointer = DataMemberPointer::null();
    let mut from_zero: DataMemberPointer = DataMemberPointer::null();
    assert!((from_nullptr == from_zero));
    let mut function_from_nullptr: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p1_null_values_compare_equal_HasTwoInts>)>,
    > = MemberFunctionPointer::null();
    let mut function_from_zero: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p1_null_values_compare_equal_HasTwoInts>)>,
    > = MemberFunctionPointer::null();
    assert!((function_from_nullptr == function_from_zero));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_base_to_derived_data_member_Precedes {
    #[offset(0)]
    pub preceding: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_base_to_derived_data_member_DeclaresValue {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct p2_base_to_derived_data_member_InheritsValue {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p2_base_to_derived_data_member_Precedes,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: p2_base_to_derived_data_member_DeclaresValue,
    #[offset(8)]
    pub own: i32,
}
impl Upcast<p2_base_to_derived_data_member_Precedes>
    for p2_base_to_derived_data_member_InheritsValue
{
    fn upcast(
        __p: Ptr<p2_base_to_derived_data_member_InheritsValue>,
    ) -> Ptr<p2_base_to_derived_data_member_Precedes> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p2_base_to_derived_data_member_InheritsValue>
    for p2_base_to_derived_data_member_Precedes
{
    fn downcast(
        __p: Ptr<p2_base_to_derived_data_member_Precedes>,
    ) -> Ptr<p2_base_to_derived_data_member_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p2_base_to_derived_data_member_InheritsValue>(offset_of_field!(
                p2_base_to_derived_data_member_InheritsValue,
                __base
            ))
        })
    }
}
impl Upcast<p2_base_to_derived_data_member_DeclaresValue>
    for p2_base_to_derived_data_member_InheritsValue
{
    fn upcast(
        __p: Ptr<p2_base_to_derived_data_member_InheritsValue>,
    ) -> Ptr<p2_base_to_derived_data_member_DeclaresValue> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<p2_base_to_derived_data_member_InheritsValue>
    for p2_base_to_derived_data_member_DeclaresValue
{
    fn downcast(
        __p: Ptr<p2_base_to_derived_data_member_DeclaresValue>,
    ) -> Ptr<p2_base_to_derived_data_member_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p2_base_to_derived_data_member_InheritsValue>(offset_of_field!(
                p2_base_to_derived_data_member_InheritsValue,
                __base_1
            ))
        })
    }
}
pub fn test_2() {
    let mut base_pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p2_base_to_derived_data_member_DeclaresValue,
        value
    ) as isize);
    let mut derived_pm: DataMemberPointer = (base_pm).convert(
        ((offset_of_field!(p2_base_to_derived_data_member_InheritsValue, __base_1)) as isize),
    );
    let obj: Value<p2_base_to_derived_data_member_InheritsValue> = Rc::new(RefCell::new(
        <p2_base_to_derived_data_member_InheritsValue>::default(),
    ));
    (*obj.borrow_mut()).__base.preceding = 1;
    (*obj.borrow_mut()).__base_1.value = 2;
    (*obj.borrow_mut()).own = 3;
    assert!((((obj.as_pointer()).member::<i32>(derived_pm).read()) == 2));
    (obj.as_pointer()).member::<i32>(derived_pm).write(4);
    assert!(({ { (*obj.borrow()).__base_1 }.value } == 4));
    assert!(({ { (*obj.borrow()).__base }.preceding } == 1));
    assert!(({ (*obj.borrow()).own } == 3));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_base_to_derived_member_function_Precedes {
    #[offset(0)]
    pub preceding: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_base_to_derived_member_function_DeclaresIncrement {
    #[offset(0)]
    pub value: i32,
}
impl p2_base_to_derived_member_function_DeclaresIncrement {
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
#[byte_size(12)]
pub struct p2_base_to_derived_member_function_InheritsIncrement {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p2_base_to_derived_member_function_Precedes,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: p2_base_to_derived_member_function_DeclaresIncrement,
    #[offset(8)]
    pub own: i32,
}
impl Upcast<p2_base_to_derived_member_function_Precedes>
    for p2_base_to_derived_member_function_InheritsIncrement
{
    fn upcast(
        __p: Ptr<p2_base_to_derived_member_function_InheritsIncrement>,
    ) -> Ptr<p2_base_to_derived_member_function_Precedes> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p2_base_to_derived_member_function_InheritsIncrement>
    for p2_base_to_derived_member_function_Precedes
{
    fn downcast(
        __p: Ptr<p2_base_to_derived_member_function_Precedes>,
    ) -> Ptr<p2_base_to_derived_member_function_InheritsIncrement> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p2_base_to_derived_member_function_InheritsIncrement>(
                offset_of_field!(p2_base_to_derived_member_function_InheritsIncrement, __base),
            )
        })
    }
}
impl Upcast<p2_base_to_derived_member_function_DeclaresIncrement>
    for p2_base_to_derived_member_function_InheritsIncrement
{
    fn upcast(
        __p: Ptr<p2_base_to_derived_member_function_InheritsIncrement>,
    ) -> Ptr<p2_base_to_derived_member_function_DeclaresIncrement> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<p2_base_to_derived_member_function_InheritsIncrement>
    for p2_base_to_derived_member_function_DeclaresIncrement
{
    fn downcast(
        __p: Ptr<p2_base_to_derived_member_function_DeclaresIncrement>,
    ) -> Ptr<p2_base_to_derived_member_function_InheritsIncrement> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p2_base_to_derived_member_function_InheritsIncrement>(
                offset_of_field!(
                    p2_base_to_derived_member_function_InheritsIncrement,
                    __base_1
                ),
            )
        })
    }
}
pub fn test_3() {
    let mut base_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p2_base_to_derived_member_function_DeclaresIncrement>)>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p2_base_to_derived_member_function_DeclaresIncrement>),
    >::new(
        p2_base_to_derived_member_function_DeclaresIncrement::increment,
    ));
    let mut derived_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p2_base_to_derived_member_function_InheritsIncrement>)>,
    > = ((base_pmf).clone()).with_object(
        |__this: LvalueRef<p2_base_to_derived_member_function_InheritsIncrement>| {
            LvalueRef::bind((__this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base_1)))
        },
        ((offset_of_field!(
            p2_base_to_derived_member_function_InheritsIncrement,
            __base_1
        )) as isize),
    );
    let obj: Value<p2_base_to_derived_member_function_InheritsIncrement> = Rc::new(RefCell::new(
        <p2_base_to_derived_member_function_InheritsIncrement>::default(),
    ));
    (*obj.borrow_mut()).__base.preceding = 1;
    (*obj.borrow_mut()).__base_1.value = 2;
    (*obj.borrow_mut()).own = 3;
    ({ derived_pmf.call(LvalueRef::bind(obj.as_pointer())) });
    assert!(({ { (*obj.borrow()).__base_1 }.value } == 3));
    assert!(({ { (*obj.borrow()).__base }.preceding } == 1));
    assert!(({ (*obj.borrow()).own } == 3));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_null_converts_to_null_Precedes {
    #[offset(0)]
    pub preceding: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_null_converts_to_null_DeclaresValue {
    #[offset(0)]
    pub value: i32,
}
impl p2_null_converts_to_null_DeclaresValue {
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
#[byte_size(8)]
pub struct p2_null_converts_to_null_InheritsValue {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p2_null_converts_to_null_Precedes,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: p2_null_converts_to_null_DeclaresValue,
}
impl Upcast<p2_null_converts_to_null_Precedes> for p2_null_converts_to_null_InheritsValue {
    fn upcast(
        __p: Ptr<p2_null_converts_to_null_InheritsValue>,
    ) -> Ptr<p2_null_converts_to_null_Precedes> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p2_null_converts_to_null_InheritsValue> for p2_null_converts_to_null_Precedes {
    fn downcast(
        __p: Ptr<p2_null_converts_to_null_Precedes>,
    ) -> Ptr<p2_null_converts_to_null_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p2_null_converts_to_null_InheritsValue>(offset_of_field!(
                p2_null_converts_to_null_InheritsValue,
                __base
            ))
        })
    }
}
impl Upcast<p2_null_converts_to_null_DeclaresValue> for p2_null_converts_to_null_InheritsValue {
    fn upcast(
        __p: Ptr<p2_null_converts_to_null_InheritsValue>,
    ) -> Ptr<p2_null_converts_to_null_DeclaresValue> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<p2_null_converts_to_null_InheritsValue> for p2_null_converts_to_null_DeclaresValue {
    fn downcast(
        __p: Ptr<p2_null_converts_to_null_DeclaresValue>,
    ) -> Ptr<p2_null_converts_to_null_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p2_null_converts_to_null_InheritsValue>(offset_of_field!(
                p2_null_converts_to_null_InheritsValue,
                __base_1
            ))
        })
    }
}
pub fn test_4() {
    let mut base_pm: DataMemberPointer = DataMemberPointer::null();
    let mut derived_pm: DataMemberPointer = (base_pm)
        .convert(((offset_of_field!(p2_null_converts_to_null_InheritsValue, __base_1)) as isize));
    assert!(((derived_pm).is_null()));
    let mut base_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p2_null_converts_to_null_DeclaresValue>)>,
    > = MemberFunctionPointer::null();
    let mut derived_pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p2_null_converts_to_null_InheritsValue>)>,
    > = ((base_pmf).clone()).with_object(
        |__this: LvalueRef<p2_null_converts_to_null_InheritsValue>| {
            LvalueRef::bind((__this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base_1)))
        },
        ((offset_of_field!(p2_null_converts_to_null_InheritsValue, __base_1)) as isize),
    );
    assert!(((derived_pmf).is_null()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_3() });
    ({ test_4() });
    return 0;
}
pub fn __cpp2rust_init_globals() {}
