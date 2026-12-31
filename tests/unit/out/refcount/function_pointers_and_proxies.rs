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
    pub fn constructor_5_1(this: Ptr<Self>, f: FnPtr<fn(LvalueRef<Base>, i32) -> i32>) {
        field!(this, callable_).write(
            ({
                std_function_int__Base_ref__int__::make_17_int__ref__struct_Base_ref__int_(
                    (f).clone(),
                )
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
    fn make_17_int__ref__struct_Base_ref__int_(
        f: FnPtr<fn(LvalueRef<Base>, i32) -> i32>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Base_ref__int_> {
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_  as ZeroInitialization>::zero_init()); { temporary!(__tmp_0: Value<FnPtr<fn(LvalueRef<Base >,i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::constructor_2(__p.clone(), RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new((f ).clone()))) )) } ;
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
#[byte_size(16)]
pub struct std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__Base_ref__int_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn(LvalueRef<Base>, i32) -> i32>,
}
impl std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__Base_ref__int__VTable =
        std___cpp2rust_callable_base_int__Base_ref__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_,
            >(c"St19__cpp2rust_callableIPFiR4BaseiEiJS1_iEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_,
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
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0, __a1| {
                std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_, __base))), __a0,__a1,)
            },
            clone: |__this| {
                std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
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
        this: LvalueRef<
            Const<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int__Base_ref__int_> {
        std___cpp2rust_callable_base_int__Base_ref__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__Base_ref__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__Base_ref__int_>
    for std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Base_ref__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>
    for std___cpp2rust_callable_base_int__Base_ref__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__Base_ref__int_>,
    ) -> Ptr<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>(offset_of_field!(std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_, __base)))
    }
}
impl Polymorphic for std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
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
impl std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        f: LvalueRef<Const<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>>,
    ) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write((f.read()));
    }
    pub fn call(this: LvalueRef<Self>, args_0: LvalueRef<Base>, mut args_1: i32) -> i32 {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        {
            return ({
                this.with(|__s| __s.f_.clone())
                    .call(LvalueRef::bind((args_0).clone()), args_1)
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__Base_ref__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"PFiR4BaseiE")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write(_a0.with(|__s| __s.f_.clone()));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__Base_ref__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_int__ptr__Base_ref__int___int__Base_ref__int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
    }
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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_VTable>,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Base>),
    pub __destroy: fn(Ptr<Base>),
    pub f: fn(LvalueRef<Base>, i32) -> i32,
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
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        f: |__this, __a0| pure_virtual_call(),
    };
    pub fn f_virtual(this: LvalueRef<Base>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().f;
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
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct D1 {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Base,
}
impl D1 {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<D1>(c"2D1"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<D1>(offset_of_field!(D1, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<D1>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<D1>(offset_of_field!(D1, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<D1>(offset_of_field!(D1, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this, __a0| {
            D1::f(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<D1>(offset_of_field!(D1, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn f_virtual(this: LvalueRef<D1>, __a0: i32) -> i32 {
        Base::f_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<Base> for D1 {
    fn upcast(__p: Ptr<D1>) -> Ptr<Base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<D1> for Base {
    fn downcast(__p: Ptr<Base>) -> Ptr<D1> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D1>(offset_of_field!(D1, __base)))
    }
}
impl Polymorphic for D1 {
    fn dynamic_cast<__D: 'static>(__p: Ptr<D1>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl D1 {
    fn delete_virtual(__p: Ptr<D1>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl D1 {
    fn destroy_virtual(this: LvalueRef<D1>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl D1 {
    pub fn f(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return (x + 1);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<D1>>) {
        let _a0 = _a0.const_cast();
        Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&D1::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<D1>) {
        let _a0 = _a0.as_pointer();
        Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&D1::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Base::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&D1::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct D2 {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Base,
    #[offset(8)]
    pub k: i32,
}
impl D2 {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<D2>(c"2D2"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<D2>(offset_of_field!(D2, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<D2>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<D2>(offset_of_field!(D2, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<D2>(offset_of_field!(D2, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this, __a0| {
            D2::f(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<D2>(offset_of_field!(D2, __base)),
                ),
                __a0,
            )
        },
    };
    pub fn f_virtual(this: LvalueRef<D2>, __a0: i32) -> i32 {
        Base::f_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<Base> for D2 {
    fn upcast(__p: Ptr<D2>) -> Ptr<Base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<D2> for Base {
    fn downcast(__p: Ptr<Base>) -> Ptr<D2> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D2>(offset_of_field!(D2, __base)))
    }
}
impl Polymorphic for D2 {
    fn dynamic_cast<__D: 'static>(__p: Ptr<D2>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl D2 {
    fn delete_virtual(__p: Ptr<D2>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl D2 {
    fn destroy_virtual(this: LvalueRef<D2>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl D2 {
    pub fn constructor_1(this: Ptr<Self>, mut k: i32) {
        Base::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&D2::__VTABLE_0));
        field!(this, k).write(k);
    }
    pub fn f(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return (x * this.with(|__s| __s.k));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<D2>>) {
        let _a0 = _a0.const_cast();
        Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&D2::__VTABLE_0));
        field!(this, k).write(_a0.with(|__s| __s.k));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<D2>) {
        let _a0 = _a0.as_pointer();
        Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&D2::__VTABLE_0));
        field!(this, k).write({ (*_a0.upgrade().deref()).k });
    }
}
pub fn apply_1(b: LvalueRef<Base>, mut x: i32) -> i32 {
    let b = b.as_pointer();
    return ({ Base::f_virtual(LvalueRef::bind((b).clone()), x) });
}
pub fn viaD_2(d: LvalueRef<D1>, mut x: i32) -> i32 {
    let d = d.as_pointer();
    return (({ D1::f_virtual(LvalueRef::bind((d).clone()), x) }) + 100);
}
pub fn cb_3(s: LvalueRef<Const<Vec<i8>>>) -> i32 {
    let s = s.const_cast();
    return (((*s.upgrade().deref()).len() - 1) as i32);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Reg {}
impl Reg {
    pub fn all() -> LvalueRef<CxxVector<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>> {
        let _ = v_4.with(|_| ());
        return LvalueRef::bind(v_4.with(|v| v.as_pointer()));
    }
    pub fn constructor_1(this: Ptr<Self>, mut f: FnPtr<fn(LvalueRef<Base>, i32) -> i32>) {
        CxxVector::push_back((({ Reg::all() }).as_pointer()).bind_lvalue(), ((f).clone()));
    }
}
libcc2rs::shared_static!(
    static v_4: Value<CxxVector<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>> = {
        let __static: Value<CxxVector<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>> =
            Rc::new(RefCell::new({
                let __v: Value<CxxVector<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                CxxVector::construct((__v.as_pointer()), ());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                v_4.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    pub static r1_5: Value<Reg> = Rc::new(RefCell::new({
        let __v: Value<Reg> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Reg::constructor_1(
            __v.as_pointer(),
            FnPtr::<fn(LvalueRef<Base>, i32) -> i32>::new(apply_1),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
libcc2rs::shared_static!(
    pub static r2_6: Value<Reg> = Rc::new(RefCell::new({
        let __v: Value<Reg> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Reg::constructor_1(
            __v.as_pointer(),
            FnPtr::<fn(LvalueRef<Base>, i32) -> i32>::new(
                |b: LvalueRef<Base>, mut x: i32| -> i32 {
                    {
                        let b = b.as_pointer();
                        return (({ Base::f_virtual(LvalueRef::bind((b).clone()), x) }) - 1);
                    }
                },
            ),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
pub fn ref_out_7(a: LvalueRef<i32>, b: LvalueRef<Const<i32>>) {
    let a = a.as_pointer();
    let b = b.const_cast();
    {
        let __rhs = (b.read());
        a.with_mut(|__v| *__v = *__v + __rhs)
    };
}
pub fn pick_8(a: LvalueRef<i32>, b: LvalueRef<i32>) -> LvalueRef<i32> {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return LvalueRef::bind(if ({ (a.read()) } > { (b.read()) }) {
        (a).clone()
    } else {
        (b).clone()
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct W {
    #[offset(0)]
    pub v: i32,
}
libcc2rs::shared_static!(
    pub static swaps_9: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn swap_10(a: LvalueRef<W>, b: LvalueRef<W>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    (*swaps_9.with(Value::clone).borrow_mut()).prefix_inc();
    let mut t: i32 = a.with(|__s| __s.v);
    field!(a, v).write(b.with(|__s| __s.v));
    field!(b, v).write(t);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut ws, (CxxVector<W>), |ws| CxxVector::construct(
        (ws),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                W { v: 1 },
                W { v: 2 },
                W { v: 3 },
            ]))))
            .decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<W> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<W> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_1 = Rc::new(RefCell::new((ws).begin())));
            temporary!(__tmp_2 = Rc::new(RefCell::new((ws).end())));
            reverse_11(
                ParameterObject::bind(__tmp_1.as_pointer()),
                ParameterObject::bind(__tmp_2.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<W> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<W> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<W> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_3 = Rc::new(RefCell::new((ws).begin())));
            temporary!(__tmp_4, {
                let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                Addition::addition(
                    (__tmp_4.as_pointer()),
                    (temporary!(__tmp_5 = Rc::new(RefCell::new((ws).begin())))).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            iter_swap_12(
                ParameterObject::bind(__tmp_3.as_pointer()),
                ParameterObject::bind(__tmp_4.as_pointer()),
            )
        })
    };
    printf!(
        b"%d %d %d\n",
        (ws).element((0_usize)).with(|__s| __s.v),
        (ws).element((2_usize)).with(|__s| __s.v),
        swaps_9.with(|rc| *rc.borrow())
    );
    object!(d, D2::constructor_1(3));
    {
        let __range1: Ptr<CxxVector<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>> =
            ({ Reg::all() }).as_pointer();
        let __begin1: Value<RandomAccessIterator<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).begin()));
        let __end1: Value<RandomAccessIterator<FnPtr<fn(LvalueRef<Base>, i32) -> i32>>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut f: FnPtr<fn(LvalueRef<Base>, i32) -> i32> =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            printf!(
                b"%d ",
                ({ f.call(LvalueRef::bind(field_ptr!(d.as_pointer(), __base)), 5,) })
            );
        }
    }
    let mut g: FnPtr<fn(LvalueRef<Base>, i32) -> i32> =
        FnPtr::<fn(LvalueRef<D1>, i32) -> i32>::new(viaD_2)
            .cast::<fn(LvalueRef<Base>, i32) -> i32>();
    printf!(b"%d\n", ((!((g).is_null())) as i32));
    let mut v: FnPtr<fn(LvalueRef<i32>, LvalueRef<Const<i32>>)> =
        FnPtr::<fn(LvalueRef<i32>, LvalueRef<Const<i32>>)>::new(ref_out_7);
    let a: Value<i32> = Rc::new(RefCell::new(1));
    {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_6 = Rc::new(RefCell::new(2)));
            v.call(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        })
    };
    printf!(b"%d\n", (*a.borrow()));
    let b: Value<i32> = Rc::new(RefCell::new(9));
    let mut pk: FnPtr<fn(LvalueRef<i32>, LvalueRef<i32>) -> LvalueRef<i32>> =
        FnPtr::<fn(LvalueRef<i32>, LvalueRef<i32>) -> LvalueRef<i32>>::new(pick_8);
    ({
        pk.call(
            LvalueRef::bind(a.as_pointer()),
            LvalueRef::bind(b.as_pointer()),
        )
    })
    .as_pointer()
    .write(0);
    printf!(b"%d %d\n", (*a.borrow()), (*b.borrow()));
    let mut cc: FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> i32> =
        FnPtr::<fn(LvalueRef<Const<Vec<i8>>>) -> i32>::new(cb_3);
    {
        temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abcd")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                cc.call(LvalueRef::bind(__tmp_7.as_pointer()))
            })
        )
    };
    object!(
        ff,
        std_function_int__Base_ref__int__::constructor_5_1(
            FnPtr::<fn(LvalueRef<Base>, i32) -> i32>::new(apply_1)
        )
    );
    object!(d1, D1::constructor_1());
    printf!(
        b"%d\n",
        ({
            std_function_int__Base_ref__int__::operator_call(
                LvalueRef::bind(ff.as_pointer()),
                LvalueRef::bind(field_ptr!(d1.as_pointer(), __base)),
                1,
            )
        })
    );
    let mut vp: AnyPtr = (FnPtr::<fn(LvalueRef<Const<Vec<i8>>>) -> i32>::new(cb_3)).to_any();
    let mut back: FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> i32> = vp
        .cast_fn::<fn(LvalueRef<Const<Vec<i8>>>) -> i32>()
        .expect("ub:wrong fn type");
    {
        temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_8 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"xy")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                back.call(LvalueRef::bind(__tmp_8.as_pointer()))
            })
        )
    };
    object!(mut vb, (CxxVector<bool>), |vb| CxxVector::construct(
        (vb),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([true, false, true,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut rf: Ptr<bool> = (vb).element((1_usize));
    {
        (rf).write((true));
        ((rf).clone())
    };
    let mut r2: Ptr<bool> = (vb).element((0_usize));
    (r2).write(!(r2).read());
    let mut t: bool = ((vb).element((2_usize))).read();
    {
        temporary!(__tmp_10: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_10 = Rc::new(RefCell::new((vb).element((2_usize))))),
            temporary!(__tmp_12 = Rc::new(RefCell::new((vb).element((0_usize))))),
        ) {
            (__tmp_9, __tmp_11) => {
                ({
                    {
                        (*__tmp_9.upgrade().deref()).write((*__tmp_11.upgrade().deref()).read());
                        ({ (*__tmp_9.upgrade().deref()).clone() })
                    }
                })
            }
        }
    };
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_13 = Rc::new(RefCell::new((vb).begin())));
            temporary!(
                __tmp_14,
                match (temporary!(__tmp_16 = Rc::new(RefCell::new((vb).begin()))),) {
                    (__tmp_15,) => {
                        {
                            let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                            Addition::addition(
                                (__tmp_14.as_pointer()),
                                ((__tmp_15).clone()).bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }
                    }
                }
            );
            iter_swap_13(
                ParameterObject::bind(__tmp_13.as_pointer()),
                ParameterObject::bind(__tmp_14.as_pointer()),
            )
        })
    };
    {
        let __begin1: Value<RandomAccessIterator<bool>> = Rc::new(RefCell::new((vb).begin()));
        let __end1: Value<RandomAccessIterator<bool>> = Rc::new(RefCell::new((vb).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut q: bool =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const())
                    .as_pointer())
                .read();
            printf!(b"%d", (q as i32));
        }
    }
    printf!(b" %d\n", (t as i32));
    {
        let __begin1: Value<RandomAccessIterator<bool>> = Rc::new(RefCell::new((vb).begin()));
        let __end1: Value<RandomAccessIterator<bool>> = Rc::new(RefCell::new((vb).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            temporary!(__tmp_17: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let e: Ptr<Ptr<bool>> = temporary!(
                __tmp_17 = Rc::new(RefCell::new(
                    Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const())
                        .as_pointer()
                ))
            );
            ({
                {
                    (*e.upgrade().deref()).write(({ !((*e.upgrade().deref()).read()) }));
                    ({ (*e.upgrade().deref()).clone() })
                }
            });
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<bool>> = Rc::new(RefCell::new((vb).begin()));
        let __end1: Value<RandomAccessIterator<bool>> = Rc::new(RefCell::new((vb).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut e: Ptr<bool> =
                Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()).as_pointer();
            printf!(b"%d", (((e).read()) as i32));
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    return 0;
}
pub fn iter_swap_12(
    a: ParameterObject<RandomAccessIterator<W>>,
    b: ParameterObject<RandomAccessIterator<W>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({
        swap_10(
            LvalueRef::bind(
                (Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer(),
            ),
            LvalueRef::bind(
                (Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer(),
            ),
        )
    });
}
pub fn iter_swap_13(
    a: ParameterObject<RandomAccessIterator<bool>>,
    b: ParameterObject<RandomAccessIterator<bool>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        let mut __tmp_18 =
            { Indirection::indirection(((a).clone()).bind_lvalue_const()).as_pointer() };
        let mut __tmp_19 =
            { Indirection::indirection(((b).clone()).bind_lvalue_const()).as_pointer() };
        let __value = (__tmp_18).read();
        (__tmp_18).write((__tmp_19).read());
        (__tmp_19).write(__value);
    };
}
pub fn reverse_11(
    first: ParameterObject<RandomAccessIterator<W>>,
    last: ParameterObject<RandomAccessIterator<W>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
        if Cpp17EqualityComparable::is_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            return;
        }
        {
            temporary!(__tmp_20: Value<RandomAccessIterator<W> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_21: Value<RandomAccessIterator<W> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_20,
                    Constructor::construct(
                        (__tmp_20.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_21,
                    Constructor::construct(
                        (__tmp_21.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                iter_swap_12(
                    ParameterObject::bind(__tmp_20.as_pointer()),
                    ParameterObject::bind(__tmp_21.as_pointer()),
                )
            })
        };
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn type_info_of_0(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_14> = (*first_15.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_14 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_15.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_15.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_15.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_14 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_14>,
}
libcc2rs::shared_static!(
    static first_15: Value<Ptr<Node_14>> = Rc::new(RefCell::new(Ptr::<Node_14>::null()));
);
impl Constructor<(LvalueRef<Const<Self>>,)> for W {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for W {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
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
pub fn __cpp2rust_init_globals() {
    let _ = r1_5.with(|_| ());
    let _ = r2_6.with(|_| ());
    let _ = swaps_9.with(|_| ());
}
