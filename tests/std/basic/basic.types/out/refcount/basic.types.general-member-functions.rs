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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions {
    #[offset(0)]
    pub first_calls: i32,
    #[offset(4)]
    pub second_calls: i32,
}
impl p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions {
    pub fn first(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, first_calls).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn second(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, second_calls).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions {
    fn default() -> Self {
        {
            p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions {
                first_calls: 0,
                second_calls: 0,
            }
        }
    }
}
pub fn test_0() {
    let pmf: Value<
        MemberFunctionPointer<
            FnPtr<
                fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions>),
            >,
        >,
    > = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions>),
    >::new(
        p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions::second,
    ))));
    let bytes: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        let mut __tmp_0 = { (bytes.decay()).to_any() };
        (__tmp_0 ).memcpy(&((( pmf .as_pointer() ) ).to_any() ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions >,)> >>() ));
        ((__tmp_0).clone())
    };
    (*pmf.borrow_mut()) = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions>),
    >::new(
        p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions::first,
    ));
    {
        let mut __tmp_1 = { (pmf.as_pointer()).to_any() };
        (__tmp_1 ).memcpy(&((bytes .decay() ).to_any() ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions >,)> >>() ));
        ((__tmp_1).clone())
    };
    assert!(
        ({
            ((*pmf.borrow())
                == MemberFunctionPointer::new(FnPtr::<
                    fn(
                        LvalueRef<
                            p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions,
                        >,
                    ),
                >::new(
                    p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions::second,
                )))
        })
    );
    let obj: Value<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions> =
        Rc::new(RefCell::new(
            <p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions>::default(),
        ));
    ({ (*pmf.borrow()).call(LvalueRef::bind(obj.as_pointer())) });
    assert!(({ (*obj.borrow()).first_calls } == 0));
    assert!(({ (*obj.borrow()).second_calls } == 1));
    let null_pmf: Value<
        MemberFunctionPointer<
            FnPtr<
                fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions>),
            >,
        >,
    > = Rc::new(RefCell::new(MemberFunctionPointer::null()));
    {
        let mut __tmp_2 = { (bytes.decay()).to_any() };
        (__tmp_2 ).memcpy(&((( null_pmf .as_pointer() ) ).to_any() ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions >,)> >>() ));
        ((__tmp_2).clone())
    };
    (*null_pmf.borrow_mut()) = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions>),
    >::new(
        p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions::first,
    ));
    {
        let mut __tmp_3 = { (null_pmf.as_pointer()).to_any() };
        (__tmp_3 ).memcpy(&((bytes .decay() ).to_any() ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_member_function_bytes_round_trip_HasTwoMemberFunctions >,)> >>() ));
        ((__tmp_3).clone())
    };
    assert!(({ (*null_pmf.borrow()).is_null() }));
}
thread_local!(
    pub static base_calls_1: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static override_calls_2: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual_VTable>,
}
pub struct p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub run: fn(LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>),
}
impl p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual {
    const __VTABLE_0:
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual_VTable =
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual_VTable {
            __type: TypeInfo::of::<
                p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
            >(
                c"N54p2_pointer_to_virtual_member_function_bytes_round_trip15DeclaresVirtualE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            run: |__this| {
                p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::run(
                    LvalueRef::bind(__this.as_pointer()),
                )
            },
        };
    pub fn run_virtual(
        this: LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this)
    }
}
impl Polymorphic for p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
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
impl p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*base_calls_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn other(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::__VTABLE_0,
        ));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
}
impl p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual {
    const __VTABLE_0:
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual_VTable =
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual_VTable {
            __type: TypeInfo::of::<
                p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual,
            >(
                c"N54p2_pointer_to_virtual_member_function_bytes_round_trip16OverridesVirtualE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>(offset_of_field!(p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
                    >()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            run: |__this| {
                p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>(offset_of_field!(p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual, __base))), )
            },
        };
    pub fn run_virtual(
        this: LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>,
    ) {
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::run_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
        )
    }
}
impl Upcast<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>
    for p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual
{
    fn upcast(
        __p: Ptr<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>,
    ) -> Ptr<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>
    for p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual
{
    fn downcast(
        __p: Ptr<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>,
    ) -> Ptr<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual> {
        (__p).map_non_null(|__p| __p.derived_ptr::<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>(offset_of_field!(p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual, __base)))
    }
}
impl Polymorphic for p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*override_calls_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::constructor_1(
            field_ptr!(this, __base),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual>,
    ) {
        let _a0 = _a0.as_pointer();
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual::__VTABLE_0,
        ));
    }
}
pub fn test_3() {
    let pmf: Value<
        MemberFunctionPointer<
            FnPtr<
                fn(
                    LvalueRef<
                        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual,
                    >,
                ),
            >,
        >,
    > = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>),
    >::new(
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::run_virtual,
    ))));
    let bytes: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        let mut __tmp_4 = { (bytes.decay()).to_any() };
        (__tmp_4 ).memcpy(&((( pmf .as_pointer() ) ).to_any() ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual >,)> >>() ));
        ((__tmp_4).clone())
    };
    (*pmf.borrow_mut()) = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual>),
    >::new(
        p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual::other,
    ));
    {
        let mut __tmp_5 = { (pmf.as_pointer()).to_any() };
        (__tmp_5 ).memcpy(&((bytes .decay() ).to_any() ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual >,)> >>() ));
        ((__tmp_5).clone())
    };
    object!(
        overrider,
        p2_pointer_to_virtual_member_function_bytes_round_trip_OverridesVirtual::constructor_1()
    );
    let ref_: Ptr<p2_pointer_to_virtual_member_function_bytes_round_trip_DeclaresVirtual> =
        field_ptr!(overrider.as_pointer(), __base);
    ({ (*pmf.borrow()).call(LvalueRef::bind((ref_).clone())) });
    assert!((base_calls_1.with(|rc| *rc.borrow()) == 0));
    assert!((override_calls_2.with(|rc| *rc.borrow()) == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement {
    #[offset(0)]
    pub padding: i32,
    #[offset(4)]
    pub value: i32,
}
impl p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement {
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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers {
    #[offset(0)]
    #[byte_size(8)]
    pub data: DataMemberPointer,
    #[offset(8)]
    #[byte_size(16)]
    pub function: MemberFunctionPointer<
        FnPtr<
            fn(LvalueRef<p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement>),
        >,
    >,
}
pub fn test_4() {
    let source : Value<p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers > = Rc::new(RefCell::new(p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers { data : DataMemberPointer::from_offset(offset_of_field!(p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement, value) as isize) , function : MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement >,)>::new(p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement::increment) ) , } )) ;
    let destination: Value<
        p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers,
    > = Rc::new(RefCell::new(
        p3_class_holding_pointers_to_members_bytes_copied_HoldsPointersToMembers {
            data: DataMemberPointer::null(),
            function: MemberFunctionPointer::null(),
        },
    ));
    {
        let mut __tmp_6 = { (destination.as_pointer()).to_any() };
        (__tmp_6).memcpy(&((source.as_pointer()).to_any()), (24usize));
        ((__tmp_6).clone())
    };
    assert!(
        ({ (*destination.borrow()).data }
            == DataMemberPointer::from_offset(offset_of_field!(
                p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement,
                value
            ) as isize))
    );
    assert!(
        ({
            ( (*destination.borrow()) . function == MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement >,)>::new(p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement::increment) ) )
        })
    );
    let obj: Value<p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement> =
        Rc::new(RefCell::new(
            p3_class_holding_pointers_to_members_bytes_copied_HasValueAndIncrement {
                padding: 1,
                value: 2,
            },
        ));
    ({ ({ ((*destination.borrow()).function).clone() }).call(LvalueRef::bind(obj.as_pointer())) });
    assert!(
        (((obj.as_pointer())
            .member::<i32>({ (*destination.borrow()).data })
            .read())
            == 3)
    );
    assert!(({ (*obj.borrow()).padding } == 1));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions {
    #[offset(0)]
    pub first_calls: i32,
    #[offset(4)]
    pub second_calls: i32,
}
impl p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions {
    pub fn first(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, first_calls).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn second(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, second_calls).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions {
    fn default() -> Self {
        {
            p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions {
                first_calls: 0,
                second_calls: 0,
            }
        }
    }
}
pub fn test_5() {
    let source : Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> > > = Rc::new(RefCell::new(MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)>::new(p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions::second) ) )) ;
    let destination : Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> > > = Rc::new(RefCell::new(MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)>::new(p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions::first) ) )) ;
    {
        let mut __tmp_7 = { (destination.as_pointer()).to_any() };
        (__tmp_7 ).memcpy(&((( source .as_pointer() ) ).to_any() ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> >>() ));
        ((__tmp_7).clone())
    };
    assert!(({ ((*destination.borrow()) == (*source.borrow())) }));
    let obj: Value<
        p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions,
    > = Rc::new(RefCell::new(
        <p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions>::default(
        ),
    ));
    ({ (*destination.borrow()).call(LvalueRef::bind(obj.as_pointer())) });
    assert!(({ (*obj.borrow()).first_calls } == 0));
    assert!(({ (*obj.borrow()).second_calls } == 1));
    let null_source : Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> > > = Rc::new(RefCell::new(MemberFunctionPointer::null() )) ;
    {
        let mut __tmp_8 = { (destination.as_pointer()).to_any() };
        (__tmp_8 ).memcpy(&((( null_source .as_pointer() ) ).to_any() ), (::std::mem::size_of::<MemberFunctionPointer< Option<unsafe fn(LvalueRef<p3_pointer_to_member_function_bytes_copied_to_other_object_HasTwoMemberFunctions >,)> >>() ));
        ((__tmp_8).clone())
    };
    assert!(({ (*destination.borrow()).is_null() }));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_3() });
    ({ test_4() });
    ({ test_5() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = base_calls_1.with(|_| ());
    let _ = override_calls_2.with(|_| ());
}
