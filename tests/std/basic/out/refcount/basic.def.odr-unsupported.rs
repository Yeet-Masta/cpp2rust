extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copyCount_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct HasConstexprCtor {
    #[offset(0)]
    pub m: i32,
}
impl HasConstexprCtor {
    pub fn reset() {
        copyCount_0.with(|rc| *rc.borrow_mut() = 0);
    }
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, m).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<HasConstexprCtor>>) {
        let o = o.const_cast();
        field!(this, m).write(o.with(|__s| __s.m));
        (*copyCount_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
thread_local!(
    pub static ctorCount_1: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static copyCount_2: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static dtorCount_3: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static useCount_4: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct LifetimeTracked {
    #[offset(0)]
    pub uses: i32,
}
impl LifetimeTracked {
    pub fn reset() {
        ctorCount_1.with(|rc| {
            *rc.borrow_mut() = {
                copyCount_2.with(|rc| {
                    *rc.borrow_mut() = {
                        dtorCount_3.with(|rc| {
                            *rc.borrow_mut() = {
                                useCount_4.with(|rc| *rc.borrow_mut() = 0);
                                useCount_4.with(|rc| *rc.borrow())
                            }
                        });
                        dtorCount_3.with(|rc| *rc.borrow())
                    }
                });
                copyCount_2.with(|rc| *rc.borrow())
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, uses).write(0);
        (*ctorCount_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<LifetimeTracked>>) {
        let _a0 = _a0.const_cast();
        field!(this, uses).write(0);
        (*copyCount_2.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn use_(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        field!(this, uses).with_mut(|__v| {
            __v.prefix_inc();
        });
        (*useCount_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for LifetimeTracked {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*dtorCount_3.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn test_5() {
    ({ HasConstexprCtor::reset() });
    object!(k, HasConstexprCtor::constructor_1(5));
    let mut pm: DataMemberPointer =
        DataMemberPointer::from_offset(offset_of_field!(HasConstexprCtor, m) as isize);
    let f: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(FnPtr::<fn() -> i32>::new(
        || -> i32 {
            {
                return (Rc::new(RefCell::new(( { let __v: Value<HasConstexprCtor > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); HasConstexprCtor::constructor_1(__v.as_pointer(), 5 ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) )).as_pointer().member::<i32 >(( DataMemberPointer::from_offset(offset_of_field!(HasConstexprCtor, m) as isize) ) ).read()) ;
            }
        },
    )));
    assert!((copyCount_0.with(|rc| *rc.borrow()) == 0));
    assert!(({ (({ (*f.borrow()).call() }) == 5) }));
    assert!((copyCount_0.with(|rc| *rc.borrow()) == 0));
}
thread_local!(
    pub static derived_calls_6: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct p4_1_pure_virtual_member_pointer_HasPureVirtual {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<p4_1_pure_virtual_member_pointer_HasPureVirtual_VTable>,
}
pub struct p4_1_pure_virtual_member_pointer_HasPureVirtual_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<p4_1_pure_virtual_member_pointer_HasPureVirtual>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub f: fn(LvalueRef<p4_1_pure_virtual_member_pointer_HasPureVirtual>),
}
impl p4_1_pure_virtual_member_pointer_HasPureVirtual {
    const __VTABLE_0: p4_1_pure_virtual_member_pointer_HasPureVirtual_VTable =
        p4_1_pure_virtual_member_pointer_HasPureVirtual_VTable {
            __type: TypeInfo::of::<p4_1_pure_virtual_member_pointer_HasPureVirtual>(
                c"N32p4_1_pure_virtual_member_pointer14HasPureVirtualE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<p4_1_pure_virtual_member_pointer_HasPureVirtual>()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            f: |__this| pure_virtual_call(),
        };
    pub fn f_virtual(this: LvalueRef<p4_1_pure_virtual_member_pointer_HasPureVirtual>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
}
impl Polymorphic for p4_1_pure_virtual_member_pointer_HasPureVirtual {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<p4_1_pure_virtual_member_pointer_HasPureVirtual>,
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
impl p4_1_pure_virtual_member_pointer_HasPureVirtual {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &p4_1_pure_virtual_member_pointer_HasPureVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p4_1_pure_virtual_member_pointer_HasPureVirtual>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &p4_1_pure_virtual_member_pointer_HasPureVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p4_1_pure_virtual_member_pointer_HasPureVirtual>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &p4_1_pure_virtual_member_pointer_HasPureVirtual::__VTABLE_0,
        ));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct p4_1_pure_virtual_member_pointer_OverridesPureVirtual {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: p4_1_pure_virtual_member_pointer_HasPureVirtual,
}
impl p4_1_pure_virtual_member_pointer_OverridesPureVirtual {
    const __VTABLE_0: p4_1_pure_virtual_member_pointer_HasPureVirtual_VTable =
        p4_1_pure_virtual_member_pointer_HasPureVirtual_VTable {
            __type: TypeInfo::of::<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>(
                c"N32p4_1_pure_virtual_member_pointer20OverridesPureVirtualE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>(
                        offset_of_field!(
                            p4_1_pure_virtual_member_pointer_OverridesPureVirtual,
                            __base
                        ),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>(
                    )
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<p4_1_pure_virtual_member_pointer_HasPureVirtual>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            f: |__this| {
                p4_1_pure_virtual_member_pointer_OverridesPureVirtual::f(LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>(
                            offset_of_field!(
                                p4_1_pure_virtual_member_pointer_OverridesPureVirtual,
                                __base
                            ),
                        ),
                ))
            },
        };
    pub fn f_virtual(this: LvalueRef<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>) {
        p4_1_pure_virtual_member_pointer_HasPureVirtual::f_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<p4_1_pure_virtual_member_pointer_HasPureVirtual>
    for p4_1_pure_virtual_member_pointer_OverridesPureVirtual
{
    fn upcast(
        __p: Ptr<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>,
    ) -> Ptr<p4_1_pure_virtual_member_pointer_HasPureVirtual> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>
    for p4_1_pure_virtual_member_pointer_HasPureVirtual
{
    fn downcast(
        __p: Ptr<p4_1_pure_virtual_member_pointer_HasPureVirtual>,
    ) -> Ptr<p4_1_pure_virtual_member_pointer_OverridesPureVirtual> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>(
                offset_of_field!(
                    p4_1_pure_virtual_member_pointer_OverridesPureVirtual,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for p4_1_pure_virtual_member_pointer_OverridesPureVirtual {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>,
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
impl p4_1_pure_virtual_member_pointer_OverridesPureVirtual {
    pub fn f(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*derived_calls_6.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        p4_1_pure_virtual_member_pointer_HasPureVirtual::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &p4_1_pure_virtual_member_pointer_OverridesPureVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>>,
    ) {
        let _a0 = _a0.const_cast();
        p4_1_pure_virtual_member_pointer_HasPureVirtual::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &p4_1_pure_virtual_member_pointer_OverridesPureVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p4_1_pure_virtual_member_pointer_OverridesPureVirtual>,
    ) {
        let _a0 = _a0.as_pointer();
        p4_1_pure_virtual_member_pointer_HasPureVirtual::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &p4_1_pure_virtual_member_pointer_OverridesPureVirtual::__VTABLE_0,
        ));
    }
}
pub fn test_7() {
    let mut pm: MemberFunctionPointer<
        FnPtr<fn(LvalueRef<p4_1_pure_virtual_member_pointer_HasPureVirtual>)>,
    > = MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p4_1_pure_virtual_member_pointer_HasPureVirtual>),
    >::new(
        p4_1_pure_virtual_member_pointer_HasPureVirtual::f_virtual
    ));
    object!(
        d,
        p4_1_pure_virtual_member_pointer_OverridesPureVirtual::constructor_1()
    );
    let mut p: Ptr<p4_1_pure_virtual_member_pointer_HasPureVirtual> =
        (field_ptr!(d.as_pointer(), __base));
    ({ pm.call(LvalueRef::bind((p).clone())) });
    assert!((derived_calls_6.with(|rc| *rc.borrow()) == 1));
}
thread_local!(
    pub static base_calls_8: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static derived_calls_9: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct p4_1_pure_virtual_qualified_call_HasPureVirtual {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<p4_1_pure_virtual_qualified_call_HasPureVirtual_VTable>,
}
pub struct p4_1_pure_virtual_qualified_call_HasPureVirtual_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<p4_1_pure_virtual_qualified_call_HasPureVirtual>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub f: fn(LvalueRef<p4_1_pure_virtual_qualified_call_HasPureVirtual>),
}
impl p4_1_pure_virtual_qualified_call_HasPureVirtual {
    const __VTABLE_0: p4_1_pure_virtual_qualified_call_HasPureVirtual_VTable =
        p4_1_pure_virtual_qualified_call_HasPureVirtual_VTable {
            __type: TypeInfo::of::<p4_1_pure_virtual_qualified_call_HasPureVirtual>(
                c"N32p4_1_pure_virtual_qualified_call14HasPureVirtualE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<p4_1_pure_virtual_qualified_call_HasPureVirtual>()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            f: |__this| pure_virtual_call(),
        };
    pub fn f_virtual(this: LvalueRef<p4_1_pure_virtual_qualified_call_HasPureVirtual>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
        __f(this)
    }
}
impl Polymorphic for p4_1_pure_virtual_qualified_call_HasPureVirtual {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<p4_1_pure_virtual_qualified_call_HasPureVirtual>,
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
impl p4_1_pure_virtual_qualified_call_HasPureVirtual {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &p4_1_pure_virtual_qualified_call_HasPureVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p4_1_pure_virtual_qualified_call_HasPureVirtual>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &p4_1_pure_virtual_qualified_call_HasPureVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p4_1_pure_virtual_qualified_call_HasPureVirtual>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &p4_1_pure_virtual_qualified_call_HasPureVirtual::__VTABLE_0,
        ));
    }
}
impl p4_1_pure_virtual_qualified_call_HasPureVirtual {
    pub fn f(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*base_calls_8.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct p4_1_pure_virtual_qualified_call_OverridesPureVirtual {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: p4_1_pure_virtual_qualified_call_HasPureVirtual,
}
impl p4_1_pure_virtual_qualified_call_OverridesPureVirtual {
    const __VTABLE_0: p4_1_pure_virtual_qualified_call_HasPureVirtual_VTable =
        p4_1_pure_virtual_qualified_call_HasPureVirtual_VTable {
            __type: TypeInfo::of::<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>(
                c"N32p4_1_pure_virtual_qualified_call20OverridesPureVirtualE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>(
                        offset_of_field!(
                            p4_1_pure_virtual_qualified_call_OverridesPureVirtual,
                            __base
                        ),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>(
                    )
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<p4_1_pure_virtual_qualified_call_HasPureVirtual>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            f: |__this| {
                p4_1_pure_virtual_qualified_call_OverridesPureVirtual::f(LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>(
                            offset_of_field!(
                                p4_1_pure_virtual_qualified_call_OverridesPureVirtual,
                                __base
                            ),
                        ),
                ))
            },
        };
    pub fn f_virtual(this: LvalueRef<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>) {
        p4_1_pure_virtual_qualified_call_HasPureVirtual::f_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<p4_1_pure_virtual_qualified_call_HasPureVirtual>
    for p4_1_pure_virtual_qualified_call_OverridesPureVirtual
{
    fn upcast(
        __p: Ptr<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>,
    ) -> Ptr<p4_1_pure_virtual_qualified_call_HasPureVirtual> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>
    for p4_1_pure_virtual_qualified_call_HasPureVirtual
{
    fn downcast(
        __p: Ptr<p4_1_pure_virtual_qualified_call_HasPureVirtual>,
    ) -> Ptr<p4_1_pure_virtual_qualified_call_OverridesPureVirtual> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>(
                offset_of_field!(
                    p4_1_pure_virtual_qualified_call_OverridesPureVirtual,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for p4_1_pure_virtual_qualified_call_OverridesPureVirtual {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>,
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
impl p4_1_pure_virtual_qualified_call_OverridesPureVirtual {
    pub fn f(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*derived_calls_9.with(Value::clone).borrow_mut()).prefix_inc();
        ({
            p4_1_pure_virtual_qualified_call_HasPureVirtual::f(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        p4_1_pure_virtual_qualified_call_HasPureVirtual::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &p4_1_pure_virtual_qualified_call_OverridesPureVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>>,
    ) {
        let _a0 = _a0.const_cast();
        p4_1_pure_virtual_qualified_call_HasPureVirtual::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &p4_1_pure_virtual_qualified_call_OverridesPureVirtual::__VTABLE_0,
        ));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p4_1_pure_virtual_qualified_call_OverridesPureVirtual>,
    ) {
        let _a0 = _a0.as_pointer();
        p4_1_pure_virtual_qualified_call_HasPureVirtual::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &p4_1_pure_virtual_qualified_call_OverridesPureVirtual::__VTABLE_0,
        ));
    }
}
pub fn test_10() {
    object!(
        d,
        p4_1_pure_virtual_qualified_call_OverridesPureVirtual::constructor_1()
    );
    let mut p: Ptr<p4_1_pure_virtual_qualified_call_HasPureVirtual> =
        (field_ptr!(d.as_pointer(), __base));
    ({ p4_1_pure_virtual_qualified_call_HasPureVirtual::f_virtual(LvalueRef::bind((p).clone())) });
    assert!((derived_calls_9.with(|rc| *rc.borrow()) == 1));
    assert!((base_calls_8.with(|rc| *rc.borrow()) == 1));
    ({
        p4_1_pure_virtual_qualified_call_HasPureVirtual::f(LvalueRef::bind(field_ptr!(
            d.as_pointer(),
            __base
        )))
    });
    assert!((derived_calls_9.with(|rc| *rc.borrow()) == 1));
    assert!((base_calls_8.with(|rc| *rc.borrow()) == 2));
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct p6_evaluated_binding_is_captured_HasTwoMembers {
    #[offset(0)]
    #[byte_size(4)]
    pub a: LifetimeTracked,
    #[offset(4)]
    #[byte_size(4)]
    pub b: LifetimeTracked,
}
impl p6_evaluated_binding_is_captured_HasTwoMembers {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<p6_evaluated_binding_is_captured_HasTwoMembers>>,
    ) {
        let _a0 = _a0.const_cast();
        LifetimeTracked::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        LifetimeTracked::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<p6_evaluated_binding_is_captured_HasTwoMembers>,
    ) {
        let _a0 = _a0.as_pointer();
        LifetimeTracked::constructor_2(field_ptr!(this, a), LvalueRef::bind(field_ptr!(_a0, a)));
        LifetimeTracked::constructor_2(field_ptr!(this, b), LvalueRef::bind(field_ptr!(_a0, b)));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        LifetimeTracked::constructor_1(field_ptr!(this, a));
        LifetimeTracked::constructor_1(field_ptr!(this, b));
    }
}
pub fn test_11() {
    ({ LifetimeTracked::reset() });
    object!(p, (p6_evaluated_binding_is_captured_HasTwoMembers), |p| {
        LifetimeTracked::constructor_1(field_ptr!(p.clone(), a));
        LifetimeTracked::constructor_1(field_ptr!(p.clone(), b));
    });
    assert!((ctorCount_1.with(|rc| *rc.borrow()) == 2));
    let __decomp_12: Ptr<p6_evaluated_binding_is_captured_HasTwoMembers> = p.as_pointer();
    assert!((copyCount_2.with(|rc| *rc.borrow()) == 0));
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
        {
            #[copy_constructor(LifetimeTracked::constructor_2)]
            let a: Value<LifetimeTracked> = Rc::new(RefCell::new({
                let __v: Value<LifetimeTracked> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                LifetimeTracked::constructor_2(
                    __v.as_pointer(),
                    LvalueRef::bind(field_ptr!(__decomp_12, a)),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
        },
        || {
            ({ LifetimeTracked::use_(LvalueRef::bind(a.as_pointer())) });
        }
    )));
    let _dtor_f = DestroyGuard::new(&f);
    assert!((copyCount_2.with(|rc| *rc.borrow()) == 1));
    ({ (*f.borrow()).call() });
    assert!((copyCount_2.with(|rc| *rc.borrow()) == 1));
    assert!((useCount_4.with(|rc| *rc.borrow()) == 1));
    assert!(({ (*p.borrow()).a.uses } == 0));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_5() });
    ({ test_7() });
    ({ test_10() });
    ({ test_11() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = copyCount_0.with(|_| ());
    let _ = ctorCount_1.with(|_| ());
    let _ = copyCount_2.with(|_| ());
    let _ = dtorCount_3.with(|_| ());
    let _ = useCount_4.with(|_| ());
    let _ = derived_calls_6.with(|_| ());
    let _ = base_calls_8.with(|_| ());
    let _ = derived_calls_9.with(|_| ());
}
