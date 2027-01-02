extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __cpp2rust_invoke_memfun_ref_0(
    f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>>>,
    object: LvalueRef<X>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.const_cast();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return { (f.read()).call(LvalueRef::bind((object).clone()), args.read()) };
}
pub fn __cpp2rust_invoke_memfun_ref_1(
    f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>>>,
    object: LvalueRef<X>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.const_cast();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return { (f.read()).call(LvalueRef::bind((object).clone()), args.read()) };
}
pub fn __cpp2rust_invoke_memfun_ref_2(
    f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>>,
    object: LvalueRef<Volatile<X>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.const_cast();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return { (f.read()).call(LvalueRef::bind((object).clone()), args.read()) };
}
pub fn __cpp2rust_invoke_memfun_ref_3(
    f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>>>,
    object: LvalueRef<Volatile<X>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.const_cast();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return { (f.read()).call(LvalueRef::bind((object).clone()), args.read()) };
}
pub fn __cpp2rust_invoke_memfun_ref_4(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>>,
    object: LvalueRef<X>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return { (f.read()).call(LvalueRef::bind((object).clone()), args.read()) };
}
pub fn __invoke_5(
    f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>>>,
    args_1: LvalueRef<X>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_0(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_6(
    f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>>>,
    args_1: LvalueRef<X>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_1(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_7(
    f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>>>,
    args_1: LvalueRef<Volatile<X>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_2(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_8(
    f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>>>,
    args_1: LvalueRef<Volatile<X>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_3(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_9(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>>,
    args_1: LvalueRef<X>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_4(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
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
impl std_function_int__X_ref__int__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>>,
    ) {
        let f = f.as_pointer();
        field!(this, callable_).write({
            std_function_int__X_ref__int__::make_17_int__X_ptr__int__volatile(RvalueRef::bind(
                (f).clone(),
            ))
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_int__X_ref__int__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int__X_ref__int_>,
}
impl std_function_int__X_ref__int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<X>,
        mut args_1: i32,
    ) -> i32 {
        let this = this.const_cast();
        let args_0 = args_0.as_pointer();
        if (field!(this, callable_).cloned()).is_null() {
            std::process::abort();
        }
        return {
            std___cpp2rust_callable_base_int__X_ref__int_::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                LvalueRef::bind((args_0).clone()),
                args_1,
            )
        };
    }
    fn make_17_int__X_ptr__int__volatile(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__X_ref__int_> {
        let f = f.as_pointer();
        {
            if (f.read()).is_null() {
                return Ptr::<std___cpp2rust_callable_base_int__X_ref__int_>::null();
            }
        }
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int__X_ref__int__ {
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
pub struct std___cpp2rust_callable_base_int__X_ref__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__X_ref__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__X_ref__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_int__X_ref__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_int__X_ref__int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_int__X_ref__int_>),
    pub call:
        fn(LvalueRef<std___cpp2rust_callable_base_int__X_ref__int_>, LvalueRef<X>, i32) -> i32,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__X_ref__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__X_ref__int_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__X_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__X_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__X_ref__int__VTable =
        std___cpp2rust_callable_base_int__X_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__X_ref__int_>(
                c"St24__cpp2rust_callable_baseIiJR1XiEE",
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
            call: |__this, __a0, __a1| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_int__X_ref__int_>,
        __a0: LvalueRef<X>,
        __a1: i32,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0, __a1)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__X_ref__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__X_ref__int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__X_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__X_ref__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_int__X_ref__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__X_ref__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__X_ref__int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__X_ref__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__X_ref__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__X_ref__int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__X_ref__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__X_ref__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__X_ref__int_::__VTABLE_0,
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
#[byte_size(24)]
pub struct std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__X_ref__int_,
    #[offset(8)]
    #[byte_size(16)]
    f_: MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>,
}
impl std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__X_ref__int__VTable =
        std___cpp2rust_callable_base_int__X_ref__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_,
            >(c"St19__cpp2rust_callableIM1XVFiiEiJRS0_iEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0, __a1| {
                std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_, __base))), __a0,__a1,)
            },
            clone: |__this| {
                std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>,
        __a0: LvalueRef<X>,
        __a1: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__X_ref__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__X_ref__int_> {
        std___cpp2rust_callable_base_int__X_ref__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__X_ref__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>>>,
    ) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__X_ref__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write(f.read());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>>,
    ) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__X_ref__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write(f.read());
    }
    pub fn call(this: LvalueRef<Self>, args_0: LvalueRef<X>, args_1: i32) -> i32 {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1: Value<i32> = Rc::new(RefCell::new(args_1));
        {
            return {
                __invoke_9(
                    LvalueRef::bind(field_ptr!(this, f_)),
                    LvalueRef::bind((args_0).clone()),
                    RvalueRef::bind(args_1.as_pointer()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__X_ref__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_10(Ptr::<i8>::from_string_literal(b"M1XVFiiE")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__X_ref__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write(field!(_a0, f_).cloned());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__X_ref__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__X_ptr__int__volatile__int__X_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
    }
}
thread_local!(
    pub static in_place_index_11: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_mem_fn_int__X_ptr__int__ {
    #[offset(0)]
    #[byte_size(16)]
    member_: MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>,
}
impl std___cpp2rust_mem_fn_int__X_ptr__int__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut member: MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>,
    ) {
        field!(this, member_).write((member).clone());
    }
    pub fn operator_call_2_struct_X_ref_int(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<X>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = this.const_cast();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        return {
            __invoke_5(
                LvalueRef::bind(field_ptr!(this, member_)),
                LvalueRef::bind((args_0).clone()),
                RvalueRef::bind((args_1).clone()),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ {
    #[offset(0)]
    #[byte_size(16)]
    member_: MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>,
}
impl std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut member: MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>,
    ) {
        field!(this, member_).write((member).clone());
    }
    pub fn operator_call_2_struct_X_ref_int(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<X>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = this.const_cast();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        return {
            __invoke_6(
                LvalueRef::bind(field_ptr!(this, member_)),
                LvalueRef::bind((args_0).clone()),
                RvalueRef::bind((args_1).clone()),
            )
        };
    }
    pub fn operator_call_2_volatile_struct_X_ref_int(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<Volatile<X>>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = this.const_cast();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        return {
            __invoke_8(
                LvalueRef::bind(field_ptr!(this, member_)),
                LvalueRef::bind((args_0).clone()),
                RvalueRef::bind((args_1).clone()),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_ {
    #[offset(0)]
    #[byte_size(16)]
    member_: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>,
}
impl std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut member: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>,
    ) {
        field!(this, member_).write((member).clone());
    }
    pub fn operator_call_2_volatile_struct_X_ref_int(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<Volatile<X>>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = this.const_cast();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        return {
            __invoke_7(
                LvalueRef::bind(field_ptr!(this, member_)),
                LvalueRef::bind((args_0).clone()),
                RvalueRef::bind((args_1).clone()),
            )
        };
    }
}
pub fn mem_fn_12(
    mut member: MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>,
) -> std___cpp2rust_mem_fn_int__X_ptr__int__ {
    return {
        let __v: Value<std___cpp2rust_mem_fn_int__X_ptr__int__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_mem_fn_int__X_ptr__int__::constructor_1(__v.as_pointer(), (member).clone());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn mem_fn_13(
    mut member: MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>,
) -> std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ {
    return {
        let __v: Value<std___cpp2rust_mem_fn_int__X_ptr__int__volatile_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_mem_fn_int__X_ptr__int__volatile_::constructor_1(
            __v.as_pointer(),
            (member).clone(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn mem_fn_14(
    mut member: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<X>>, i32) -> i32>>,
) -> std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_ {
    return {
        let __v: Value<std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_::constructor_1(
            __v.as_pointer(),
            (member).clone(),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct X {
    #[offset(0)]
    pub n: i32,
}
impl X {
    pub fn func(this: LvalueRef<Self>, mut i: i32) -> i32 {
        let this = this.as_pointer();
        return i + field!(this, n).read();
    }
    pub fn func_v(this: LvalueRef<Self>, mut s: i32) -> i32 {
        let this = this.as_pointer();
        return s + ::libcc2rs::VolatileAccess::new().get({ field!(this, n).read() });
    }
    pub fn func_cv(this: LvalueRef<Const<Self>>, mut d: i32) -> i32 {
        let this = this.const_cast();
        return d + ::libcc2rs::VolatileAccess::new().get({ field!(this, n).read() });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for X {
    fn default() -> Self {
        { X { n: 2 } }
    }
}
pub fn call_15(
    c: LvalueRef<X>,
    mut f: MemberFunctionPointer<FnPtr<fn(LvalueRef<X>, i32) -> i32>>,
    mut a: i32,
) -> i32 {
    let c = c.as_pointer();
    return { f.call(LvalueRef::bind((c).clone()), a) };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let x: Value<X> = Rc::new(RefCell::new(<X>::default()));
    let vx: Value<X> = Rc::new(RefCell::new(<X>::default()));
    {
        temporary!(__tmp_4: Value<std___cpp2rust_mem_fn_int__X_ptr__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        {
                            let mut __tmp_3 = {
                                {
                                    let __object = temporary!(
                                        __tmp_4 = Rc::new(RefCell::new({
                                            mem_fn_12(MemberFunctionPointer::new(FnPtr::<
                                                fn(LvalueRef<X>, i32) -> i32,
                                            >::new(
                                                X::func
                                            )))
                                        }))
                                    );
                                    temporary!(__tmp_5 = Rc::new(RefCell::new(1)));
                                    std___cpp2rust_mem_fn_int__X_ptr__int__ :: operator_call_2_struct_X_ref_int ( LvalueRef::bind(__object) , LvalueRef ::bind ( x .as_pointer() ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , )
                                }
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
                            libcc2rs::cout()
                        },
                        {
                            {
                                let __object = temporary!(
                                    __tmp_7 = Rc::new(RefCell::new({
                                        mem_fn_13(MemberFunctionPointer::new(FnPtr::<
                                            fn(LvalueRef<X>, i32) -> i32,
                                        >::new(
                                            X::func_v
                                        )))
                                    }))
                                );
                                temporary!(__tmp_8 = Rc::new(RefCell::new(2)));
                                std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ :: operator_call_2_struct_X_ref_int ( LvalueRef::bind(__object) , LvalueRef ::bind ( x .as_pointer() ) , RvalueRef ::bind ( __tmp_8.as_pointer() ) , )
                            }
                        },
                    ) {
                        (__tmp_2, mut __tmp_6) => {
                            __tmp_2.with_mut(|__v: &mut Stream| __v.put(__tmp_6));
                            (__tmp_2).clone()
                        }
                    },
                    {
                        {
                            let __object = temporary!(
                                __tmp_10 = Rc::new(RefCell::new({
                                    mem_fn_14(MemberFunctionPointer::new(FnPtr::<
                                        fn(LvalueRef<Const<X>>, i32) -> i32,
                                    >::new(
                                        X::func_cv
                                    )))
                                }))
                            );
                            temporary!(__tmp_11 = Rc::new(RefCell::new(3)));
                            std___cpp2rust_mem_fn_int__X_ptr__int__const_volatile_ :: operator_call_2_volatile_struct_X_ref_int ( LvalueRef::bind(__object) , LvalueRef ::bind ( vx .as_pointer() ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , )
                        }
                    },
                ) {
                    (__tmp_1, mut __tmp_9) => {
                        __tmp_1.with_mut(|__v: &mut Stream| __v.put(__tmp_9));
                        (__tmp_1).clone()
                    }
                },
                {
                    {
                        let __object = temporary!(
                            __tmp_13 = Rc::new(RefCell::new({
                                mem_fn_13(MemberFunctionPointer::new(FnPtr::<
                                    fn(LvalueRef<X>, i32) -> i32,
                                >::new(
                                    X::func_v
                                )))
                            }))
                        );
                        temporary!(__tmp_14 = Rc::new(RefCell::new(4)));
                        std___cpp2rust_mem_fn_int__X_ptr__int__volatile_ :: operator_call_2_volatile_struct_X_ref_int ( LvalueRef::bind(__object) , LvalueRef ::bind ( vx .as_pointer() ) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , )
                    }
                },
            ) {
                (__tmp_0, mut __tmp_12) => {
                    __tmp_0.with_mut(|__v: &mut Stream| __v.put(__tmp_12));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    object!(f, std_function_int__X_ref__int__, |f| {
        temporary!(__tmp_15: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<X >,i32 ,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int__X_ref__int__::constructor_5_1(
            f.clone(),
            RvalueRef::bind(temporary!(
                __tmp_15 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                    fn(LvalueRef<X>, i32) -> i32,
                >::new(
                    X::func_v
                ))))
            )),
        )
    });
    {
        match (
            match (
                {
                    let mut __tmp_18 = {
                        {
                            std_function_int__X_ref__int__::operator_call(
                                LvalueRef::bind(f.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                                5,
                            )
                        }
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_18));
                    libcc2rs::cout()
                },
                {
                    {
                        call_15(
                            LvalueRef::bind(x.as_pointer()),
                            MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<X>, i32) -> i32>::new(
                                X::func_v,
                            )),
                            7,
                        )
                    }
                },
            ) {
                (__tmp_17, mut __tmp_19) => {
                    __tmp_17.with_mut(|__v: &mut Stream| __v.put(__tmp_19));
                    (__tmp_17).clone()
                }
            },
            { { X::func_v(LvalueRef::bind(vx.as_pointer()), 8) } },
        ) {
            (__tmp_16, mut __tmp_20) => {
                __tmp_16.with_mut(|__v: &mut Stream| __v.put(__tmp_20));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn type_info_of_10(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_16> = (*first_17.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_16 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_17.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_17.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_17.with(Value::clone).borrow(), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_16 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_16>,
}
thread_local!(
    static first_17: Value<Ptr<Node_16>> = Rc::new(RefCell::new(Ptr::<Node_16>::null()));
);
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable for std_function_int__X_ref__int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__X_ref__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__X_ref__int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__X_ref__int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_11.with(|_| ());
}
