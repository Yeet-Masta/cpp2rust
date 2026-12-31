extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __cpp2rust_invoke_memfun_ref_0(
    f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Base>>, i32) -> i32>>>>,
    object: LvalueRef<Base>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.const_cast();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return ({ (f.read()).call(LvalueRef::bind((object).clone()), (args.read())) });
}
pub fn __cpp2rust_invoke_memfun_ref_1(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>>,
    object: LvalueRef<Base>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return ({ (f.read()).call(LvalueRef::bind((object).clone()), (args.read())) });
}
pub fn __cpp2rust_invoke_memfun_deref_2(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>>,
    object: LvalueRef<Ptr<Derived>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return ({
        (f.read()).call(
            LvalueRef::bind(field_ptr!((object.read()), __base_1)),
            (args.read()),
        )
    });
}
pub fn __cpp2rust_invoke_memobj_ref_3(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<Derived>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return LvalueRef::bind((field_ptr!(object, __base_1)).member::<i32>((f.read())));
}
pub fn __invoke_4(
    f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Base>>, i32) -> i32>>>>,
    args_1: LvalueRef<Base>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return ({
                __cpp2rust_invoke_memfun_ref_0(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            });
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_5(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>>,
    args_1: LvalueRef<Base>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return ({
                __cpp2rust_invoke_memfun_ref_1(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            });
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_6(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>>,
    args_1: LvalueRef<Ptr<Derived>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            {
                return ({
                    __cpp2rust_invoke_memfun_deref_2(
                        LvalueRef::bind((f).clone()),
                        LvalueRef::bind((args_1).clone()),
                        RvalueRef::bind((args_2).clone()),
                    )
                });
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_7(f: RvalueRef<DataMemberPointer>, args: LvalueRef<Derived>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_ref_3(
                                RvalueRef::bind((f).clone()),
                                LvalueRef::bind((args).clone()),
                            )
                        })
                        .as_pointer(),
                    );
                }
            }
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
        return this.with(|__s| __s.name_.clone());
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0);
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: Ptr<i8> = this.with(|__s| __s.name_.clone());
            'loop_: while (((c.read()) as i32) != 0) {
                'for_body: {
                    hash = ((({ hash } ^ { (((c.read()) as u8) as usize) }) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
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
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0);
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) != 0);
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = this.with(|__s| __s.name_.clone());
        let mut b: Ptr<i8> = other.with(|__s| __s.name_.clone());
        'loop_: while (((a.read()) as i32) != 0)
            && ({ ((a.read()) as i32) } == { ((b.read()) as i32) })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ({ (((a.read()) as u8) as i32) } - { (((b.read()) as u8) as i32) });
    }
}
impl std_function_int__Base_ref__int__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>>,
    ) {
        let f = f.as_pointer();
        field!(this, callable_).write(
            ({
                std_function_int__Base_ref__int__::make_17_int__Base_ptr__int_(RvalueRef::bind(
                    (f).clone(),
                ))
            }),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_int__Base_ref__int__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int__Base_ref__int_>,
}
impl std_function_int__Base_ref__int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<Base>,
        mut args_1: i32,
    ) -> i32 {
        let this = this.const_cast();
        let args_0 = args_0.as_pointer();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        return ({
            std___cpp2rust_callable_base_int__Base_ref__int_::call_virtual(
                LvalueRef::bind(this.with(|__s| __s.callable_.clone())),
                LvalueRef::bind((args_0).clone()),
                args_1,
            )
        });
    }
    fn make_17_int__Base_ptr__int_(
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Base_ref__int_> {
        let f = f.as_pointer();
        {
            if (f.read()).is_null() {
                return Ptr::<std___cpp2rust_callable_base_int__Base_ref__int_>::null();
            }
        }
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int__Base_ref__int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.callable_.clone());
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
pub struct std___cpp2rust_callable_base_int__Base_ref__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__Base_ref__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__Base_ref__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_int__Base_ref__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_int__Base_ref__int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_int__Base_ref__int_>),
    pub call: fn(
        LvalueRef<std___cpp2rust_callable_base_int__Base_ref__int_>,
        LvalueRef<Base>,
        i32,
    ) -> i32,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Base_ref__int_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__Base_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__Base_ref__int__VTable =
        std___cpp2rust_callable_base_int__Base_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__Base_ref__int_>(
                c"St24__cpp2rust_callable_baseIiJR4BaseiEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__Base_ref__int_>()
                {
                    return Some(Box::new(__p.clone()));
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
        this: LvalueRef<std___cpp2rust_callable_base_int__Base_ref__int_>,
        __a0: LvalueRef<Base>,
        __a1: i32,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0, __a1)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Base_ref__int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_int__Base_ref__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_base_int__Base_ref__int_>,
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
impl std___cpp2rust_callable_base_int__Base_ref__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_int__Base_ref__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__Base_ref__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__Base_ref__int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__Base_ref__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__Base_ref__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Base_ref__int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Base_ref__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__Base_ref__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__Base_ref__int_::__VTABLE_0,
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
pub struct std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__Base_ref__int_,
    #[offset(8)]
    #[byte_size(16)]
    f_: MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>,
}
impl std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__Base_ref__int__VTable =
        std___cpp2rust_callable_base_int__Base_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>(
                c"St19__cpp2rust_callableIM4BaseFiiEiJRS0_iEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__Base_ref__int_>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0, __a1| {
                std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_, __base))), __a0,__a1,)
            },
            clone: |__this| {
                std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>,
        __a0: LvalueRef<Base>,
        __a1: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__Base_ref__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Base_ref__int_> {
        std___cpp2rust_callable_base_int__Base_ref__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__Base_ref__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__Base_ref__int_>
    for std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Base_ref__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>
    for std___cpp2rust_callable_base_int__Base_ref__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__Base_ref__int_>,
    ) -> Ptr<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>(
                offset_of_field!(
                    std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>,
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
impl std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        f: LvalueRef<Const<MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>>>,
    ) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>>,
    ) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn call(this: LvalueRef<Self>, args_0: LvalueRef<Base>, args_1: i32) -> i32 {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1: Value<i32> = Rc::new(RefCell::new(args_1));
        {
            return ({
                __invoke_5(
                    LvalueRef::bind(field_ptr!(this, f_)),
                    LvalueRef::bind((args_0).clone()),
                    RvalueRef::bind(args_1.as_pointer()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Base_ref__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_8(Ptr::<i8>::from_string_literal(b"M4BaseFiiE")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write(_a0.with(|__s| __s.f_.clone()));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__Base_ptr__int___int__Base_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<Ptr<Derived>>,
        rest: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.as_pointer();
        let rest = rest.const_cast();
        std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__::constructor_2_1(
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<Derived>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__, __base)))
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__>(offset_of_field!(std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__, __base)))
    }
}
impl std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__ {}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((*first.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: std___cpp2rust_placeholder_1_,
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__ {}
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
pub struct std___cpp2rust_indices_0__1_ {}
pub fn __cpp2rust_element_9(
    elements: LvalueRef<
        std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__,
    >,
) -> LvalueRef<Ptr<Derived>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
impl std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: RvalueRef<Ptr<Derived>>,
        values_1: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.const_cast();
        std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values_0 ).clone() ), LvalueRef::bind((values_1 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__Derived_ptr__std___cpp2rust_placeholder_1__,
}
pub fn get_11(
    t: LvalueRef<std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<Ptr<Derived>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_9(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_12(
    t: LvalueRef<std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_10(LvalueRef::bind(field_ptr!(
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
pub struct std___cpp2rust_placeholder_1_ {}
libcc2rs::shared_static!(
    pub static _1_13: Value<std___cpp2rust_placeholder_1_> =
        Rc::new(RefCell::new(<std___cpp2rust_placeholder_1_>::default()));
);
impl std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>>,
        bound_2: RvalueRef<Ptr<Derived>>,
        bound_3: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let f = f.as_pointer();
        let bound_2 = bound_2.as_pointer();
        let bound_3 = bound_3.const_cast();
        field!(this, f_).write((f.read()));
        std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__::constructor_3_1(
            field_ptr!(this, bound_),
            RvalueRef::bind((bound_2).clone()),
            LvalueRef::bind((bound_3).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(24)]
pub struct std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(16)]
    f_: MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>,
    #[offset(16)]
    #[byte_size(8)]
    bound_: std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__,
}
impl std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ {
    pub fn operator_call_2_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__::__call_4_0_1_int ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0__1_ >::default() , RvalueRef ::bind ( (args ).clone() ) , )
        });
    }
    fn __call_4_0_1_int(
        this: LvalueRef<Self>,
        mut _a0: std___cpp2rust_indices_0__1_,
        args: RvalueRef<i32>,
    ) -> i32 {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __invoke_6(
                LvalueRef::bind(field_ptr!(this, f_)),
                LvalueRef::bind(
                    ({
                        std___cpp2rust_bound_Derived_ptr__void_::get_1_int(
                            LvalueRef::bind(
                                ({ get_11(LvalueRef::bind(field_ptr!(this, bound_))) })
                                    .as_pointer(),
                            ),
                            RvalueRef::bind((args).clone()),
                        )
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind(
                    ({
                        std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_int(
                            LvalueRef::bind(
                                ({ get_12(LvalueRef::bind(field_ptr!(this, bound_))) })
                                    .as_pointer(),
                            ),
                            RvalueRef::bind((args).clone()),
                        )
                    })
                    .as_pointer(),
                ),
            )
        });
    }
}
pub fn __cpp2rust_nth_argument_14(arg: RvalueRef<i32>) -> RvalueRef<i32> {
    let arg = arg.as_pointer();
    {
        return RvalueRef::bind((arg).clone());
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_Derived_ptr__result_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_Derived_ptr__void_ {}
impl std___cpp2rust_bound_Derived_ptr__void_ {
    pub fn get_1_int(
        bound: LvalueRef<Ptr<Derived>>,
        _a1: RvalueRef<i32>,
    ) -> LvalueRef<Ptr<Derived>> {
        let bound = bound.as_pointer();
        let _a1 = _a1.as_pointer();
        return LvalueRef::bind((bound).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub fn get_1_int(
        _a0: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.const_cast();
        let args = args.as_pointer();
        return RvalueRef::bind(
            ({ __cpp2rust_nth_argument_14(RvalueRef::bind((args).clone())) }).as_pointer(),
        );
    }
}
impl std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ {}
pub fn bind_15(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>>,
    args_1: RvalueRef<Ptr<Derived>>,
    args_2: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
) -> std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    return {
        let __v: Value<
            std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((f ).clone() ), RvalueRef::bind((args_1 ).clone() ), LvalueRef::bind((args_2 ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_mem_fn_int__Base_ptr__int__const_ {
    #[offset(0)]
    #[byte_size(16)]
    member_: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Base>>, i32) -> i32>>,
}
impl std___cpp2rust_mem_fn_int__Base_ptr__int__const_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut member: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Base>>, i32) -> i32>>,
    ) {
        field!(this, member_).write((member).clone());
    }
    pub fn operator_call_2_struct_Base_ref_int(
        this: LvalueRef<Const<Self>>,
        args_0: LvalueRef<Base>,
        args_1: RvalueRef<i32>,
    ) -> i32 {
        let this = this.const_cast();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        return ({
            __invoke_4(
                LvalueRef::bind(field_ptr!(this, member_)),
                LvalueRef::bind((args_0).clone()),
                RvalueRef::bind((args_1).clone()),
            )
        });
    }
}
pub fn mem_fn_16(
    mut member: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Base>>, i32) -> i32>>,
) -> std___cpp2rust_mem_fn_int__Base_ptr__int__const_ {
    return {
        let __v: Value<std___cpp2rust_mem_fn_int__Base_ptr__int__const_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_mem_fn_int__Base_ptr__int__const_::constructor_1(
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
#[byte_size(8)]
pub struct Other {
    #[offset(0)]
    pub pad: i64,
}
impl Other {
    pub fn other(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return (((x as i64) + this.with(|__s| __s.pad)) as i32);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Other {
    fn default() -> Self {
        { Other { pad: 1_i64 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_VTable>,
    #[offset(8)]
    pub k: i32,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Base>),
    pub __destroy: fn(Ptr<Base>),
    pub v: fn(LvalueRef<Base>, i32) -> i32,
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        v: |__this, __a0| Base::v(LvalueRef::bind(__this.as_pointer()), __a0),
    };
    pub fn v_virtual(this: LvalueRef<Base>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().v;
        __f(this, __a0)
    }
}
impl Polymorphic for Base {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Base>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Base {
    fn delete_virtual(__p: Ptr<Base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Base {
    fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub fn v(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return (x + this.with(|__s| __s.k));
    }
    pub fn plain(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.const_cast();
        return (x * this.with(|__s| __s.k));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, k).write(_a0.with(|__s| __s.k));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        field!(this, k).write(2);
    }
}
impl Destructible for Base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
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
#[byte_size(32)]
pub struct Derived {
    #[offset(16)]
    #[byte_size(8)]
    pub __base: Other,
    #[offset(0)]
    #[byte_size(16)]
    pub __base_1: Base,
    #[offset(24)]
    pub extra: i32,
}
impl Derived {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Derived>(c"7Derived"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base_1));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Derived>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Other>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Derived>(offset_of_field!(Derived, __base_1));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        v: |__this, __a0| {
            Derived::v(
                LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<Derived>(offset_of_field!(Derived, __base_1)),
                ),
                __a0,
            )
        },
    };
    pub fn v_virtual(this: LvalueRef<Derived>, __a0: i32) -> i32 {
        Base::v_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base_1))),
            __a0,
        )
    }
}
impl Upcast<Other> for Derived {
    fn upcast(__p: Ptr<Derived>) -> Ptr<Other> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Derived> for Other {
    fn downcast(__p: Ptr<Other>) -> Ptr<Derived> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Derived>(offset_of_field!(Derived, __base)))
    }
}
impl Upcast<Base> for Derived {
    fn upcast(__p: Ptr<Derived>) -> Ptr<Base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<Derived> for Base {
    fn downcast(__p: Ptr<Base>) -> Ptr<Derived> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Derived>(offset_of_field!(Derived, __base_1)))
    }
}
impl Polymorphic for Derived {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Derived>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base_1));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Derived {
    fn delete_virtual(__p: Ptr<Derived>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base_1));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Derived {
    fn destroy_virtual(this: LvalueRef<Derived>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base_1));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Derived {
    pub fn v(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return (x - this.with(|__s| __s.__base_1.k));
    }
    pub fn own(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.extra);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Derived>>) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(_a0.with(|__s| __s.__base));
        Base::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
        field!(this, extra).write(_a0.with(|__s| __s.extra));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Derived>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        Base::constructor_2(
            field_ptr!(this, __base_1),
            LvalueRef::bind(field_ptr!(_a0, __base_1)),
        );
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
        field!(this, extra).write({ (*_a0.upgrade().deref()).extra });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<Other>::default());
        Base::constructor_1(field_ptr!(this, __base_1));
        field!(field!(this, __base_1), __vptr).write(VPtr::new(&Derived::__VTABLE_0));
        field!(this, extra).write(9);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Table {
    #[offset(0)]
    #[byte_size(16)]
    pub handler: MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>,
    #[offset(16)]
    #[byte_size(8)]
    pub name: Ptr<i8>,
}
impl Table {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Table {
    fn default() -> Self {
        {
            Table {
                handler: MemberFunctionPointer::null(),
                name: Ptr::<i8>::null(),
            }
        }
    }
}
pub fn apply_17(
    b: LvalueRef<Base>,
    mut m: MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>,
    mut x: i32,
) -> i32 {
    let b = b.as_pointer();
    return ({ m.call(LvalueRef::bind((b).clone()), x) });
}
pub fn fixed_18(mut b: Ptr<Base>) -> i32 {
    return ({ Base::v_virtual(LvalueRef::bind(b), 10) });
}
pub fn invoke_19(
    mut t: Ptr<Derived>,
    mut f: MemberFunctionPointer<FnPtr<fn(LvalueRef<Derived>) -> i32>>,
) -> i32 {
    return ({ f.call(LvalueRef::bind(t)) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(b, Base::constructor_1());
    object!(d, Derived::constructor_1());
    (*d.borrow_mut()).__base_1.k = 5;
    let mut m: MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>, i32) -> i32>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Base>, i32) -> i32>::new(
            Base::v_virtual,
        ));
    assert!(((!(m).is_null()) && (!((m).is_null()))));
    printf!(
        b"%d %d\n",
        ({ apply_17(LvalueRef::bind(b.as_pointer()), (m).clone(), 1,) }),
        ({
            apply_17(
                LvalueRef::bind(field_ptr!(d.as_pointer(), __base_1)),
                (m).clone(),
                1,
            )
        })
    );
    let mut c: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Base>>, i32) -> i32>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Const<Base>>, i32) -> i32>::new(
            Base::plain,
        ));
    let cb: Ptr<Base> = field_ptr!(d.as_pointer(), __base_1);
    printf!(b"%d\n", ({ c.call(LvalueRef::bind((cb).clone()), 3,) }));
    printf!(
        b"%d %d\n",
        ({ fixed_18((b.as_pointer()),) }),
        ({ fixed_18((field_ptr!(d.as_pointer(), __base_1)),) })
    );
    printf!(
        b"%d\n",
        ({
            invoke_19(
                (d.as_pointer()),
                MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Derived>) -> i32>::new(
                    Derived::own,
                )),
            )
        })
    );
    let mut dm: MemberFunctionPointer<FnPtr<fn(LvalueRef<Derived>, i32) -> i32>> =
        (MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Base>, i32) -> i32>::new(
            Base::v_virtual,
        )))
        .with_object(
            |__this: LvalueRef<Derived>| {
                LvalueRef::bind((__this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base_1)))
            },
            ((offset_of_field!(Derived, __base_1)) as isize),
        );
    printf!(b"%d\n", ({ dm.call(LvalueRef::bind(d.as_pointer()), 7,) }));
    let mut dp: MemberFunctionPointer<FnPtr<fn(LvalueRef<Derived>, i32) -> i32>> =
        (MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Other>, i32) -> i32>::new(Other::other)))
            .with_object(
                |__this: LvalueRef<Derived>| {
                    LvalueRef::bind(
                        (__this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
                    )
                },
                ((offset_of_field!(Derived, __base)) as isize),
            );
    printf!(b"%d\n", ({ dp.call(LvalueRef::bind(d.as_pointer()), 7,) }));
    assert!(
        (m == MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Base>, i32) -> i32>::new(
            Base::v_virtual
        )))
    );
    let t: Value<Box<[Table]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Table {
            handler: MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Base>, i32) -> i32>::new(
                Base::v_virtual,
            )),
            name: Ptr::<i8>::from_string_literal(b"v"),
        },
        Table {
            handler: MemberFunctionPointer::null(),
            name: Ptr::<i8>::from_string_literal(b"none"),
        },
    ])));
    {
        let __begin1: Value<Ptr<Table>> = Rc::new(RefCell::new(t.decay()));
        let __end1: Value<Ptr<Table>> = Rc::new(RefCell::new(t.decay().offset((2_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<Table> = (*__begin1.borrow()).clone();
            if !((*e.upgrade().deref()).handler).is_null() {
                printf!(
                    b"%s %d\n",
                    e.with(|__s| __s.name.clone()),
                    ({
                        ({ ((*e.upgrade().deref()).handler).clone() })
                            .call(LvalueRef::bind(field_ptr!(d.as_pointer(), __base_1)), 20)
                    })
                );
            } else {
                printf!(b"%s\n", e.with(|__s| __s.name.clone()));
            }
        }
    }
    let mut field: DataMemberPointer =
        (DataMemberPointer::from_offset(offset_of_field!(Base, k) as isize))
            .convert(((offset_of_field!(Derived, __base_1)) as isize));
    printf!(b"%d\n", ((d.as_pointer()).member::<i32>(field).read()));
    object!(mut all, (CxxVector<Base>), |all| CxxVector::construct(
        (all),
        ((3_usize),)
    ));
    let mut i: i32 = 0;
    {
        let __begin1: Value<RandomAccessIterator<Base>> = Rc::new(RefCell::new((all).begin()));
        let __end1: Value<RandomAccessIterator<Base>> = Rc::new(RefCell::new((all).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<Base> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            field!(e, k).write(i.postfix_inc());
        }
    }
    let f: Value<std___cpp2rust_mem_fn_int__Base_ptr__int__const_> = Rc::new(RefCell::new(
        ({
            mem_fn_16(MemberFunctionPointer::new(FnPtr::<
                fn(LvalueRef<Const<Base>>, i32) -> i32,
            >::new(Base::plain)))
        }),
    ));
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(21)));
                std___cpp2rust_mem_fn_int__Base_ptr__int__const_ :: operator_call_2_struct_Base_ref_int ( LvalueRef::bind(f .as_pointer() ) , LvalueRef ::bind ( (all ).element((2_usize )) ) , RvalueRef ::bind ( __tmp_0.as_pointer() ) , )
            })
        )
    };
    object!(g, (std_function_int__Base_ref__int__), |g| {
        temporary!(__tmp_1: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Base >,i32 ,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int__Base_ref__int__::constructor_5_1(
            g.clone(),
            RvalueRef::bind(temporary!(
                __tmp_1 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                    fn(LvalueRef<Base>, i32) -> i32,
                >::new(
                    Base::v_virtual
                ))))
            )),
        )
    });
    printf!(
        b"%d\n",
        ({
            std_function_int__Base_ref__int__::operator_call(
                LvalueRef::bind(g.as_pointer()),
                LvalueRef::bind((all).element((1_usize))),
                1,
            )
        })
    );
    let h: Value<
        std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__,
    > = Rc::new(RefCell::new({
        temporary!(__tmp_2: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Base >,i32 ,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Ptr< Derived > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                    fn(LvalueRef<Base>, i32) -> i32,
                >::new(
                    Base::v_virtual
                ))))
            );
            temporary!(__tmp_3 = Rc::new(RefCell::new((d.as_pointer()))));
            bind_15(
                RvalueRef::bind(__tmp_2.as_pointer()),
                RvalueRef::bind(__tmp_3.as_pointer()),
                LvalueRef::bind(_1_13.with(|v| v.as_pointer())),
            )
        })
    }));
    {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(__tmp_4 = Rc::new(RefCell::new(100)));
                std___cpp2rust_bind_int__Base_ptr__int___Derived_ptr__std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(h .as_pointer() ) , RvalueRef ::bind ( __tmp_4.as_pointer() ) , )
            })
        )
    };
    {
        temporary!(__tmp_5: Value<DataMemberPointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (({
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new(DataMemberPointer::from_offset(
                        offset_of_field!(Base, k) as isize
                    )))
                );
                invoke_20(
                    RvalueRef::bind(__tmp_5.as_pointer()),
                    LvalueRef::bind(d.as_pointer()),
                )
            })
            .as_pointer()
            .read())
        )
    };
    0
}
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
pub fn invoke_20(f: RvalueRef<DataMemberPointer>, args: LvalueRef<Derived>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return LvalueRef::bind(
        ({
            __invoke_7(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        })
        .as_pointer(),
    );
}
pub fn type_info_of_8(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_21> = (*first_22.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ({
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
                } == 0)
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = node.with(|__s| __s.next.clone());
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_21 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_22.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_22.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_22.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_21 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_21>,
}
libcc2rs::shared_static!(
    static first_22: Value<Ptr<Node_21>> = Rc::new(RefCell::new(Ptr::<Node_21>::null()));
);
impl Constructor<()> for Base {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        Base::constructor_1(__return.clone());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_function_int__Base_ref__int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__Base_ref__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__Base_ref__int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__Base_ref__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_Derived_ptr__std___cpp2rust_placeholder_1__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = _1_13.with(|_| ());
}
