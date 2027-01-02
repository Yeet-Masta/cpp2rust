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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, name_).cloned();
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0;
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: Ptr<i8> = field!(this, name_).cloned();
            'loop_: while ((c.read()) as i32) != 0 {
                'for_body: {
                    hash = (({ hash } ^ { ((c.read()) as u8) as usize }) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0;
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0;
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = field!(this, name_).cloned();
        let mut b: Ptr<i8> = field!(other, name_).cloned();
        'loop_: while (((a.read()) as i32) != 0) && ({ (a.read()) as i32 } == { (b.read()) as i32 })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return { ((a.read()) as u8) as i32 } - { ((b.read()) as u8) as i32 };
    }
}
impl std_function_int__int__ {
    pub fn constructor_5_1(this: Ptr<Self>, f: FnPtr<fn(i32) -> i32>) {
        field!(this, callable_)
            .write({ std_function_int__int__::make_17_int__ref__int_((f).clone()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int__int_>,
}
impl std_function_int__int__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            std::process::abort();
        }
        return {
            std___cpp2rust_callable_base_int__int_::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                args,
            )
        };
    }
    pub fn operator_assign_10_struct_Tag_0(
        this: LvalueRef<Self>,
        f: RvalueRef<Tag_>,
    ) -> LvalueRef<std_function_int__int__> {
        let this = this.as_pointer();
        let f = f.as_pointer();
        let mut callable: Ptr<std___cpp2rust_callable_base_int__int_> =
            { std_function_int__int__::make_17_struct_Tag(RvalueRef::bind((f).clone())) };
        {
            let __p = field!(this, callable_).cloned();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        field!(this, callable_).write((callable).clone());
        return LvalueRef::bind((this).clone());
    }
    pub fn target_15_int__ptr__int_(this: LvalueRef<Self>) -> Ptr<FnPtr<fn(i32) -> i32>> {
        let this = this.as_pointer();
        {
            {
                let mut found: Ptr<std___cpp2rust_callable_int__ptr__int___int__int_> = {
                    let __p = field!(this, callable_).cloned();
                    if __p.is_null() {
                        Ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>::null()
                    } else {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__cast;
                        __f(
                            __p.clone(),
                            ::std::any::TypeId::of::<
                                std___cpp2rust_callable_int__ptr__int___int__int_,
                            >(),
                        )
                        .map_or(
                            Ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>::null(),
                            |__r| *__r.downcast().unwrap(),
                        )
                    }
                };
                if !(found).is_null() {
                    return {
                        std___cpp2rust_callable_int__ptr__int___int__int_::object(LvalueRef::bind(
                            found,
                        ))
                    };
                }
            }
        }
        return Ptr::<FnPtr<fn(i32) -> i32>>::null();
    }
    pub fn target_15_struct_Tag(this: LvalueRef<Self>) -> Ptr<Tag_> {
        let this = this.as_pointer();
        {
            {
                let mut found: Ptr<std___cpp2rust_callable_Tag__int__int_> = {
                    let __p = field!(this, callable_).cloned();
                    if __p.is_null() {
                        Ptr::<std___cpp2rust_callable_Tag__int__int_>::null()
                    } else {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__cast;
                        __f(
                            __p.clone(),
                            ::std::any::TypeId::of::<std___cpp2rust_callable_Tag__int__int_>(),
                        )
                        .map_or(
                            Ptr::<std___cpp2rust_callable_Tag__int__int_>::null(),
                            |__r| *__r.downcast().unwrap(),
                        )
                    }
                };
                if !(found).is_null() {
                    return {
                        std___cpp2rust_callable_Tag__int__int_::object(LvalueRef::bind(found))
                    };
                }
            }
        }
        return Ptr::<Tag_>::null();
    }
    pub fn target_16_struct_Tag(this: LvalueRef<Const<Self>>) -> Ptr<Tag_> {
        let this = this.const_cast();
        return { std_function_int__int__::target_15_struct_Tag(LvalueRef::bind((this).clone())) };
    }
    fn make_17_int__ref__int_(
        f: FnPtr<fn(i32) -> i32>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        {}
        return {
            temporary!(__tmp_0: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int__ptr__int___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_int__ptr__int___int__int_::constructor_2(__p.clone(), RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new((f ).clone()))) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base))
        };
    }
    fn make_17_struct_Tag(f: RvalueRef<Tag_>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_Tag__int__int_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_callable_Tag__int__int_::constructor_2(
                __p.clone(),
                RvalueRef::bind((f).clone()),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
}
impl Destructible for std_function_int__int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, callable_).cloned();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_int__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_int__int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_int__int_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_int__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_callable_int__ptr__int___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                c"St19__cpp2rust_callableIPFiiEiJiEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                        offset_of_field!(std___cpp2rust_callable_int__ptr__int___int__int_, __base),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_int__ptr__int___int__int_>()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                        offset_of_field!(std___cpp2rust_callable_int__ptr__int___int__int_, __base),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                        offset_of_field!(std___cpp2rust_callable_int__ptr__int___int__int_, __base),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable_int__ptr__int___int__int_::call(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                                offset_of_field!(
                                    std___cpp2rust_callable_int__ptr__int___int__int_,
                                    __base
                                ),
                            ),
                    ),
                    __a0,
                )
            },
            clone: |__this| {
                std___cpp2rust_callable_int__ptr__int___int__int_::clone(LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                            offset_of_field!(
                                std___cpp2rust_callable_int__ptr__int___int__int_,
                                __base
                            ),
                        ),
                ))
            },
            type_: |__this| {
                std___cpp2rust_callable_int__ptr__int___int__int_::type_(LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<std___cpp2rust_callable_int__ptr__int___int__int_>(
                            offset_of_field!(
                                std___cpp2rust_callable_int__ptr__int___int__int_,
                                __base
                            ),
                        ),
                ))
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_int__ptr__int___int__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__int___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(f.read());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(f.read());
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return { field!(this, f_).cloned().call(args) };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int__ptr__int___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_int__ptr__int___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"PFiiE")) }).const_cast(),
        );
    }
    pub fn object(this: LvalueRef<Self>) -> Ptr<FnPtr<fn(i32) -> i32>> {
        let this = this.as_pointer();
        return field_ptr!(this, f_);
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int__ptr__int___int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(field!(_a0, f_).cloned());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_int__ptr__int___int__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_callable_Tag__int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(4)]
    f_: Tag_,
}
impl std___cpp2rust_callable_Tag__int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_Tag__int__int_>(
                c"St19__cpp2rust_callableI3TagiJiEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_Tag__int__int_>(
                    offset_of_field!(std___cpp2rust_callable_Tag__int__int_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_Tag__int__int_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_Tag__int__int_>(
                    offset_of_field!(std___cpp2rust_callable_Tag__int__int_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_Tag__int__int_>(
                    offset_of_field!(std___cpp2rust_callable_Tag__int__int_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable_Tag__int__int_::call(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std___cpp2rust_callable_Tag__int__int_>(
                                offset_of_field!(std___cpp2rust_callable_Tag__int__int_, __base),
                            ),
                    ),
                    __a0,
                )
            },
            clone: |__this| {
                std___cpp2rust_callable_Tag__int__int_::clone(LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_callable_Tag__int__int_>(
                        offset_of_field!(std___cpp2rust_callable_Tag__int__int_, __base),
                    ),
                ))
            },
            type_: |__this| {
                std___cpp2rust_callable_Tag__int__int_::type_(LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_callable_Tag__int__int_>(
                        offset_of_field!(std___cpp2rust_callable_Tag__int__int_, __base),
                    ),
                ))
            },
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_Tag__int__int_>, __a0: i32) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_Tag__int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_Tag__int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable_Tag__int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_Tag__int__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Tag__int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_Tag__int__int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Tag__int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<Tag_>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_Tag__int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(f.read());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<Tag_>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_Tag__int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(*f.upgrade().deref());
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return { Tag_::operator_call(LvalueRef::bind(field_ptr!(this, f_)), args) };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_Tag__int__int_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_callable_Tag__int__int_::constructor_1(
                __p.clone(),
                LvalueRef::bind(field_ptr!(this, f_)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"3Tag")) }).const_cast(),
        );
    }
    pub fn object(this: LvalueRef<Self>) -> Ptr<Tag_> {
        let this = this.as_pointer();
        return field_ptr!(this, f_);
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_Tag__int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_Tag__int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(field!(_a0, f_).read());
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable_Tag__int__int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_Tag__int__int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_ });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_time_fields {
    #[offset(0)]
    pub has_half: bool,
    #[offset(1)]
    pub is_afternoon: bool,
    #[offset(2)]
    pub has_century: bool,
    #[offset(3)]
    pub has_short_year: bool,
    #[offset(4)]
    pub has_month: bool,
    #[offset(5)]
    pub has_day: bool,
    #[offset(6)]
    pub has_weekday: bool,
    #[offset(7)]
    pub has_yearday: bool,
    #[offset(8)]
    pub completes: bool,
    #[offset(9)]
    pub week_kind: i8,
    #[offset(12)]
    pub week: i32,
    #[offset(16)]
    pub century: i32,
    #[offset(20)]
    pub short_year: i32,
}
impl std___cpp2rust_time_fields {
    pub fn __add(this: LvalueRef<Self>, mut kind: i8, time: LvalueRef<libcc2rs::Tm>) {
        let this = this.as_pointer();
        let time = time.as_pointer();
        'switch: {
            match { kind as i32 } {
                __v if __v == (('p' as i8) as i32) || __v == (('r' as i8) as i32) => {
                    field!(this, has_half).write(true);
                    field!(this, is_afternoon).write(field!(time, tm_hour).read() >= 12);
                    break 'switch;
                }
                __v if __v == (('I' as i8) as i32) || __v == (('l' as i8) as i32) => {
                    if (field!(this, has_half).read()) && (field!(this, is_afternoon).read()) {
                        field!(time, tm_hour).write((field!(time, tm_hour).read() % 12) + 12);
                    }
                    break 'switch;
                }
                __v if __v == (('C' as i8) as i32) => {
                    field!(this, completes).write(true);
                    field!(this, has_century).write(true);
                    field!(this, century).write((field!(time, tm_year).read() + 1900) / 100);
                    if field!(this, has_short_year).read() {
                        {
                            let __rhs = field!(this, short_year).read();
                            field!(time, tm_year).with_mut(|__v| *__v = *__v + __rhs)
                        };
                    }
                    break 'switch;
                }
                __v if __v == (('y' as i8) as i32) => {
                    field!(this, completes).write(true);
                    field!(this, has_short_year).write(true);
                    field!(this, short_year).write((field!(time, tm_year).read() + 1900) % 100);
                    if field!(this, has_century).read() {
                        field!(time, tm_year).write(
                            ((field!(this, century).read() * 100)
                                + field!(this, short_year).read())
                                - 1900,
                        );
                    }
                    break 'switch;
                }
                __v if __v == (('Y' as i8) as i32) => {
                    field!(this, completes).write(true);
                    break 'switch;
                }
                __v if __v == (('b' as i8) as i32)
                    || __v == (('B' as i8) as i32)
                    || __v == (('h' as i8) as i32)
                    || __v == (('m' as i8) as i32) =>
                {
                    let __rhs = {
                        field!(this, has_month).write(true);
                        field!(this, has_month).read()
                    };
                    field!(this, completes).write(__rhs);
                    break 'switch;
                }
                __v if __v == (('d' as i8) as i32) || __v == (('e' as i8) as i32) => {
                    let __rhs = {
                        field!(this, has_day).write(true);
                        field!(this, has_day).read()
                    };
                    field!(this, completes).write(__rhs);
                    break 'switch;
                }
                __v if __v == (('a' as i8) as i32)
                    || __v == (('A' as i8) as i32)
                    || __v == (('u' as i8) as i32)
                    || __v == (('w' as i8) as i32) =>
                {
                    field!(this, has_weekday).write(true);
                    break 'switch;
                }
                __v if __v == (('j' as i8) as i32) => {
                    field!(this, has_yearday).write(true);
                    break 'switch;
                }
                __v if __v == (('U' as i8) as i32) || __v == (('W' as i8) as i32) => {
                    field!(this, week_kind).write(kind);
                    break 'switch;
                }
                __v if __v == (('D' as i8) as i32)
                    || __v == (('F' as i8) as i32)
                    || __v == (('c' as i8) as i32)
                    || __v == (('x' as i8) as i32) =>
                {
                    let __rhs = {
                        let __rhs = {
                            field!(this, has_day).write(true);
                            field!(this, has_day).read()
                        };
                        field!(this, has_month).write(__rhs);
                        field!(this, has_month).read()
                    };
                    field!(this, completes).write(__rhs);
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    pub fn __complete(this: LvalueRef<Self>, time: LvalueRef<libcc2rs::Tm>) {
        let this = this.as_pointer();
        let time = time.as_pointer();
        let mut year: i64 = (field!(time, tm_year).read() as i64) + 1900_i64;
        let mut is_leap: bool = ((year % 4_i64) == 0_i64)
            && (((year % 100_i64) != 0_i64) || ((year % 400_i64) == 0_i64));
        let mut has_date: bool = (field!(this, has_month).read()) && (field!(this, has_day).read());
        if ((field!(this, week_kind).read() as i32) != 0)
            && (field!(this, has_weekday).read())
            && (!(field!(this, has_yearday).read()))
        {
            let mut start: i32 = if (field!(this, week_kind).read() as i32) == (('U' as i8) as i32)
            {
                0
            } else {
                1
            };
            let __rhs = {
                (((7 + start) - ({ std___cpp2rust_time_fields::__weekday(year, 0) })) % 7)
                    + ((field!(this, week).read() - 1) * 7)
            } + { (({ field!(time, tm_wday).read() } - { start }) + 7) % 7 };
            field!(time, tm_yday).write(__rhs);
            field!(this, has_yearday).write(true);
        } else if !(field!(this, completes).read()) {
            return;
        }
        if (!(has_date)) && (field!(this, has_yearday).read()) {
            let mut month: i32 = 0;
            let mut days: i32 = field!(time, tm_yday).read();
            'loop_: while (month < 11)
                && (days >= ({ std___cpp2rust_time_fields::__days_of(month, is_leap) }))
            {
                days -= { std___cpp2rust_time_fields::__days_of(month, is_leap) };
                month.prefix_inc();
            }
            if !(field!(this, has_month).read()) {
                field!(time, tm_mon).write(month);
            }
            if !(field!(this, has_day).read()) {
                field!(time, tm_mday).write(days + 1);
            }
        }
        if (field!(time, tm_mon).read() < 0) || (field!(time, tm_mon).read() > 11) {
            return;
        }
        let mut days: i32 = field!(time, tm_mday).read() - 1;
        {
            let mut month: i32 = 0;
            'loop_: while { month } < { field!(time, tm_mon).read() } {
                'for_body: {
                    days += { std___cpp2rust_time_fields::__days_of(month, is_leap) };
                }
                month.prefix_inc();
            }
        }
        if !(field!(this, has_weekday).read()) {
            let __rhs = { std___cpp2rust_time_fields::__weekday(year, days) };
            field!(time, tm_wday).write(__rhs);
        }
        if !(field!(this, has_yearday).read()) {
            field!(time, tm_yday).write(days);
        }
    }
    pub fn __weekday(mut year: i64, mut yearday: i32) -> i32 {
        let mut before: i64 = year + 399_i64;
        return ((((((before + (before / 4_i64)) - (before / 100_i64)) + (before / 400_i64))
            + 1_i64)
            + (yearday as i64))
            % 7_i64) as i32;
    }
    pub fn __days_of(mut month: i32, mut is_leap: bool) -> i32 {
        return if month == 1 {
            if is_leap { 29 } else { 28 }
        } else {
            31 - (((month == 3) || (month == 5) || (month == 8) || (month == 10)) as i32)
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_time_fields {
    fn default() -> Self {
        {
            std___cpp2rust_time_fields {
                has_half: false,
                is_afternoon: false,
                has_century: false,
                has_short_year: false,
                has_month: false,
                has_day: false,
                has_weekday: false,
                has_yearday: false,
                completes: false,
                week_kind: 0_i8,
                week: 0,
                century: 0,
                short_year: 0,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i8>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char__std_char_traits_char__::__length((chars).clone())
        });
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_1: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_1 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_2(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
impl Default for std_basic_string_view_char__std_char_traits_char__ {
    fn default() -> Self {
        {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: Ptr::<i8>::null(),
                size_: 0_usize,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std___cpp2rust_change_flags {
    #[offset(0)]
    pub flags: i32,
    #[offset(4)]
    pub mask: i32,
}
pub fn operator_shl_3(
    stream: LvalueRef<Stream>,
    mut change: std___cpp2rust_change_flags,
) -> LvalueRef<Stream> {
    let stream = stream.as_pointer();
    {
        let mut __tmp_2 = { change.flags };
        let mut __tmp_3 = { change.mask };
        stream.with_mut(|__v: &mut Stream| __v.set_flags(__tmp_2, __tmp_3))
    };
    return LvalueRef::bind((stream).clone());
}
pub fn setiosflags_4(mut mask: i32) -> std___cpp2rust_change_flags {
    return std___cpp2rust_change_flags {
        flags: mask,
        mask: mask,
    };
}
pub fn resetiosflags_5(mut mask: i32) -> std___cpp2rust_change_flags {
    return std___cpp2rust_change_flags {
        flags: ((0) as i32),
        mask: mask,
    };
}
pub fn setbase_6(mut base: i32) -> std___cpp2rust_change_flags {
    return std___cpp2rust_change_flags {
        flags: if base == 8 {
            Stream::OCT
        } else {
            if base == 10 {
                Stream::DEC
            } else {
                if base == 16 { Stream::HEX } else { (0) as i32 }
            }
        },
        mask: ((Stream::OCT) | (Stream::DEC)) | (Stream::HEX),
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std___cpp2rust_put_time {
    #[offset(0)]
    #[byte_size(8)]
    pub time: Ptr<libcc2rs::Tm>,
    #[offset(8)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
}
pub fn put_time_7(mut time: Ptr<libcc2rs::Tm>, mut format: Ptr<i8>) -> std___cpp2rust_put_time {
    return std___cpp2rust_put_time {
        time: (time).clone(),
        format: (format).clone(),
    };
}
pub fn operator_shl_8(
    stream: LvalueRef<Stream>,
    put: LvalueRef<Const<std___cpp2rust_put_time>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_pointer();
    let put = put.const_cast();
    let format: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (field!(put, format).cloned()).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_format = DestroyGuard::new(&format);
    format.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).push(' ' as i8);
        (*__b0).push(0)
    });
    let text: Value<Vec<i8>> = Rc::new(RefCell::new(
        vec!['\0' as i8; (128_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    ));
    let _dtor_text = DestroyGuard::new(&text);
    let mut size: usize = {
        let mut __tmp_4 = { text.decay().offset(0_usize) };
        let mut __tmp_5 = { (*text.borrow()).len() - 1 };
        let mut __tmp_6 = { format.decay() };
        let __dt = (field!(put, time).cloned()).with(|__tm| __tm.to_civil());
        let __text = match __dt {
            Ok(__d) => (__tmp_6).with_c_bytes(|__fmt| {
                __fmt
                    .utf8_chunks()
                    .map(|__c| {
                        jiff::fmt::strtime::format(__c.valid(), __d)
                            .map(|__s| [__s.as_bytes(), __c.invalid()].concat())
                    })
                    .collect::<Result<Vec<_>, _>>()
                    .map_or(Vec::new(), |__v| __v.concat())
            }),
            Err(_) => Vec::new(),
        };
        if __text.is_empty() || __text.len() + 1 > (__tmp_5) {
            0
        } else {
            (__tmp_4).write_c_bytes(&__text);
            elem!(__tmp_4, __text.len()).write(0);
            __text.len()
        }
    };
    'loop_: while size == 0_usize {
        {
            let mut __tmp_7 = { (2_usize).wrapping_mul((*text.borrow()).len() - 1) };
            text.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).resize((__tmp_7) as usize, 0);
                (*__b0).push(0)
            })
        };
        size = {
            let mut __tmp_8 = { text.decay().offset(0_usize) };
            let mut __tmp_9 = { (*text.borrow()).len() - 1 };
            let mut __tmp_10 = { format.decay() };
            let __dt = (field!(put, time).cloned()).with(|__tm| __tm.to_civil());
            let __text = match __dt {
                Ok(__d) => (__tmp_10).with_c_bytes(|__fmt| {
                    __fmt
                        .utf8_chunks()
                        .map(|__c| {
                            jiff::fmt::strtime::format(__c.valid(), __d)
                                .map(|__s| [__s.as_bytes(), __c.invalid()].concat())
                        })
                        .collect::<Result<Vec<_>, _>>()
                        .map_or(Vec::new(), |__v| __v.concat())
                }),
                Err(_) => Vec::new(),
            };
            if __text.is_empty() || __text.len() + 1 > (__tmp_9) {
                0
            } else {
                (__tmp_8).write_c_bytes(&__text);
                elem!(__tmp_8, __text.len()).write(0);
                __text.len()
            }
        };
    }
    {
        let mut __tmp_11 = { text.decay() };
        let __bytes: Vec<u8> = (0..(((size).wrapping_sub(1_usize)) as i64) as usize)
            .map(|__i| (__tmp_11).offset(__i).read() as u8)
            .collect();
        stream.with_mut(|__v: &mut Stream| __v.write_bytes(&__bytes));
    };
    return LvalueRef::bind((stream).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std___cpp2rust_get_time {
    #[offset(0)]
    #[byte_size(8)]
    pub time: Ptr<libcc2rs::Tm>,
    #[offset(8)]
    #[byte_size(8)]
    pub format: Ptr<i8>,
}
pub fn get_time_9(mut time: Ptr<libcc2rs::Tm>, mut format: Ptr<i8>) -> std___cpp2rust_get_time {
    return std___cpp2rust_get_time {
        time: (time).clone(),
        format: (format).clone(),
    };
}
pub fn __cpp2rust_skip_spaces_10(stream: LvalueRef<Stream>) {
    let stream = stream.as_pointer();
    'loop_: while ((*stream.upgrade().deref()).is_good())
        && (libcc2rs::ctype::isspace(stream.with_mut(|__v: &mut Stream| __v.peek())) != 0)
    {
        stream.with_mut(|__v: &mut Stream| __v.get());
    }
}
pub fn __cpp2rust_get_number_11(
    stream: LvalueRef<Stream>,
    mut digits: i32,
    mut min: i32,
    mut max: i32,
    value: LvalueRef<i32>,
) -> bool {
    let stream = stream.as_pointer();
    let value = value.as_pointer();
    let mut number: i32 = 0;
    let mut read: i32 = 0;
    'loop_: while (read < digits)
        && ((*stream.upgrade().deref()).is_good())
        && (libcc2rs::ctype::isdigit(stream.with_mut(|__v: &mut Stream| __v.peek())) != 0)
    {
        if ({
            ({ 10 * number } + {
                stream.with_mut(|__v: &mut Stream| __v.peek()) - (('0' as i8) as i32)
            })
        } > { max })
        {
            return false;
        }
        number = { 10 * number } + {
            stream.with_mut(|__v: &mut Stream| __v.get()) - (('0' as i8) as i32)
        };
        read.prefix_inc();
    }
    if (read == 0) || (number < min) {
        return false;
    }
    value.write(number);
    return true;
}
pub fn __cpp2rust_get_name_12(
    stream: LvalueRef<Stream>,
    mut names: Ptr<Ptr<i8>>,
    mut count: i32,
    value: LvalueRef<i32>,
) -> bool {
    let stream = stream.as_pointer();
    let value = value.as_pointer();
    let name: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_name = DestroyGuard::new(&name);
    'loop_: while ((*stream.upgrade().deref()).is_good())
        && (libcc2rs::ctype::isalpha(stream.with_mut(|__v: &mut Stream| __v.peek())) != 0)
    {
        {
            let mut __tmp_12 =
                { (libcc2rs::ctype::tolower(stream.with_mut(|__v: &mut Stream| __v.get()))) as i8 };
            name.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_12);
                (*__b0).push(0)
            })
        };
    }
    {
        let mut i: i32 = 0;
        'loop_: while i < count {
            'for_body: {
                let candidate: Value<Vec<i8>> = Rc::new(RefCell::new({
                    let mut __bytes = (elem!(names, i).read()).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }));
                let _dtor_candidate = DestroyGuard::new(&candidate);
                if {
                    temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ((&(*name.borrow())) == (&(*candidate.borrow())))
                        || ((count != 2)
                            && ((&(*name.borrow()))
                                == (&(*temporary!(
                                    __tmp_13 = Rc::new(RefCell::new({
                                        let mut __tmp1 = (*candidate.borrow())[(0_usize)
                                            ..::std::cmp::min(
                                                (0_usize).saturating_add(3_usize),
                                                (*candidate.borrow()).len().saturating_sub(1),
                                            )]
                                            .to_vec();
                                        __tmp1.push(0);
                                        __tmp1
                                    }))
                                )
                                .upgrade()
                                .deref()))))
                } {
                    value.write(i);
                    return true;
                }
            }
            i.prefix_inc();
        }
    }
    return false;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std___cpp2rust_time_reader {
    #[offset(0)]
    #[byte_size(8)]
    pub stream: Ptr<Stream>,
    #[offset(8)]
    #[byte_size(8)]
    pub time: Ptr<libcc2rs::Tm>,
    #[offset(16)]
    pub afternoon: bool,
    #[offset(17)]
    pub half_day: bool,
    #[offset(20)]
    #[byte_size(24)]
    pub fields: std___cpp2rust_time_fields,
}
impl std___cpp2rust_time_reader {
    pub fn constructor_1(
        this: Ptr<Self>,
        stream: LvalueRef<Stream>,
        time: LvalueRef<libcc2rs::Tm>,
    ) {
        let stream = stream.as_pointer();
        let time = time.as_pointer();
        field!(this, stream).write((stream).clone());
        field!(this, time).write((time).clone());
        field!(this, afternoon).write(false);
        field!(this, half_day).write(false);
        field!(this, fields).write(<std___cpp2rust_time_fields>::default());
    }
    pub fn read(this: LvalueRef<Self>, mut format: Ptr<i8>) -> bool {
        let this = this.as_pointer();
        let value: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((format.read()) as i32) != (('\0' as i8) as i32) {
            'for_body: {
                if libcc2rs::ctype::isspace(((format.read()) as u8) as i32) != 0 {
                    {
                        __cpp2rust_skip_spaces_10(LvalueRef::bind(
                            (field!(this, stream).cloned()).clone(),
                        ))
                    };
                    break 'for_body;
                }
                if ((format.read()) as i32) != (('%' as i8) as i32) {
                    if {
                        libcc2rs::ctype::tolower(
                            field!(this, stream)
                                .cloned()
                                .with_mut(|__v: &mut Stream| __v.peek()),
                        )
                    } != { libcc2rs::ctype::tolower(((format.read()) as u8) as i32) }
                    {
                        return false;
                    }
                    field!(this, stream)
                        .cloned()
                        .with_mut(|__v: &mut Stream| __v.get());
                    break 'for_body;
                }
                format.prefix_inc();
                if (((format.read()) as i32) == (('E' as i8) as i32))
                    || (((format.read()) as i32) == (('O' as i8) as i32))
                {
                    format.prefix_inc();
                }
                let mut good: bool = true;
                switch!(match (format.read()) as i32 {
                    __v if __v == (('a' as i8) as i32) || __v == (('A' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_name_12(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                days_14.with(|v| v.decay()),
                                7,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_wday)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('b' as i8) as i32)
                        || __v == (('B' as i8) as i32)
                        || __v == (('h' as i8) as i32) =>
                    {
                        good = {
                            __cpp2rust_get_name_12(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                months_13.with(|v| v.decay()),
                                12,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_mon)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('c' as i8) as i32) => {
                        good = {
                            std___cpp2rust_time_reader::read(
                                LvalueRef::bind(this.clone()),
                                Ptr::<i8>::from_string_literal(b"%a %b %e %T %Y"),
                            )
                        };
                        break;
                    }
                    __v if __v == (('C' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                0,
                                99,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_year)
                                .write({ ((*value.borrow()) * 100) - 1900 });
                        }
                        break;
                    }
                    __v if __v == (('d' as i8) as i32) || __v == (('e' as i8) as i32) => {
                        {
                            __cpp2rust_skip_spaces_10(LvalueRef::bind(
                                (field!(this, stream).cloned()).clone(),
                            ))
                        };
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                1,
                                31,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_mday)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('D' as i8) as i32) || __v == (('x' as i8) as i32) => {
                        good = {
                            std___cpp2rust_time_reader::read(
                                LvalueRef::bind(this.clone()),
                                Ptr::<i8>::from_string_literal(b"%m/%d/%y"),
                            )
                        };
                        break;
                    }
                    __v if __v == (('F' as i8) as i32) => {
                        good = {
                            std___cpp2rust_time_reader::read(
                                LvalueRef::bind(this.clone()),
                                Ptr::<i8>::from_string_literal(b"%Y-%m-%d"),
                            )
                        };
                        break;
                    }
                    __v if __v == (('H' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                0,
                                23,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_hour)),
                            )
                        };
                        field!(this, half_day).write(false);
                        break;
                    }
                    __v if __v == (('I' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                1,
                                12,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_hour)
                                .write({ (*value.borrow()) % 12 });
                        }
                        field!(this, half_day).write(true);
                        break;
                    }
                    __v if __v == (('j' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                3,
                                1,
                                366,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_yday)
                                .write({ (*value.borrow()) - 1 });
                        }
                        break;
                    }
                    __v if __v == (('m' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                1,
                                12,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_mon)
                                .write({ (*value.borrow()) - 1 });
                        }
                        break;
                    }
                    __v if __v == (('M' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                0,
                                59,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_min)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('n' as i8) as i32) || __v == (('t' as i8) as i32) => {
                        {
                            __cpp2rust_skip_spaces_10(LvalueRef::bind(
                                (field!(this, stream).cloned()).clone(),
                            ))
                        };
                        break;
                    }
                    __v if __v == (('p' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_name_12(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                halves_15.with(|v| v.decay()),
                                2,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        field!(this, afternoon).write({ (*value.borrow()) == 1 });
                        break;
                    }
                    __v if __v == (('r' as i8) as i32) => {
                        good = {
                            std___cpp2rust_time_reader::read(
                                LvalueRef::bind(this.clone()),
                                Ptr::<i8>::from_string_literal(b"%I:%M:%S %p"),
                            )
                        };
                        break;
                    }
                    __v if __v == (('R' as i8) as i32) => {
                        good = {
                            std___cpp2rust_time_reader::read(
                                LvalueRef::bind(this.clone()),
                                Ptr::<i8>::from_string_literal(b"%H:%M"),
                            )
                        };
                        break;
                    }
                    __v if __v == (('S' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                0,
                                60,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_sec)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('T' as i8) as i32) || __v == (('X' as i8) as i32) => {
                        good = {
                            std___cpp2rust_time_reader::read(
                                LvalueRef::bind(this.clone()),
                                Ptr::<i8>::from_string_literal(b"%H:%M:%S"),
                            )
                        };
                        break;
                    }
                    __v if __v == (('U' as i8) as i32) || __v == (('W' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                0,
                                53,
                                LvalueRef::bind(field_ptr!(field_ptr!(this, fields), week)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('u' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                1,
                                1,
                                7,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_wday)
                                .write({ (*value.borrow()) % 7 });
                        }
                        break;
                    }
                    __v if __v == (('w' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                1,
                                0,
                                6,
                                LvalueRef::bind(field_ptr!(field!(this, time).cloned(), tm_wday)),
                            )
                        };
                        break;
                    }
                    __v if __v == (('y' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                2,
                                0,
                                99,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_year).write({
                                if (*value.borrow()) < 69 {
                                    (*value.borrow()) + 100
                                } else {
                                    *value.borrow()
                                }
                            });
                        }
                        {
                            let mut i: i32 = 0;
                            'loop_: while (i < 2)
                                && (good)
                                && ((*field!(this, stream).cloned().upgrade().deref()).is_good())
                                && (libcc2rs::ctype::isdigit(
                                    field!(this, stream)
                                        .cloned()
                                        .with_mut(|__v: &mut Stream| __v.peek()),
                                ) != 0)
                            {
                                'for_body: {
                                    let __rhs = { 10 * (*value.borrow()) } + {
                                        field!(this, stream)
                                            .cloned()
                                            .with_mut(|__v: &mut Stream| __v.get())
                                            - (('0' as i8) as i32)
                                    };
                                    (*value.borrow_mut()) = __rhs;
                                    field!(field!(this, time).cloned(), tm_year)
                                        .write({ (*value.borrow()) - 1900 });
                                }
                                i.prefix_inc();
                            }
                        }
                        break;
                    }
                    __v if __v == (('Y' as i8) as i32) => {
                        good = {
                            __cpp2rust_get_number_11(
                                LvalueRef::bind((field!(this, stream).cloned()).clone()),
                                4,
                                0,
                                9999,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        };
                        if good {
                            field!(field!(this, time).cloned(), tm_year)
                                .write({ (*value.borrow()) - 1900 });
                        }
                        break;
                    }
                    __v if __v == (('%' as i8) as i32) => {
                        good = field!(this, stream)
                            .cloned()
                            .with_mut(|__v: &mut Stream| __v.peek())
                            == (('%' as i8) as i32);
                        field!(this, stream)
                            .cloned()
                            .with_mut(|__v: &mut Stream| __v.get());
                        break;
                    }
                    _ => {
                        good = false;
                    }
                });
                if !(good) {
                    return false;
                }
                if (((format.read()) as i32) != (('I' as i8) as i32))
                    && (((format.read()) as i32) != (('p' as i8) as i32))
                    && (((format.read()) as i32) != (('r' as i8) as i32))
                {
                    {
                        std___cpp2rust_time_fields::__add(
                            LvalueRef::bind(field_ptr!(this, fields)),
                            format.read(),
                            LvalueRef::bind((field!(this, time).cloned()).clone()),
                        )
                    };
                }
            }
            format.prefix_inc();
        }
        return true;
    }
}
pub fn operator_shr_16(
    stream: LvalueRef<Stream>,
    get: LvalueRef<Const<std___cpp2rust_get_time>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_pointer();
    let get = get.const_cast();
    if (*stream.upgrade().deref()).is_good() {
        {
            __cpp2rust_skip_spaces_10(LvalueRef::bind((stream).clone()))
        };
    }
    if !((*stream.upgrade().deref()).is_good()) {
        stream.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
        return LvalueRef::bind((stream).clone());
    }
    object!(
        reader,
        std___cpp2rust_time_reader::constructor_1(
            LvalueRef::bind((stream).clone()),
            LvalueRef::bind(field!(get, time).cloned())
        )
    );
    let mut good: bool = {
        std___cpp2rust_time_reader::read(
            LvalueRef::bind(reader.as_pointer()),
            field!(get, format).cloned(),
        )
    };
    if ({ (*reader.borrow()).half_day }) && ({ (*reader.borrow()).afternoon }) {
        {
            field!(field!(get, time).cloned(), tm_hour).with_mut(|__v| *__v = *__v + 12)
        };
    }
    ({
        std___cpp2rust_time_fields::__complete(
            LvalueRef::bind(field_ptr!(reader.as_pointer(), fields)),
            LvalueRef::bind(field!(get, time).cloned()),
        )
    });
    if (*stream.upgrade().deref()).is_good() {
        stream.with_mut(|__v: &mut Stream| __v.peek());
    }
    if !(good) {
        stream.with_mut(|__v: &mut Stream| __v.set_state(Stream::FAIL));
    }
    return LvalueRef::bind((stream).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std___cpp2rust_quoted_std_basic_string_char__ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub string: Ptr<Vec<i8>>,
    #[offset(8)]
    pub delimiter: i8,
    #[offset(9)]
    pub escape: i8,
}
pub fn __cpp2rust_put_quoted_17(
    stream: LvalueRef<Stream>,
    text: LvalueRef<Const<Vec<i8>>>,
    mut delimiter: i8,
    mut escape: i8,
) {
    let stream = stream.as_pointer();
    let text = text.const_cast();
    let quoted: Value<Vec<i8>> = Rc::new(RefCell::new(
        vec![delimiter; (1_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    ));
    let _dtor_quoted = DestroyGuard::new(&quoted);
    {
        let __begin0: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())));
        let __end0: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((text.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i8 = (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                .const_cast()
                .read();
            if ((c as i32) == (delimiter as i32)) || ((c as i32) == (escape as i32)) {
                quoted.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(escape);
                    (*__b0).push(0)
                });
            }
            quoted.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(c);
                (*__b0).push(0)
            });
        }
    }
    quoted.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).push(delimiter);
        (*__b0).push(0)
    });
    {
        let mut __tmp_14 = { (*quoted.borrow()).clone() };
        stream.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_14)));
    };
}
pub fn __cpp2rust_put_quoted_18(
    stream: LvalueRef<Stream>,
    text: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    mut delimiter: i8,
    mut escape: i8,
) {
    let stream = stream.as_pointer();
    let text = text.const_cast();
    let quoted: Value<Vec<i8>> = Rc::new(RefCell::new(
        vec![delimiter; (1_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    ));
    let _dtor_quoted = DestroyGuard::new(&quoted);
    {
        let __begin0: Value<Ptr<i8>> = Rc::new(RefCell::new({
            std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                (text).clone(),
            ))
        }));
        let __end0: Value<Ptr<i8>> = Rc::new(RefCell::new({
            std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind((text).clone()))
        }));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i8 = (*__begin0.borrow()).read();
            if ((c as i32) == (delimiter as i32)) || ((c as i32) == (escape as i32)) {
                quoted.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(escape);
                    (*__b0).push(0)
                });
            }
            quoted.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(c);
                (*__b0).push(0)
            });
        }
    }
    quoted.with_mut(|__b0| {
        (*__b0).pop();
        (*__b0).push(delimiter);
        (*__b0).push(0)
    });
    {
        let mut __tmp_15 = { (*quoted.borrow()).clone() };
        stream.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_15)));
    };
}
pub fn operator_shl_19(
    stream: LvalueRef<Stream>,
    quoted: LvalueRef<Const<std___cpp2rust_quoted_std_basic_string_char__ptr_>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_pointer();
    let quoted = quoted.const_cast();
    {
        __cpp2rust_put_quoted_17(
            LvalueRef::bind((stream).clone()),
            LvalueRef::bind(field!(quoted, string).cloned()),
            field!(quoted, delimiter).read(),
            field!(quoted, escape).read(),
        )
    };
    return LvalueRef::bind((stream).clone());
}
pub fn operator_shr_20(
    stream: LvalueRef<Stream>,
    quoted: LvalueRef<Const<std___cpp2rust_quoted_std_basic_string_char__ptr_>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_pointer();
    let quoted = quoted.const_cast();
    if (({ (*stream.upgrade().deref()).flags() }) & (Stream::SKIPWS)) != 0 {
        {
            __cpp2rust_skip_spaces_10(LvalueRef::bind((stream).clone()))
        };
    }
    if (!((*stream.upgrade().deref()).is_good()))
        || ({ stream.with_mut(|__v: &mut Stream| __v.peek()) } != {
            field!(quoted, delimiter).read() as i32
        })
    {
        field!(quoted, string).cloned().with_mut(|__b0| {
            stream.with_mut(|__v: &mut Stream| __v.extract_string(__b0));
        });
        return LvalueRef::bind((stream).clone());
    }
    stream.with_mut(|__v: &mut Stream| __v.get());
    {
        let mut __tmp_16 = { field!(quoted, string).cloned() };
        __tmp_16.with_mut(|__b0| {
            (*__b0).clear();
            (*__b0).push(0)
        })
    };
    let mut c: i8 = 0_i8;
    'loop_: while (!(*{
        stream.with_mut(|__v: &mut Stream| __v.get_char(&mut c));
        (stream).clone()
    }
    .upgrade()
    .deref())
    .is_failed())
        && ({ c as i32 } != { field!(quoted, delimiter).read() as i32 })
    {
        if ({ c as i32 } == { field!(quoted, escape).read() as i32 })
            && ((*{
                stream.with_mut(|__v: &mut Stream| __v.get_char(&mut c));
                (stream).clone()
            }
            .upgrade()
            .deref())
            .is_failed())
        {
            break;
        }
        {
            let mut __tmp_17 = { field!(quoted, string).cloned() };
            let mut __tmp_18 = { c };
            __tmp_17.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_18);
                (*__b0).push(0)
            })
        };
    }
    return LvalueRef::bind((stream).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std___cpp2rust_quoted_chars {
    #[offset(0)]
    #[byte_size(8)]
    pub string: Ptr<i8>,
    #[offset(8)]
    pub delimiter: i8,
    #[offset(9)]
    pub escape: i8,
}
pub fn operator_shl_21(
    stream: LvalueRef<Stream>,
    quoted: LvalueRef<Const<std___cpp2rust_quoted_chars>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_pointer();
    let quoted = quoted.const_cast();
    {
        temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_19 = Rc::new(RefCell::new({
                    let mut __bytes = (field!(quoted, string).cloned()).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            __cpp2rust_put_quoted_17(
                LvalueRef::bind((stream).clone()),
                LvalueRef::bind(__tmp_19.as_pointer()),
                field!(quoted, delimiter).read(),
                field!(quoted, escape).read(),
            )
        }
    };
    return LvalueRef::bind((stream).clone());
}
pub fn quoted_22(
    mut text: Ptr<i8>,
    mut delimiter: i8,
    mut escape: i8,
) -> std___cpp2rust_quoted_chars {
    return std___cpp2rust_quoted_chars {
        string: (text).clone(),
        delimiter: delimiter,
        escape: escape,
    };
}
pub fn quoted_23(
    text: LvalueRef<Vec<i8>>,
    mut delimiter: i8,
    mut escape: i8,
) -> std___cpp2rust_quoted_std_basic_string_char__ptr_ {
    let text = text.as_pointer();
    return std___cpp2rust_quoted_std_basic_string_char__ptr_ {
        string: (text).clone(),
        delimiter: delimiter,
        escape: escape,
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_quoted_view {
    #[offset(0)]
    #[byte_size(16)]
    pub string: std_basic_string_view_char__std_char_traits_char__,
    #[offset(16)]
    pub delimiter: i8,
    #[offset(17)]
    pub escape: i8,
}
impl std___cpp2rust_quoted_view {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_quoted_view {
    fn default() -> Self {
        {
            std___cpp2rust_quoted_view {
                string: <std_basic_string_view_char__std_char_traits_char__>::default(),
                delimiter: 0_i8,
                escape: 0_i8,
            }
        }
    }
}
pub fn operator_shl_24(
    stream: LvalueRef<Stream>,
    quoted: LvalueRef<Const<std___cpp2rust_quoted_view>>,
) -> LvalueRef<Stream> {
    let stream = stream.as_pointer();
    let quoted = quoted.const_cast();
    {
        __cpp2rust_put_quoted_18(
            LvalueRef::bind((stream).clone()),
            LvalueRef::bind(field_ptr!(quoted, string)),
            field!(quoted, delimiter).read(),
            field!(quoted, escape).read(),
        )
    };
    return LvalueRef::bind((stream).clone());
}
pub fn quoted_25(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut delimiter: i8,
    mut escape: i8,
) -> std___cpp2rust_quoted_view {
    return std___cpp2rust_quoted_view {
        string: (text).clone(),
        delimiter: delimiter,
        escape: escape,
    };
}
thread_local!(
    static months_13: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"january"),
        Ptr::<i8>::from_string_literal(b"february"),
        Ptr::<i8>::from_string_literal(b"march"),
        Ptr::<i8>::from_string_literal(b"april"),
        Ptr::<i8>::from_string_literal(b"may"),
        Ptr::<i8>::from_string_literal(b"june"),
        Ptr::<i8>::from_string_literal(b"july"),
        Ptr::<i8>::from_string_literal(b"august"),
        Ptr::<i8>::from_string_literal(b"september"),
        Ptr::<i8>::from_string_literal(b"october"),
        Ptr::<i8>::from_string_literal(b"november"),
        Ptr::<i8>::from_string_literal(b"december"),
    ])));
);
thread_local!(
    static days_14: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"sunday"),
        Ptr::<i8>::from_string_literal(b"monday"),
        Ptr::<i8>::from_string_literal(b"tuesday"),
        Ptr::<i8>::from_string_literal(b"wednesday"),
        Ptr::<i8>::from_string_literal(b"thursday"),
        Ptr::<i8>::from_string_literal(b"friday"),
        Ptr::<i8>::from_string_literal(b"saturday"),
    ])));
);
thread_local!(
    static halves_15: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"am"),
        Ptr::<i8>::from_string_literal(b"pm"),
    ])));
);
pub fn twice_26(mut x: i32) -> i32 {
    return 2 * x;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Tag_ {
    #[offset(0)]
    pub v: i32,
}
impl Tag_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.const_cast();
        return x + field!(this, v).read();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let ss: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(
        Vec::new(),
        Stream::IN | Stream::OUT,
    )));
    let _dtor_ss = DestroyGuard::new(&ss);
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a \"q\" \\ b")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    let t: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_t = DestroyGuard::new(&t);
    {
        temporary!(__tmp_21: Value<std___cpp2rust_quoted_std_basic_string_char__ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<std___cpp2rust_quoted_chars > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<std___cpp2rust_quoted_view > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let _stream: Ptr<Stream> = ({
                let _stream: Ptr<Stream> = match (({
                    temporary!(
                        __tmp_21 = Rc::new(RefCell::new({
                            quoted_23(LvalueRef::bind(s.as_pointer()), '\"' as i8, '\\' as i8)
                        }))
                    );
                    operator_shl_19(
                        LvalueRef::bind(ss.as_pointer()),
                        LvalueRef::bind(__tmp_21.as_pointer()),
                    )
                })
                .as_pointer(),)
                {
                    (__tmp_20,) => {
                        __tmp_20.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                        (__tmp_20).clone()
                    }
                };
                temporary!(
                    __tmp_22 = Rc::new(RefCell::new({
                        quoted_22(
                            Ptr::<i8>::from_string_literal(b"lit"),
                            '\"' as i8,
                            '\\' as i8,
                        )
                    }))
                );
                operator_shl_21(
                    LvalueRef::bind(_stream),
                    LvalueRef::bind(__tmp_22.as_pointer()),
                )
            })
            .as_pointer();
            temporary!(
                __tmp_23 = Rc::new(RefCell::new({
                    quoted_25(
                        {
                            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                                __v.as_pointer(),
                                Ptr::<i8>::from_string_literal(b"v\'w"),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        '\'' as i8,
                        '\\' as i8,
                    )
                }))
            );
            operator_shl_24(
                LvalueRef::bind(_stream),
                LvalueRef::bind(__tmp_23.as_pointer()),
            )
        }
    };
    {
        {
            let mut __tmp_24 = { bytes_to_string((*ss.borrow()).contents().to_vec()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_24)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        temporary!(__tmp_25: Value<std___cpp2rust_quoted_std_basic_string_char__ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_25 = Rc::new(RefCell::new({
                    quoted_23(LvalueRef::bind(t.as_pointer()), '\"' as i8, '\\' as i8)
                }))
            );
            operator_shr_20(
                LvalueRef::bind(ss.as_pointer()),
                LvalueRef::bind(__tmp_25.as_pointer()),
            )
        }
    };
    {
        {
            let mut __tmp_26 = { (&(*s.borrow())) == (&(*t.borrow())) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_26));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let word: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_word = DestroyGuard::new(&word);
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_27: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_27 = Rc::new(RefCell::new({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"  plain \"two words\" \"open"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref()),
            ),
            (Stream::IN) | Stream::IN,
        )
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    {
        temporary!(__tmp_28: Value<std___cpp2rust_quoted_std_basic_string_char__ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_28 = Rc::new(RefCell::new({
                    quoted_23(LvalueRef::bind(word.as_pointer()), '\"' as i8, '\\' as i8)
                }))
            );
            operator_shr_20(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_28.as_pointer()),
            )
        }
    };
    {
        {
            libcc2rs::cout()
                .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*word.borrow()))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('|' as i8));
        }
    };
    {
        temporary!(__tmp_29: Value<std___cpp2rust_quoted_std_basic_string_char__ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_29 = Rc::new(RefCell::new({
                    quoted_23(LvalueRef::bind(word.as_pointer()), '\"' as i8, '\\' as i8)
                }))
            );
            operator_shr_20(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_29.as_pointer()),
            )
        }
    };
    {
        {
            libcc2rs::cout()
                .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*word.borrow()))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('|' as i8));
        }
    };
    {
        temporary!(__tmp_30: Value<std___cpp2rust_quoted_std_basic_string_char__ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_30 = Rc::new(RefCell::new({
                    quoted_23(LvalueRef::bind(word.as_pointer()), '\"' as i8, '\\' as i8)
                }))
            );
            operator_shr_20(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(__tmp_30.as_pointer()),
            )
        }
    };
    {
        match (
            {
                {
                    libcc2rs::cout()
                        .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*word.borrow()))));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('|' as i8));
                    libcc2rs::cout()
                }
            },
            { (*in_.borrow()).is_failed() },
        ) {
            (__tmp_31, mut __tmp_32) => {
                __tmp_31.with_mut(|__v: &mut Stream| __v.put(__tmp_32));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        let __chain0: Ptr<Stream> = ({
            operator_shl_3(
                LvalueRef::bind(
                    match (({
                        operator_shl_3(
                            LvalueRef::bind(
                                ({
                                    operator_shl_3(LvalueRef::bind(libcc2rs::cout()), {
                                        setiosflags_4((Stream::SHOWBASE) | (Stream::UPPERCASE))
                                    })
                                })
                                .as_pointer(),
                            ),
                            { setbase_6(16) },
                        )
                    })
                    .as_pointer(),)
                    {
                        (__tmp_33,) => {
                            __tmp_33.with_mut(|__v: &mut Stream| __v.put(255));
                            (__tmp_33).clone()
                        }
                    },
                ),
                { resetiosflags_5(Stream::SHOWBASE) },
            )
        })
        .as_pointer();
        match (
            match (
                match (
                    match (
                        match (
                            match (
                                match (
                                    match (
                                        match (({
                                            operator_shl_3(
                                                LvalueRef::bind(
                                                    match (
                                                        match (({
                                                            operator_shl_3(
                                                                LvalueRef::bind({
                                                                    {
                                                                        __chain0.with_mut(
                                                                            |__v: &mut Stream| {
                                                                                __v.put(' ' as i8)
                                                                            },
                                                                        );
                                                                    };
                                                                    {
                                                                        __chain0.with_mut(
                                                                            |__v: &mut Stream| {
                                                                                __v.put(255)
                                                                            },
                                                                        );
                                                                        (__chain0).clone()
                                                                    }
                                                                }),
                                                                { setbase_6(8) },
                                                            )
                                                        })
                                                        .as_pointer(),)
                                                        {
                                                            (__tmp_44,) => {
                                                                __tmp_44.with_mut(
                                                                    |__v: &mut Stream| {
                                                                        __v.put(' ' as i8)
                                                                    },
                                                                );
                                                                (__tmp_44).clone()
                                                            }
                                                        },
                                                    ) {
                                                        (__tmp_43,) => {
                                                            __tmp_43.with_mut(
                                                                |__v: &mut Stream| __v.put(8),
                                                            );
                                                            (__tmp_43).clone()
                                                        }
                                                    },
                                                ),
                                                { setbase_6(10) },
                                            )
                                        })
                                        .as_pointer(),)
                                        {
                                            (__tmp_42,) => {
                                                __tmp_42.with_mut(|__v: &mut Stream| {
                                                    __v.put(' ' as i8)
                                                });
                                                (__tmp_42).clone()
                                            }
                                        },
                                    ) {
                                        (__tmp_41,) => {
                                            __tmp_41.with_mut(|__v: &mut Stream| __v.put(8));
                                            (__tmp_41).clone()
                                        }
                                    },
                                    { SetWidth(6) },
                                ) {
                                    (__tmp_40, mut __tmp_45) => {
                                        __tmp_40.with_mut(|__v: &mut Stream| __v.put(__tmp_45));
                                        (__tmp_40).clone()
                                    }
                                },
                                { SetFill('*' as i8) },
                            ) {
                                (__tmp_39, mut __tmp_46) => {
                                    __tmp_39.with_mut(|__v: &mut Stream| __v.put(__tmp_46));
                                    (__tmp_39).clone()
                                }
                            },
                        ) {
                            (__tmp_38,) => {
                                __tmp_38.with_mut(|__v: &mut Stream| __v.put(42));
                                (__tmp_38).clone()
                            }
                        },
                        { SetPrecision(3) },
                    ) {
                        (__tmp_37, mut __tmp_47) => {
                            __tmp_37.with_mut(|__v: &mut Stream| __v.put(__tmp_47));
                            (__tmp_37).clone()
                        }
                    },
                ) {
                    (__tmp_36,) => {
                        __tmp_36.with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                        (__tmp_36).clone()
                    }
                },
            ) {
                (__tmp_35,) => {
                    __tmp_35.with_mut(|__v: &mut Stream| __v.put(3.14159_f64));
                    (__tmp_35).clone()
                }
            },
        ) {
            (__tmp_34,) => {
                __tmp_34.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
    let tm: Value<libcc2rs::Tm> = Rc::new(RefCell::new(Default::default()));
    let date: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_48: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_48 = Rc::new(RefCell::new({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"2024-03-05 17:08:09 Mar"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref()),
            ),
            (Stream::IN) | Stream::IN,
        )
    }));
    let _dtor_date = DestroyGuard::new(&date);
    {
        temporary!(__tmp_49: Value<std___cpp2rust_get_time > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_49 = Rc::new(RefCell::new({
                    get_time_9(
                        tm.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"%Y-%m-%d %H:%M:%S %b"),
                    )
                }))
            );
            operator_shr_16(
                LvalueRef::bind(date.as_pointer()),
                LvalueRef::bind(__tmp_49.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    {
                        {
                            {
                                {
                                    {
                                        {
                                            let mut __tmp_50 = { (*date.borrow()).is_failed() };
                                            libcc2rs::cout()
                                                .with_mut(|__v: &mut Stream| __v.put(__tmp_50));
                                        };
                                        {
                                            libcc2rs::cout()
                                                .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                        }
                                    };
                                    {
                                        let mut __tmp_51 = { { (*tm.borrow()).tm_year } };
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put(__tmp_51));
                                    }
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                }
                            };
                            {
                                let mut __tmp_52 = { { (*tm.borrow()).tm_mon } };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_52));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                        }
                    };
                    {
                        let mut __tmp_53 = { { (*tm.borrow()).tm_mday } };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_53));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            {
                let mut __tmp_54 = { { (*tm.borrow()).tm_hour } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_54));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        temporary!(__tmp_56: Value<std___cpp2rust_put_time > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (({
            temporary!(
                __tmp_56 = Rc::new(RefCell::new({
                    put_time_7(
                        tm.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"%d/%m/%Y %H.%M"),
                    )
                }))
            );
            operator_shl_8(
                LvalueRef::bind(libcc2rs::cout()),
                LvalueRef::bind(__tmp_56.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_55,) => {
                __tmp_55.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let bad: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_57: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_57 = Rc::new(RefCell::new({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"not a date")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref()),
            ),
            (Stream::IN) | Stream::IN,
        )
    }));
    let _dtor_bad = DestroyGuard::new(&bad);
    {
        temporary!(__tmp_58: Value<std___cpp2rust_get_time > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_58 = Rc::new(RefCell::new({
                    get_time_9(tm.as_pointer(), Ptr::<i8>::from_string_literal(b"%Y"))
                }))
            );
            operator_shr_16(
                LvalueRef::bind(bad.as_pointer()),
                LvalueRef::bind(__tmp_58.as_pointer()),
            )
        }
    };
    {
        {
            let mut __tmp_59 = { (*bad.borrow()).is_failed() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_59));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let half: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_60: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_60 = Rc::new(RefCell::new({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Tue, 05:30 PM")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref()),
            ),
            (Stream::IN) | Stream::IN,
        )
    }));
    let _dtor_half = DestroyGuard::new(&half);
    {
        temporary!(__tmp_61: Value<std___cpp2rust_get_time > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_61 = Rc::new(RefCell::new({
                    get_time_9(
                        tm.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"%a, %I:%M %p"),
                    )
                }))
            );
            operator_shr_16(
                LvalueRef::bind(half.as_pointer()),
                LvalueRef::bind(__tmp_61.as_pointer()),
            )
        }
    };
    {
        {
            {
                {
                    {
                        {
                            let mut __tmp_62 = { { (*tm.borrow()).tm_wday } };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_62));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                        }
                    };
                    {
                        let mut __tmp_63 = { { (*tm.borrow()).tm_hour } };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_63));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            {
                let mut __tmp_64 = { { (*tm.borrow()).tm_min } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_64));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        f,
        std_function_int__int__::constructor_5_1(FnPtr::<fn(i32) -> i32>::new(twice_26))
    );
    let mut p: Ptr<FnPtr<fn(i32) -> i32>> =
        { std_function_int__int__::target_15_int__ptr__int_(LvalueRef::bind(f.as_pointer())) };
    match (
        {
            let mut __tmp_66 = {
                (!(p).is_null()) && ({ p.read() } == { FnPtr::<fn(i32) -> i32>::new(twice_26) })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_66));
            libcc2rs::cout()
        },
        {
            ({ std_function_int__int__::target_15_struct_Tag(LvalueRef::bind(f.as_pointer())) })
                .is_null()
        },
    ) {
        (__tmp_65, mut __tmp_67) => {
            __tmp_65.with_mut(|__v: &mut Stream| __v.put(__tmp_67));
        }
    };
    {
        temporary!(__tmp_68: Value<Tag_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_68 = Rc::new(RefCell::new(Tag_ { v: 5 })));
            std_function_int__int__::operator_assign_10_struct_Tag_0(
                LvalueRef::bind(f.as_pointer()),
                RvalueRef::bind(__tmp_68.as_pointer()),
            )
        }
    };
    field!(
        { std_function_int__int__::target_15_struct_Tag(LvalueRef::bind(f.as_pointer()),) },
        v
    )
    .write(7);
    let cf: Ptr<std_function_int__int__> = f.as_pointer();
    {
        match (
            {
                let mut __tmp_70 = {
                    { std_function_int__int__::operator_call(LvalueRef::bind(f.as_pointer()), 1) }
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_70));
                libcc2rs::cout()
            },
            {
                field!(
                    {
                        std_function_int__int__::target_16_struct_Tag(LvalueRef::bind((cf).clone()))
                    },
                    v
                )
                .read()
            },
        ) {
            (__tmp_69, mut __tmp_71) => {
                __tmp_69.with_mut(|__v: &mut Stream| __v.put(__tmp_71));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(v, CxxVector<bool>, |v| CxxVector::construct(
        v.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([true, false, true,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        vector_flip_27(LvalueRef::bind(v.as_pointer()))
    };
    match (
        match (
            {
                let mut __tmp_74 = { ({ (*v.borrow()).element(0_usize) }).read() };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_74));
                libcc2rs::cout()
            },
            { ({ (*v.borrow()).element(1_usize) }).read() },
        ) {
            (__tmp_73, mut __tmp_75) => {
                __tmp_73.with_mut(|__v: &mut Stream| __v.put(__tmp_75));
                (__tmp_73).clone()
            }
        },
        { ({ (*v.borrow()).element(2_usize) }).read() },
    ) {
        (__tmp_72, mut __tmp_76) => {
            __tmp_72.with_mut(|__v: &mut Stream| __v.put(__tmp_76));
        }
    };
    {
        temporary!(__tmp_78: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_78 = Rc::new(RefCell::new({ (*v.borrow()).element(0_usize) }))
        ),)
        {
            (__tmp_77,) => {
                (*__tmp_77.upgrade().deref()).write(!(*__tmp_77.upgrade().deref()).read())
            }
        }
    };
    {
        let mut __tmp_79 = { ({ (*v.borrow()).element(0_usize) }).read() };
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_79));
    };
    {
        let mut __tmp_80 = { { (*v.borrow()).element(0_usize) } };
        let mut __tmp_81 = { { (*v.borrow()).element(2_usize) } };
        let __value = (__tmp_80).read();
        (__tmp_80).write((__tmp_81).read());
        (__tmp_81).write(__value);
    };
    match (
        {
            let mut __tmp_83 = { ({ (*v.borrow()).element(0_usize) }).read() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_83));
            libcc2rs::cout()
        },
        { ({ (*v.borrow()).element(2_usize) }).read() },
    ) {
        (__tmp_82, mut __tmp_84) => {
            __tmp_82.with_mut(|__v: &mut Stream| __v.put(__tmp_84));
        }
    };
    {
        let mut __tmp_85 = { { (*v.borrow()).element(0_usize) } };
        let mut __tmp_86 = { { (*v.borrow()).element(2_usize) } };
        let __value = (__tmp_85).read();
        (__tmp_85).write((__tmp_86).read());
        (__tmp_86).write(__value);
    };
    {
        {
            let mut __tmp_87 = { ({ (*v.borrow()).element(0_usize) }).read() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_87));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn allocator_allocate_28(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<bool> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_29(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub fn allocator_construct_30(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: Ptr<bool>,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_31(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: Ptr<bool>,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_32(_a0: LvalueRef<CxxAllocator<bool>>, mut object: Ptr<bool>) {
    let _a0 = _a0.as_pointer();
}
pub fn type_info_of_0(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_33> = (*first_34.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if {
                    let mut __it1 =
                        ({ std_type_info::name(LvalueRef::bind(field_ptr!(node, info))) })
                            .to_c_string_iterator();
                    let mut __it2 = (name).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } == 0
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = field!(node, next).cloned();
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_33 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_34.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_34.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_34.with(Value::clone).borrow(), info));
}
pub fn char_traits_eq_2(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn vector_flip_27(self_: LvalueRef<CxxVector<bool>>) {
    let self_ = self_.as_pointer();
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } < { (*self_.upgrade().deref()).size() } {
            'for_body: {
                {
                    temporary!(__tmp_90: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    match (
                        { !(({ (*self_.upgrade().deref()).element(i) }).read()) },
                        temporary!(
                            __tmp_90 =
                                Rc::new(RefCell::new({ (*self_.upgrade().deref()).element(i) }))
                        ),
                    ) {
                        (mut __tmp_88, __tmp_89) => {
                            (*__tmp_89.upgrade().deref()).write(__tmp_88);
                            { (*__tmp_89.upgrade().deref()).clone() }
                        }
                    }
                };
            }
            i.prefix_inc();
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_33 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_33>,
}
thread_local!(
    static first_34: Value<Ptr<Node_33>> = Rc::new(RefCell::new(Ptr::<Node_33>::null()));
);
impl CopyAssignable for std_function_int__int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
