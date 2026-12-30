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
pub struct p2_object_of_derived_class_Precedes {
    #[offset(0)]
    pub preceding: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p2_object_of_derived_class_DeclaresValue {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct p2_object_of_derived_class_InheritsValue {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p2_object_of_derived_class_Precedes,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: p2_object_of_derived_class_DeclaresValue,
    #[offset(8)]
    pub own: i32,
}
impl Upcast<p2_object_of_derived_class_Precedes> for p2_object_of_derived_class_InheritsValue {
    fn upcast(
        __p: Ptr<p2_object_of_derived_class_InheritsValue>,
    ) -> Ptr<p2_object_of_derived_class_Precedes> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p2_object_of_derived_class_InheritsValue> for p2_object_of_derived_class_Precedes {
    fn downcast(
        __p: Ptr<p2_object_of_derived_class_Precedes>,
    ) -> Ptr<p2_object_of_derived_class_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p2_object_of_derived_class_InheritsValue>(offset_of_field!(
                p2_object_of_derived_class_InheritsValue,
                __base
            ))
        })
    }
}
impl Upcast<p2_object_of_derived_class_DeclaresValue> for p2_object_of_derived_class_InheritsValue {
    fn upcast(
        __p: Ptr<p2_object_of_derived_class_InheritsValue>,
    ) -> Ptr<p2_object_of_derived_class_DeclaresValue> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<p2_object_of_derived_class_InheritsValue>
    for p2_object_of_derived_class_DeclaresValue
{
    fn downcast(
        __p: Ptr<p2_object_of_derived_class_DeclaresValue>,
    ) -> Ptr<p2_object_of_derived_class_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p2_object_of_derived_class_InheritsValue>(offset_of_field!(
                p2_object_of_derived_class_InheritsValue,
                __base_1
            ))
        })
    }
}
pub fn test_0() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p2_object_of_derived_class_DeclaresValue,
        value
    ) as isize);
    let obj: Value<p2_object_of_derived_class_InheritsValue> = Rc::new(RefCell::new(
        <p2_object_of_derived_class_InheritsValue>::default(),
    ));
    (*obj.borrow_mut()).__base.preceding = 1;
    (*obj.borrow_mut()).__base_1.value = 2;
    (*obj.borrow_mut()).own = 3;
    assert!(
        (((field_ptr!(obj.as_pointer(), __base_1))
            .member::<i32>(pm)
            .read())
            == 2)
    );
    (field_ptr!(obj.as_pointer(), __base_1))
        .member::<i32>(pm)
        .write(4);
    assert!(({ { (*obj.borrow()).__base_1 }.value } == 4));
    assert!(({ { (*obj.borrow()).__base }.preceding } == 1));
    assert!(({ (*obj.borrow()).own } == 3));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p3_arrow_star_pointer_to_derived_class_Precedes {
    #[offset(0)]
    pub preceding: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p3_arrow_star_pointer_to_derived_class_DeclaresValue {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct p3_arrow_star_pointer_to_derived_class_InheritsValue {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p3_arrow_star_pointer_to_derived_class_Precedes,
    #[offset(4)]
    #[byte_size(4)]
    pub __base_1: p3_arrow_star_pointer_to_derived_class_DeclaresValue,
    #[offset(8)]
    pub own: i32,
}
impl Upcast<p3_arrow_star_pointer_to_derived_class_Precedes>
    for p3_arrow_star_pointer_to_derived_class_InheritsValue
{
    fn upcast(
        __p: Ptr<p3_arrow_star_pointer_to_derived_class_InheritsValue>,
    ) -> Ptr<p3_arrow_star_pointer_to_derived_class_Precedes> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p3_arrow_star_pointer_to_derived_class_InheritsValue>
    for p3_arrow_star_pointer_to_derived_class_Precedes
{
    fn downcast(
        __p: Ptr<p3_arrow_star_pointer_to_derived_class_Precedes>,
    ) -> Ptr<p3_arrow_star_pointer_to_derived_class_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p3_arrow_star_pointer_to_derived_class_InheritsValue>(
                offset_of_field!(p3_arrow_star_pointer_to_derived_class_InheritsValue, __base),
            )
        })
    }
}
impl Upcast<p3_arrow_star_pointer_to_derived_class_DeclaresValue>
    for p3_arrow_star_pointer_to_derived_class_InheritsValue
{
    fn upcast(
        __p: Ptr<p3_arrow_star_pointer_to_derived_class_InheritsValue>,
    ) -> Ptr<p3_arrow_star_pointer_to_derived_class_DeclaresValue> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<p3_arrow_star_pointer_to_derived_class_InheritsValue>
    for p3_arrow_star_pointer_to_derived_class_DeclaresValue
{
    fn downcast(
        __p: Ptr<p3_arrow_star_pointer_to_derived_class_DeclaresValue>,
    ) -> Ptr<p3_arrow_star_pointer_to_derived_class_InheritsValue> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p3_arrow_star_pointer_to_derived_class_InheritsValue>(
                offset_of_field!(
                    p3_arrow_star_pointer_to_derived_class_InheritsValue,
                    __base_1
                ),
            )
        })
    }
}
pub fn test_1() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(
        p3_arrow_star_pointer_to_derived_class_DeclaresValue,
        value
    ) as isize);
    let obj: Value<p3_arrow_star_pointer_to_derived_class_InheritsValue> = Rc::new(RefCell::new(
        <p3_arrow_star_pointer_to_derived_class_InheritsValue>::default(),
    ));
    (*obj.borrow_mut()).__base.preceding = 1;
    (*obj.borrow_mut()).__base_1.value = 2;
    (*obj.borrow_mut()).own = 3;
    let mut p: Ptr<p3_arrow_star_pointer_to_derived_class_InheritsValue> = (obj.as_pointer());
    assert!(
        ((((p).map_non_null(|__p| field_ptr!(__p, __base_1)))
            .member::<i32>(pm)
            .read())
            == 2)
    );
    ((p).map_non_null(|__p| field_ptr!(__p, __base_1)))
        .member::<i32>(pm)
        .write(4);
    assert!(({ { (*obj.borrow()).__base_1 }.value } == 4));
    assert!(({ { (*obj.borrow()).__base }.preceding } == 1));
    assert!(({ (*obj.borrow()).own } == 3));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p6_member_function_call_AccumulatesCalls {
    #[offset(0)]
    pub total: i32,
}
impl p6_member_function_call_AccumulatesCalls {
    pub fn add(this: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = this.as_pointer();
        {
            field!(this, total).with_mut(|__v| *__v = *__v + amount)
        };
        return this.with(|__s| __s.total);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p6_member_function_call_AccumulatesCalls {
    fn default() -> Self {
        { p6_member_function_call_AccumulatesCalls { total: 0 } }
    }
}
pub fn test_2() {
    let mut pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p6_member_function_call_AccumulatesCalls>, i32) -> i32>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p6_member_function_call_AccumulatesCalls>, i32) -> i32,
    >::new(p6_member_function_call_AccumulatesCalls::add));
    let first: Value<p6_member_function_call_AccumulatesCalls> = Rc::new(RefCell::new(
        <p6_member_function_call_AccumulatesCalls>::default(),
    ));
    let second: Value<p6_member_function_call_AccumulatesCalls> = Rc::new(RefCell::new(
        <p6_member_function_call_AccumulatesCalls>::default(),
    ));
    assert!((({ pmf.call(LvalueRef::bind(first.as_pointer()), 3,) }) == 3));
    assert!(({ (*first.borrow()).total } == 3));
    assert!(({ (*second.borrow()).total } == 0));
    let mut p: Ptr<p6_member_function_call_AccumulatesCalls> = (second.as_pointer());
    assert!((({ pmf.call(LvalueRef::bind((p).clone()), 4,) }) == 4));
    assert!(({ (*first.borrow()).total } == 3));
    assert!(({ (*second.borrow()).total } == 4));
}
thread_local!(
    pub static base_calls_3: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static override_calls_4: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct p6_pointer_to_virtual_member_function_DeclaresVirtual {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<p6_pointer_to_virtual_member_function_DeclaresVirtual_VTable>,
}
pub struct p6_pointer_to_virtual_member_function_DeclaresVirtual_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<p6_pointer_to_virtual_member_function_DeclaresVirtual>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub run: fn(LvalueRef<p6_pointer_to_virtual_member_function_DeclaresVirtual>),
}
impl p6_pointer_to_virtual_member_function_DeclaresVirtual {
    const __VTABLE_0: p6_pointer_to_virtual_member_function_DeclaresVirtual_VTable =
        p6_pointer_to_virtual_member_function_DeclaresVirtual_VTable {
            __type: TypeInfo::of::<p6_pointer_to_virtual_member_function_DeclaresVirtual>(
                c"N37p6_pointer_to_virtual_member_function15DeclaresVirtualE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<p6_pointer_to_virtual_member_function_DeclaresVirtual>(
                    )
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            run: |__this| {
                p6_pointer_to_virtual_member_function_DeclaresVirtual::run(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
        };
    pub fn run_virtual(this: LvalueRef<p6_pointer_to_virtual_member_function_DeclaresVirtual>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this)
    }
}
impl Polymorphic for p6_pointer_to_virtual_member_function_DeclaresVirtual {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<p6_pointer_to_virtual_member_function_DeclaresVirtual>,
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
impl p6_pointer_to_virtual_member_function_DeclaresVirtual {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*base_calls_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &p6_pointer_to_virtual_member_function_DeclaresVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p6_pointer_to_virtual_member_function_DeclaresVirtual>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &p6_pointer_to_virtual_member_function_DeclaresVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p6_pointer_to_virtual_member_function_DeclaresVirtual>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &p6_pointer_to_virtual_member_function_DeclaresVirtual::__VTABLE_0,
        ));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct p6_pointer_to_virtual_member_function_OverridesVirtual {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: p6_pointer_to_virtual_member_function_DeclaresVirtual,
}
impl p6_pointer_to_virtual_member_function_OverridesVirtual {
    const __VTABLE_0: p6_pointer_to_virtual_member_function_DeclaresVirtual_VTable =
        p6_pointer_to_virtual_member_function_DeclaresVirtual_VTable {
            __type: TypeInfo::of::<p6_pointer_to_virtual_member_function_OverridesVirtual>(
                c"N37p6_pointer_to_virtual_member_function16OverridesVirtualE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<p6_pointer_to_virtual_member_function_OverridesVirtual>(
                        offset_of_field!(
                            p6_pointer_to_virtual_member_function_OverridesVirtual,
                            __base
                        ),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        p6_pointer_to_virtual_member_function_OverridesVirtual,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<p6_pointer_to_virtual_member_function_DeclaresVirtual>(
                    )
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            run: |__this| {
                p6_pointer_to_virtual_member_function_OverridesVirtual::run(LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<p6_pointer_to_virtual_member_function_OverridesVirtual>(
                            offset_of_field!(
                                p6_pointer_to_virtual_member_function_OverridesVirtual,
                                __base
                            ),
                        ),
                ))
            },
        };
    pub fn run_virtual(this: LvalueRef<p6_pointer_to_virtual_member_function_OverridesVirtual>) {
        p6_pointer_to_virtual_member_function_DeclaresVirtual::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<p6_pointer_to_virtual_member_function_DeclaresVirtual>
    for p6_pointer_to_virtual_member_function_OverridesVirtual
{
    fn upcast(
        __p: Ptr<p6_pointer_to_virtual_member_function_OverridesVirtual>,
    ) -> Ptr<p6_pointer_to_virtual_member_function_DeclaresVirtual> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p6_pointer_to_virtual_member_function_OverridesVirtual>
    for p6_pointer_to_virtual_member_function_DeclaresVirtual
{
    fn downcast(
        __p: Ptr<p6_pointer_to_virtual_member_function_DeclaresVirtual>,
    ) -> Ptr<p6_pointer_to_virtual_member_function_OverridesVirtual> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p6_pointer_to_virtual_member_function_OverridesVirtual>(
                offset_of_field!(
                    p6_pointer_to_virtual_member_function_OverridesVirtual,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for p6_pointer_to_virtual_member_function_OverridesVirtual {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<p6_pointer_to_virtual_member_function_OverridesVirtual>,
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
impl p6_pointer_to_virtual_member_function_OverridesVirtual {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*override_calls_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        p6_pointer_to_virtual_member_function_DeclaresVirtual::constructor_1(field_ptr!(
            this, __base
        ));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &p6_pointer_to_virtual_member_function_OverridesVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p6_pointer_to_virtual_member_function_OverridesVirtual>>,
    ) {
        let _a0 = _a0.const_cast();
        p6_pointer_to_virtual_member_function_DeclaresVirtual::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &p6_pointer_to_virtual_member_function_OverridesVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p6_pointer_to_virtual_member_function_OverridesVirtual>,
    ) {
        let _a0 = _a0.as_pointer();
        p6_pointer_to_virtual_member_function_DeclaresVirtual::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &p6_pointer_to_virtual_member_function_OverridesVirtual::__VTABLE_0,
        ));
    }
}
pub fn test_5() {
    let mut pmf: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p6_pointer_to_virtual_member_function_DeclaresVirtual>)>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p6_pointer_to_virtual_member_function_DeclaresVirtual>),
    >::new(
        p6_pointer_to_virtual_member_function_DeclaresVirtual::run_virtual,
    ));
    object!(
        base,
        p6_pointer_to_virtual_member_function_DeclaresVirtual::constructor_1()
    );
    object!(
        overrider,
        p6_pointer_to_virtual_member_function_OverridesVirtual::constructor_1()
    );
    ({ pmf.call(LvalueRef::bind(base.as_pointer())) });
    assert!((base_calls_3.with(|rc| *rc.borrow()) == 1));
    assert!((override_calls_4.with(|rc| *rc.borrow()) == 0));
    let ref_: Ptr<p6_pointer_to_virtual_member_function_DeclaresVirtual> =
        field_ptr!(overrider.as_pointer(), __base);
    ({ pmf.call(LvalueRef::bind((ref_).clone())) });
    assert!((base_calls_3.with(|rc| *rc.borrow()) == 1));
    assert!((override_calls_4.with(|rc| *rc.borrow()) == 1));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_0() });
    ({ test_1() });
    ({ test_2() });
    ({ test_5() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = base_calls_3.with(|_| ());
    let _ = override_calls_4.with(|_| ());
}
