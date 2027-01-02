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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_exception {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_exception>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_exception>),
    pub __destroy: fn(Ptr<std_exception>),
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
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
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl std_exception {
    fn delete_virtual(__p: Ptr<std_exception>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_exception {
    fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::exception");
    }
}
impl Destructible for std_exception {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    pub __low: u32,
    #[offset(4)]
    pub __high: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct __atomic_wide_counter {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl __atomic_wide_counter {
    pub fn __value64(this: Ptr<Self>) -> Ptr<u64> {
        this.reinterpret_cast()
    }
    pub fn __value32(this: Ptr<Self>) -> Ptr<anon_0> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct __pthread_internal_list {
    #[offset(0)]
    #[byte_size(8)]
    pub __prev: Ptr<__pthread_internal_list>,
    #[offset(8)]
    #[byte_size(8)]
    pub __next: Ptr<__pthread_internal_list>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct __pthread_mutex_s {
    #[offset(0)]
    pub __lock: i32,
    #[offset(4)]
    pub __count: u32,
    #[offset(8)]
    pub __owner: i32,
    #[offset(12)]
    pub __nusers: u32,
    #[offset(16)]
    pub __kind: i32,
    #[offset(20)]
    pub __spins: i16,
    #[offset(22)]
    pub __elision: i16,
    #[offset(24)]
    #[byte_size(16)]
    pub __list: __pthread_internal_list,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct __pthread_cond_s {
    #[offset(0)]
    #[byte_size(8)]
    pub __wseq: __atomic_wide_counter,
    #[offset(8)]
    #[byte_size(8)]
    pub __g1_start: __atomic_wide_counter,
    #[offset(16)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_refs: Box<[u32]>,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_size: Box<[u32]>,
    #[offset(32)]
    pub __g1_orig_size: u32,
    #[offset(36)]
    pub __wrefs: u32,
    #[offset(40)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_signals: Box<[u32]>,
}
pub fn __cpp2rust_invoke_memfun_deref_1(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> > >,
    object: RvalueRef<Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > >,
) {
    let f = f.as_pointer();
    let object = object.as_pointer();
    {
        (f.read()).call(LvalueRef::bind(object.read()))
    };
    return;
}
pub fn __invoke_2(f: RvalueRef<FnPtr<fn(u64)>>, args: RvalueRef<u64>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            (f.read()).call(args.read())
        };
        return;
    }
}
pub fn __invoke_3(
    f: RvalueRef<FnPtr<fn(LvalueRef<std_future_void_>)>>,
    args: RvalueRef<Ptr<std_future_void_>>,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            (f.read()).call(LvalueRef::bind({ (*args.upgrade().deref()).clone() }))
        };
        return;
    }
}
pub fn __invoke_4(f: LvalueRef<FnPtr<fn(u64) -> u64>>, args: RvalueRef<i32>) -> u64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return { (f.read()).call((args.read()) as u64) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_5(f: RvalueRef<FnPtr<fn(u64) -> u64>>, args: RvalueRef<i32>) -> u64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return { (f.read()).call((args.read()) as u64) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_6(
    f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> > >,
    args: RvalueRef<Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > >,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                {
                    __cpp2rust_invoke_memfun_deref_1(
                        RvalueRef::bind((f).clone()),
                        RvalueRef::bind((args).clone()),
                    )
                };
                return;
            }
        }
    }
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
impl std_function_unsigned_long__unsigned_long__ {
    pub fn constructor_5_1(this: Ptr<Self>, f: FnPtr<fn(u64) -> u64>) {
        field!(this, callable_).write({
            std_function_unsigned_long__unsigned_long__::make_17_unsigned_long__ref__unsigned_long_(
                (f).clone(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_unsigned_long__unsigned_long__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>,
}
impl std_function_unsigned_long__unsigned_long__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: u64) -> u64 {
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            std::process::abort();
        }
        return {
            std___cpp2rust_callable_base_unsigned_long__unsigned_long_::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                args,
            )
        };
    }
    fn make_17_unsigned_long__ref__unsigned_long_(
        f: FnPtr<fn(u64) -> u64>,
    ) -> Ptr<std___cpp2rust_callable_base_unsigned_long__unsigned_long_> {
        {}
        return {
            temporary!(__tmp_0: Value<FnPtr<fn(u64 ,) -> u64 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({ let __p = Ptr::alloc(<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::constructor_2(__p.clone(), RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new((f ).clone()))) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base))
        };
    }
}
impl Destructible for std_function_unsigned_long__unsigned_long__ {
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
pub struct std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_unsigned_long__unsigned_long__VTable>,
}
pub struct std___cpp2rust_callable_base_unsigned_long__unsigned_long__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>, u64) -> u64,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>>,
    ) -> Ptr<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
    const __VTABLE_0: std___cpp2rust_callable_base_unsigned_long__unsigned_long__VTable =
        std___cpp2rust_callable_base_unsigned_long__unsigned_long__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>(
                c"St24__cpp2rust_callable_baseImJmEE",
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
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>,
        __a0: u64,
    ) -> u64 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>>,
    ) -> Ptr<std___cpp2rust_callable_base_unsigned_long__unsigned_long_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>,
    ) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__unsigned_long_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_unsigned_long__unsigned_long_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_unsigned_long__unsigned_long_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_unsigned_long__unsigned_long_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_unsigned_long__unsigned_long_::__VTABLE_0,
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
pub struct std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_unsigned_long__unsigned_long_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn(u64) -> u64>,
}
impl std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ {
    const __VTABLE_0: std___cpp2rust_callable_base_unsigned_long__unsigned_long__VTable = std___cpp2rust_callable_base_unsigned_long__unsigned_long__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>(c"St19__cpp2rust_callableIPFmmEmJmEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>(offset_of_field!(std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>(offset_of_field!(std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>(offset_of_field!(std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>(offset_of_field!(std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>(offset_of_field!(std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>(offset_of_field!(std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_, __base))), ) },};
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>,
        __a0: u64,
    ) -> u64 {
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>>,
    ) -> Ptr<std___cpp2rust_callable_base_unsigned_long__unsigned_long_> {
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ {
    fn delete_virtual(
        __p: Ptr< std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(u64) -> u64>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::constructor_1(field_ptr!(
            this, __base
        ));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::__VTABLE_0));
        field!(this, f_).write(f.read());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(u64) -> u64>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::constructor_1(field_ptr!(
            this, __base
        ));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::__VTABLE_0));
        field!(this, f_).write(f.read());
    }
    pub fn call(this: LvalueRef<Self>, mut args: u64) -> u64 {
        let this = this.as_pointer();
        {
            return { field!(this, f_).cloned().call(args) };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_callable_base_unsigned_long__unsigned_long_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_7(Ptr::<i8>::from_string_literal(b"PFmmE")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::__VTABLE_0));
        field!(this, f_).write(field!(_a0, f_).cloned());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_unsigned_long__unsigned_long_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_unsigned_long__ptr__unsigned_long___unsigned_long__unsigned_long_::__VTABLE_0));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let first = first.const_cast();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write(*first.upgrade().deref());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: std___cpp2rust_placeholder_1_,
}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__ {}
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
impl std___cpp2rust_tuple_elements_0__unsigned_long_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<u64>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__unsigned_long_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    pub element: u64,
}
impl std___cpp2rust_tuple_elements_0__unsigned_long_ {}
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<Ptr<std_future_void_>>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write((*first.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(8)]
    pub element: Ptr<std_future_void_>,
}
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element).write({ (*_a0.upgrade().deref()).element.clone() });
    }
}
impl std___cpp2rust_tuple_elements_0__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_0__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int_ {}
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > >, ) { let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); field!(this, element).write( first.read()  ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { #[offset(0)] #[byte_size(1)] pub __base : std___cpp2rust_tuple_elements_1_ , #[offset(0)] #[byte_size(8)] pub element : Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > , }
impl std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { }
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
pub struct std___cpp2rust_indices_0_ {}
pub fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__unsigned_long_>,
) -> LvalueRef<u64> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_9(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___>,
) -> LvalueRef<Ptr<std_future_void_>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_10(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}pub fn __cpp2rust_element_12 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >, ) -> LvalueRef<Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > >{
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_13(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__unsigned_long_>>,
) -> LvalueRef<Const<u64>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_14(
    elements: LvalueRef<
        Const<std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___>,
    >,
) -> LvalueRef<Const<Ptr<std_future_void_>>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}pub fn __cpp2rust_element_15 ( elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >>, ) -> LvalueRef<Const<Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > >>{
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_std___cpp2rust_placeholder_1__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        values: LvalueRef<Const<std___cpp2rust_placeholder_1_>>,
    ) {
        let values = values.const_cast();
        std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_std___cpp2rust_placeholder_1___unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_tuple_std___cpp2rust_placeholder_1__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __elements: std___cpp2rust_tuple_elements_0__std___cpp2rust_placeholder_1__,
}
impl std_tuple_int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<i32>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_tuple_int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_,
}
impl std_tuple_unsigned_long_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<u64>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__unsigned_long_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_unsigned_long__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_unsigned_long_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__unsigned_long_,
}
impl std_tuple_unsigned_long_ {
    fn __assign_28_unsigned_long_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_unsigned_long_>>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        let __rhs = ({ __cpp2rust_element_13(LvalueRef::bind(field_ptr!(other, __elements))) })
            .const_cast()
            .read();
        ({ __cpp2rust_element_8(LvalueRef::bind(field_ptr!(this, __elements))) })
            .as_pointer()
            .write(__rhs);
    }
    fn __assign_moved_30_unsigned_long_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_unsigned_long_>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let __rhs = ({ __cpp2rust_element_8(LvalueRef::bind(field_ptr!(other, __elements))) })
            .as_pointer()
            .read();
        ({ __cpp2rust_element_8(LvalueRef::bind(field_ptr!(this, __elements))) })
            .as_pointer()
            .write(__rhs);
    }
}
impl CopyAssignable for std_tuple_unsigned_long_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_unsigned_long_>>,
    ) -> LvalueRef<std_tuple_unsigned_long_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            std_tuple_unsigned_long_::__assign_28_unsigned_long_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
                <std___cpp2rust_indices_0_>::default(),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_tuple_unsigned_long_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_unsigned_long_>,
    ) -> LvalueRef<std_tuple_unsigned_long_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_tuple_unsigned_long_::__assign_moved_30_unsigned_long_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
                <std___cpp2rust_indices_0_>::default(),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_tuple_std_reference_wrapper_std_future_void___ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<Ptr<std_future_void_>>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_std_reference_wrapper_std_future_void____unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_std_reference_wrapper_std_future_void___ {
    #[offset(0)]
    #[byte_size(8)]
    pub __elements: std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___,
}
impl std_tuple_std_reference_wrapper_std_future_void___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_tuple_std_reference_wrapper_std_future_void___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_future_void___::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
    fn __assign_28_class_std_reference_wrapper_class_std_future_void____0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_std_reference_wrapper_std_future_void___>>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        let __rhs = (*({ __cpp2rust_element_14(LvalueRef::bind(field_ptr!(other, __elements))) })
            .const_cast()
            .upgrade()
            .deref())
        .clone();
        ({ __cpp2rust_element_9(LvalueRef::bind(field_ptr!(this, __elements))) })
            .as_pointer()
            .write(__rhs);
    }
    fn __assign_moved_30_class_std_reference_wrapper_class_std_future_void____0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_std_reference_wrapper_std_future_void___>,
        mut _a1: std___cpp2rust_indices_0_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let __rhs = (*({ __cpp2rust_element_9(LvalueRef::bind(field_ptr!(other, __elements))) })
            .as_pointer()
            .upgrade()
            .deref())
        .clone();
        ({ __cpp2rust_element_9(LvalueRef::bind(field_ptr!(this, __elements))) })
            .as_pointer()
            .write(__rhs);
    }
}
impl CopyAssignable for std_tuple_std_reference_wrapper_std_future_void___ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_std_reference_wrapper_std_future_void___>>,
    ) -> LvalueRef<std_tuple_std_reference_wrapper_std_future_void___> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            std_tuple_std_reference_wrapper_std_future_void___::__assign_28_class_std_reference_wrapper_class_std_future_void____0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_tuple_std_reference_wrapper_std_future_void___ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_std_reference_wrapper_std_future_void___>,
    ) -> LvalueRef<std_tuple_std_reference_wrapper_std_future_void___> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_tuple_std_reference_wrapper_std_future_void___::__assign_moved_30_class_std_reference_wrapper_class_std_future_void____0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { pub  fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > >, ) { let values = values.as_pointer(); std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr__unusable
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { #[offset(0)] #[byte_size(8)] pub __elements : std___cpp2rust_tuple_elements_0__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ , }
impl std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { fn __assign_28_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >>, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.const_cast(); let __rhs =  (  { __cpp2rust_element_15 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) }   ).const_cast().read()  ;
(  { __cpp2rust_element_12 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) }   ).as_pointer() .write( __rhs ) ;
} fn __assign_moved_30_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____ptr_0 ( this: LvalueRef<Self> , other: LvalueRef<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >, mut _a1 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer(); let other = other.as_pointer(); let __rhs =  (  { __cpp2rust_element_12 ( LvalueRef ::bind ( field_ptr!(other , __elements) ) , ) }   ).as_pointer().read()  ;
(  { __cpp2rust_element_12 ( LvalueRef ::bind ( field_ptr!(this , __elements) ) , ) }   ).as_pointer() .write( __rhs ) ;
} }
impl CopyAssignable for std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >>, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ > { let this = this.as_pointer(); let other = other.const_cast();   { std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::__assign_28_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >, ) -> LvalueRef<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ > { let this = this.as_pointer(); let other = other.as_pointer();   { std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::__assign_moved_30_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____ptr_0 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
pub fn get_16(t: LvalueRef<std_tuple_unsigned_long_>) -> LvalueRef<u64> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_8(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_17(
    t: LvalueRef<std_tuple_std_reference_wrapper_std_future_void___>,
) -> LvalueRef<Ptr<std_future_void_>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_9(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_18(
    t: LvalueRef<std_tuple_std___cpp2rust_placeholder_1__>,
) -> LvalueRef<std___cpp2rust_placeholder_1_> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_10(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_19(t: LvalueRef<std_tuple_int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_11(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}pub fn get_20 ( t: LvalueRef<std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >, ) -> LvalueRef<Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > >{
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_12(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub type std_memory_order = u32;
pub const std_memory_order_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_memory_order_release: std_memory_order = 3;
pub const std_memory_order_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_memory_order_seq_cst: std_memory_order = 5;
pub fn __cpp2rust_clear_padding_21(_a0: LvalueRef<bool>) {
    let _a0 = _a0.as_pointer();
}
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<bool>) {
        let value = value.as_pointer();
        std___cpp2rust_atomic_object_bool_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind((value).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_atomic_object_bool_,
}
impl std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__ {
    pub fn load(this: LvalueRef<Const<Self>>, mut _a0: std_memory_order) -> bool {
        let this = this.const_cast();
        return ::libcc2rs::atomic_load({
            std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(field_ptr!(this, __base)))
        });
    }
    pub fn exchange(
        this: LvalueRef<Const<Self>>,
        mut value: bool,
        mut _a1: std_memory_order,
    ) -> bool {
        let this = this.const_cast();
        return ::libcc2rs::atomic_exchange(
            {
                std___cpp2rust_atomic_object_bool_::__object(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            },
            value,
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_atomic_object_bool_ {
    #[offset(0)]
    value_: bool,
}
impl std___cpp2rust_atomic_object_bool_ {
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<bool>) {
        let value = value.as_pointer();
        field!(this, value_).write(value.read());
        {
            {
                __cpp2rust_clear_padding_21(LvalueRef::bind(field_ptr!(this, value_)))
            };
        }
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<bool> {
        let this = this.const_cast();
        return field_ptr!(this, value_);
    }
}
#[derive(
    TypeTraits, CppRecord, TriviallyDefaultConstructible, Destructible, TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_atomic_bool_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__,
}
impl std_atomic_bool_ {
    pub fn constructor_2(this: Ptr<Self>, value: bool) {
        let value: Value<bool> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::constructor_2_1(
            field_ptr!(this, __base),
            LvalueRef::bind(value.as_pointer()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_placeholder_1_ {}
libcc2rs::shared_static!(
    pub static _1_24: Value<std___cpp2rust_placeholder_1_> =
        Rc::new(RefCell::new(<std___cpp2rust_placeholder_1_>::default()));
);
impl std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , f: FnPtr<fn(u64 ,) -> u64 > , bound: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) { let bound = bound.const_cast(); field!(this, __base).write(<std___cpp2rust_bind_result_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___void_ >::default() ); field!(this, f_).write((f ).clone() ); std_tuple_std___cpp2rust_placeholder_1__::constructor_2_1(field_ptr!(this, bound_), LvalueRef::bind((bound ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ { #[offset(0)] #[byte_size(1)] pub __base : std___cpp2rust_bind_result_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___void_ , #[offset(0)] #[byte_size(8)] f_ : FnPtr<fn(u64 ,) -> u64 > , #[offset(8)] #[byte_size(1)] bound_ : std_tuple_std___cpp2rust_placeholder_1__ , }
impl std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ { pub fn operator_call_2_int ( this: LvalueRef<Self> , args: RvalueRef<i32 >, ) -> u64 { let this = this.as_pointer(); let args = args.as_pointer(); return   { std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___struct_std___cpp2rust_placeholder_1____0_int ( LvalueRef ::bind ( (this ).clone() ) , <std___cpp2rust_indices_0_ >::default() , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___struct_std___cpp2rust_placeholder_1____0_int ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ >, mut _a1 : std___cpp2rust_indices_0_ , args: RvalueRef<i32 >, ) -> u64 { let self_ = self_.as_pointer(); let args = args.as_pointer(); let bound : Ptr< std_tuple_std___cpp2rust_placeholder_1__ > = field_ptr!(self_ , bound_) ;
;
;
{ return   { __invoke_4 ( LvalueRef ::bind ( field_ptr!(self_ , f_) ) , RvalueRef ::bind ( (  { std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_::get_1_struct_std___cpp2rust_placeholder_1__int ( LvalueRef ::bind ( (  { get_18 ( LvalueRef ::bind ( (bound ).clone() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ).as_pointer() ) , ) }   ;
} panic!("ub: non-void function does not return a value") } }
pub fn __cpp2rust_nth_argument_25(arg: RvalueRef<i32>) -> RvalueRef<i32> {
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
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_std___cpp2rust_placeholder_1___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_std___cpp2rust_placeholder_1___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_volatile_std___cpp2rust_placeholder_1___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___result_const_volatile_std___cpp2rust_placeholder_1___int_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {}
impl std___cpp2rust_bound_std___cpp2rust_placeholder_1___void_ {
    pub fn get_1_struct_std___cpp2rust_placeholder_1__int(
        _a0: LvalueRef<std___cpp2rust_placeholder_1_>,
        args: RvalueRef<i32>,
    ) -> RvalueRef<i32> {
        let _a0 = _a0.as_pointer();
        let args = args.as_pointer();
        return RvalueRef::bind(
            ({ __cpp2rust_nth_argument_25(RvalueRef::bind((args).clone())) }).as_pointer(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_deduced {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___void_
{}
impl std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ { }pub fn bind_26 ( f : FnPtr<fn(u64 ,) -> u64 > , args: LvalueRef<Const<std___cpp2rust_placeholder_1_ >>, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__{
    let args = args.const_cast();
    return {
        let __v: Value<std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , (f ).clone() , LvalueRef::bind((args ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<std___cpp2rust_thread_main>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(8usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_unsigned_long_ {}
impl std_default_delete_unsigned_long_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<u64>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(::std::mem::size_of::<u64>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std___cpp2rust_thread_main>,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_thread_main > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_thread_main > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std___cpp2rust_thread_main_ > = Rc::new(RefCell::new(<std_default_delete_std___cpp2rust_thread_main_ >::default() )) ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<u64>,
}
impl std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_unsigned_long_> =
            Rc::new(RefCell::new(<std_default_delete_unsigned_long_>::default()));
        std_default_delete_unsigned_long_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        let mut old: Ptr<u64> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , )
            };
        }
    }
}
impl Default for std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ {
                pointer_: Ptr::<u64>::null(),
            }
        }
    }
}
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_thread_main>) {
        std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.as_pointer();
        let mut p: Ptr<std___cpp2rust_thread_main> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_thread_main>::null());
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_thread_main>::null());
    }
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub fn construct(this: Ptr<Self>) {
        field!(this, data_).write(<std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_ >::default() );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_,
}
impl std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u64> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<u64>) {
        let this = this.as_pointer();
        {
            std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__reset ( LvalueRef::bind(field_ptr!(this , data_) ) , (p ).clone() , )
        };
    }
}
impl Destructible for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_unsigned_long_ptr__std_default_delete_unsigned_long___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<u64>::null());
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_void__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_void_>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(  { std_shared_ptr_std___cpp2rust_future_state_void__::__new_block_39_class_std___cpp2rust_future_state_void_ ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std___cpp2rust_future_state_void__::__share_this_43_class_std___cpp2rust_future_state_void_ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_future_state_void__ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_void_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std___cpp2rust_future_state_void__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<std___cpp2rust_future_state_void_>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_void_> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_future_state_void_> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, pointer_).cloned()).is_null());
    }
    fn __new_block_39_class_std___cpp2rust_future_state_void_(
        mut p: Ptr<std___cpp2rust_future_state_void_>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(112usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_future_state_void__  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_future_state_void__::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_class_std___cpp2rust_future_state_void__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std___cpp2rust_future_state_void_>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_class_std___cpp2rust_future_state_void_(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_future_state_void_>,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std___cpp2rust_future_state_void__::__share_42_class_std___cpp2rust_future_state_void__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_void__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_void__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_1: Value<std_shared_ptr_std___cpp2rust_future_state_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_future_state_void__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_1,
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_9(
                            __tmp_1.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_void__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_void__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_2: Value<std_shared_ptr_std___cpp2rust_future_state_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_future_state_void__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_2,
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(
                            __tmp_2.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_void__ {
    fn default() -> Self {
        {
            std_shared_ptr_std___cpp2rust_future_state_void__ {
                pointer_: Ptr::<std___cpp2rust_future_state_void_>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut p: Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
    ) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(  { std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::__new_block_39_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::__share_this_43_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    pub fn constructor_3_2(
        this: Ptr<Self>,
        mut p: Ptr< std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
    ) {
        field!(this, pointer_).write((p).map_non_null(|__p| field_ptr!(__p, __base)));
        field!(this, block_).write(  { std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::__new_block_39_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::__share_this_43_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_unsigned_long_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<std___cpp2rust_future_state_unsigned_long_>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, pointer_)).bind_lvalue(),
            (field_ptr!(other, pointer_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, block_)).bind_lvalue(),
            (field_ptr!(other, block_)).bind_lvalue(),
        );
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_unsigned_long_> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned());
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_future_state_unsigned_long_> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, pointer_).cloned()).is_null());
    }
    pub fn reset_25_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____void(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_3: Value<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_3,
                        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_3_1(
                            __tmp_3.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
    }
    pub fn reset_25_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____void(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
    ) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_4: Value<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_4,
                        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_3_2(
                            __tmp_4.as_pointer(),
                            (p).clone()
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
    }
    fn __new_block_39_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___(
        mut p : Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(144usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        let __p =
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __new_block_39_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___(
        mut p : Ptr< std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(144usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = (p).clone();
                    if !__p.is_null() {
                        let __p =
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_42_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0 : Ptr< std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::__share_42_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
    fn __share_this_43_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___(
        this: LvalueRef<Self>,
        mut p : Ptr< std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::__share_42_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_5: Value<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_5,
                        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_9(
                            __tmp_5.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_6: Value<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_6,
                        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
                            __tmp_6.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
    fn default() -> Self {
        {
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {
                pointer_: Ptr::<std___cpp2rust_future_state_unsigned_long_>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct std___control_block {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___control_block_VTable>,
    #[offset(8)]
    pub uses: i64,
    #[offset(16)]
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___control_block>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___control_block>),
    pub __destroy: fn(Ptr<std___control_block>),
    pub dispose: fn(LvalueRef<std___control_block>),
    pub deleter: fn(LvalueRef<std___control_block>, LvalueRef<Const<std_type_info>>) -> AnyPtr,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().dispose;
        __f(this)
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().deleter;
        __f(this, __a0)
    }
}
impl std___control_block {
    fn delete_virtual(__p: Ptr<std___control_block>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(1_i64);
        field!(this, weak_uses).write(1_i64);
    }
    pub fn deleter(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_type_info>>) -> AnyPtr {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        return AnyPtr::default();
    }
    pub fn acquire(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            {
                let __p = field_ptr!(block, uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub fn acquire_used(mut block: Ptr<std___control_block>) -> bool {
        if (block).is_null() {
            return false;
        }
        let uses: Value<i64> = Rc::new(RefCell::new(::libcc2rs::atomic_load(field_ptr!(
            block, uses
        ))));
        'loop_: while (*uses.borrow()) != 0_i64 {
            if ::libcc2rs::atomic_compare_exchange(
                field_ptr!(block, uses),
                uses.as_pointer(),
                { (*uses.borrow()) + 1_i64 },
                |__a, __b| __a == __b,
            ) {
                return true;
            }
        }
        return false;
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            if {
                let __p = field_ptr!(block, uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_sub(__a)).1
            } == 0_i64
            {
                {
                    std___control_block::dispose_virtual(LvalueRef::bind((block).clone()))
                };
                {
                    std___control_block::release_weak((block).clone())
                };
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            {
                let __p = field_ptr!(block, weak_uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            if {
                let __p = field_ptr!(block, weak_uses);
                let __a = 1_i64;
                ::libcc2rs::atomic_update(__p, |__v: i64| __v.wrapping_sub(__a)).1
            } == 0_i64
            {
                {
                    let __p = (block).clone();
                    if !__p.is_null() {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(field!(_a0, uses).read());
        field!(this, weak_uses).write(field!(_a0, weak_uses).read());
    }
}
impl Destructible for std___control_block {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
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
pub struct std___pointer_block_std___cpp2rust_future_state_void__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_void_>,
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_void__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIvEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_void__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_void__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_void__>(
                )
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_void__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_void__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_void__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_void__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std___cpp2rust_future_state_void__::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_void__>(
                        offset_of_field!(
                            std___pointer_block_std___cpp2rust_future_state_void__,
                            __base
                        ),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_void__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std___cpp2rust_future_state_void__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_void__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_void__ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_void_>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_void__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_void__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_void__::__VTABLE_0,
        ));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_void__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_void__::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > , }
impl std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>(c"St15__pointer_blockISt22__cpp2rust_async_stateImSt21__cpp2rust_async_callImPFmmEJiEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = field!(this , pointer_).cloned() ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::__VTABLE_0)); field!(this, pointer_).write(field!(_a0, pointer_).cloned() ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { #[offset(0)] #[byte_size(24)] pub __base : std___control_block , #[offset(24)] #[byte_size(8)] pointer_ : Ptr< std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > , }
impl std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {__type: TypeInfo::of::<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>(c"St15__pointer_blockISt25__cpp2rust_deferred_stateImSt21__cpp2rust_async_callImPFmmEJiEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },dispose: |__this, |  { std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>(offset_of_field!(std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___, __base))), ) },deleter: |__this, __a0,|  { std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0,) },}; pub  fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>, ) { std___control_block::dispose_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ {  fn delete_virtual(__p: Ptr< std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ {  fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ { pub  fn constructor_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > , ) { std___control_block::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::__VTABLE_0)); field!(this, pointer_).write((p ).clone() ); } pub fn dispose ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = field!(this , pointer_).cloned() ; if !__p.is_null() { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ >>, ) { let _a0 = _a0.const_cast(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::__VTABLE_0)); field!(this, pointer_).write(field!(_a0, pointer_).cloned() ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ >, ) { let _a0 = _a0.as_pointer(); std___control_block::constructor_3(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___::__VTABLE_0)); field!(this, pointer_).write({ (*_a0.upgrade().deref()) . pointer_ .clone() } ); } }
impl std_shared_ptr_std___cpp2rust_future_state_void__ {}
impl std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {}
impl std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ {}
pub fn make_shared_27(__return: Ptr<std_shared_ptr_std___cpp2rust_future_state_void__>) {
    let mut p: Ptr<std___cpp2rust_future_state_void_> = {
        let __p =
            Ptr::alloc(<std___cpp2rust_future_state_void_ as ZeroInitialization>::zero_init());
        std___cpp2rust_future_state_void_::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn operator_eq_28(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_future_state_void__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn operator_eq_29(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::to_bool(LvalueRef::bind(
            (p).clone(),
        ))
    });
}
pub fn operator_ne_30(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_void__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return {
        std_shared_ptr_std___cpp2rust_future_state_void__::to_bool(LvalueRef::bind((p).clone()))
    };
}
pub type std_errc = i32;
pub const std_errc_address_family_not_supported: std_errc = 97;
pub const std_errc_address_in_use: std_errc = 98;
pub const std_errc_address_not_available: std_errc = 99;
pub const std_errc_already_connected: std_errc = 106;
pub const std_errc_argument_list_too_long: std_errc = 7;
pub const std_errc_argument_out_of_domain: std_errc = 33;
pub const std_errc_bad_address: std_errc = 14;
pub const std_errc_bad_file_descriptor: std_errc = 9;
pub const std_errc_bad_message: std_errc = 74;
pub const std_errc_broken_pipe: std_errc = 32;
pub const std_errc_connection_aborted: std_errc = 103;
pub const std_errc_connection_already_in_progress: std_errc = 114;
pub const std_errc_connection_refused: std_errc = 111;
pub const std_errc_connection_reset: std_errc = 104;
pub const std_errc_cross_device_link: std_errc = 18;
pub const std_errc_destination_address_required: std_errc = 89;
pub const std_errc_device_or_resource_busy: std_errc = 16;
pub const std_errc_directory_not_empty: std_errc = 39;
pub const std_errc_executable_format_error: std_errc = 8;
pub const std_errc_file_exists: std_errc = 17;
pub const std_errc_file_too_large: std_errc = 27;
pub const std_errc_filename_too_long: std_errc = 36;
pub const std_errc_function_not_supported: std_errc = 38;
pub const std_errc_host_unreachable: std_errc = 113;
pub const std_errc_identifier_removed: std_errc = 43;
pub const std_errc_illegal_byte_sequence: std_errc = 84;
pub const std_errc_inappropriate_io_control_operation: std_errc = 25;
pub const std_errc_interrupted: std_errc = 4;
pub const std_errc_invalid_argument: std_errc = 22;
pub const std_errc_invalid_seek: std_errc = 29;
pub const std_errc_io_error: std_errc = 5;
pub const std_errc_is_a_directory: std_errc = 21;
pub const std_errc_message_size: std_errc = 90;
pub const std_errc_network_down: std_errc = 100;
pub const std_errc_network_reset: std_errc = 102;
pub const std_errc_network_unreachable: std_errc = 101;
pub const std_errc_no_buffer_space: std_errc = 105;
pub const std_errc_no_child_process: std_errc = 10;
pub const std_errc_no_link: std_errc = 67;
pub const std_errc_no_lock_available: std_errc = 37;
pub const std_errc_no_message_available: std_errc = 61;
pub const std_errc_no_message: std_errc = 42;
pub const std_errc_no_protocol_option: std_errc = 92;
pub const std_errc_no_space_on_device: std_errc = 28;
pub const std_errc_no_stream_resources: std_errc = 63;
pub const std_errc_no_such_device_or_address: std_errc = 6;
pub const std_errc_no_such_device: std_errc = 19;
pub const std_errc_no_such_file_or_directory: std_errc = 2;
pub const std_errc_no_such_process: std_errc = 3;
pub const std_errc_not_a_directory: std_errc = 20;
pub const std_errc_not_a_socket: std_errc = 88;
pub const std_errc_not_a_stream: std_errc = 60;
pub const std_errc_not_connected: std_errc = 107;
pub const std_errc_not_enough_memory: std_errc = 12;
pub const std_errc_not_supported: std_errc = 95;
pub const std_errc_operation_canceled: std_errc = 125;
pub const std_errc_operation_in_progress: std_errc = 115;
pub const std_errc_operation_not_permitted: std_errc = 1;
pub const std_errc_operation_not_supported: std_errc = 95;
pub const std_errc_operation_would_block: std_errc = 11;
pub const std_errc_owner_dead: std_errc = 130;
pub const std_errc_permission_denied: std_errc = 13;
pub const std_errc_protocol_error: std_errc = 71;
pub const std_errc_protocol_not_supported: std_errc = 93;
pub const std_errc_read_only_file_system: std_errc = 30;
pub const std_errc_resource_deadlock_would_occur: std_errc = 35;
pub const std_errc_resource_unavailable_try_again: std_errc = 11;
pub const std_errc_result_out_of_range: std_errc = 34;
pub const std_errc_state_not_recoverable: std_errc = 131;
pub const std_errc_stream_timeout: std_errc = 62;
pub const std_errc_text_file_busy: std_errc = 26;
pub const std_errc_timed_out: std_errc = 110;
pub const std_errc_too_many_files_open_in_system: std_errc = 23;
pub const std_errc_too_many_files_open: std_errc = 24;
pub const std_errc_too_many_links: std_errc = 31;
pub const std_errc_too_many_symbolic_link_levels: std_errc = 40;
pub const std_errc_value_too_large: std_errc = 75;
pub const std_errc_wrong_protocol_type: std_errc = 91;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_logic_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_logic_error {
    fn delete_virtual(__p: Ptr<std_logic_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_logic_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_runtime_error {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
    #[offset(8)]
    #[byte_size(32)]
    __what: Vec<i8>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_runtime_error {
    fn delete_virtual(__p: Ptr<std_runtime_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, __what).decay();
    }
}
impl Destructible for std_runtime_error {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std_error_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_error_category>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_error_category>),
    pub __destroy: fn(Ptr<std_error_category>),
    pub name: fn(LvalueRef<Const<std_error_category>>) -> Ptr<i8>,
    pub message: fn(LvalueRef<Const<std_error_category>>, Ptr<Vec<i8>>, i32),
    pub default_error_condition:
        fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9:
        fn(LvalueRef<Const<std_error_category>>, LvalueRef<Const<std_error_code>>, i32) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().name;
        __f(this)
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().message;
        __f(this, __a0, __a1)
    }
    pub fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = this
            .const_cast()
            .with(|__s| __s.__vptr)
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().equivalent_8;
        __f(this, __a0, __a1)
    }
    pub fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl std_error_category {
    fn delete_virtual(__p: Ptr<std_error_category>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return this == (other);
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return this != (other);
    }
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return this < (other);
    }
}
impl std_error_condition {
    pub fn constructor_3_1(this: Ptr<Self>, mut e: std_errc) {
        this.write({ make_error_condition_32(e) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_error_condition {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    category_: Ptr<std_error_category>,
}
impl std_error_condition {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_pointer();
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_error_condition::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ generic_category_33() }).const_cast()),
            )
        };
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value_).read();
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, category_).cloned());
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_error_category::message_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                __return.clone(),
                field!(this, value_).read(),
            )
        };
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, value_).read() != 0;
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        {
            std_error_condition {
                value_: 0,
                category_: (({ generic_category_33() }).const_cast()),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_error_code {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    category_: Ptr<std_error_category>,
}
impl std_error_code {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_pointer();
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_error_code::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ system_category_34() }).const_cast()),
            )
        };
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value_).read();
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, category_).cloned());
    }
    pub fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.const_cast();
        return {
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                field!(this, value_).read(),
            )
        };
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_error_category::message_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                __return.clone(),
                field!(this, value_).read(),
            )
        };
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, value_).read() != 0;
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        {
            std_error_code {
                value_: 0,
                category_: (({ system_category_34() }).const_cast()),
            }
        }
    }
}
pub fn make_error_condition_32(mut e: std_errc) -> std_error_condition {
    return {
        let __v: Value<std_error_condition> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_condition::constructor_2(
            __v.as_pointer(),
            e as i32,
            LvalueRef::bind(({ generic_category_33() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_eq_35(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_error_category::operator_eq(
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((a).clone())) }).const_cast(),
            ),
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((b).clone())) }).const_cast(),
            ),
        )
    }) && ({ { std_error_condition::value(LvalueRef::bind((a).clone())) } } == {
        { std_error_condition::value(LvalueRef::bind((b).clone())) }
    });
}
pub fn operator_eq_36(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_error_category::equivalent_8_virtual(
            LvalueRef::bind(
                ({ std_error_code::category(LvalueRef::bind((a).clone())) }).const_cast(),
            ),
            { std_error_code::value(LvalueRef::bind((a).clone())) },
            LvalueRef::bind((b).clone()),
        )
    }) || ({
        std_error_category::equivalent_9_virtual(
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((b).clone())) }).const_cast(),
            ),
            LvalueRef::bind((a).clone()),
            { std_error_condition::value(LvalueRef::bind((b).clone())) },
        )
    });
}
pub fn operator_ne_37(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_36(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
impl std_error_category {
    pub fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.const_cast();
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind((this).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_error_category {
    pub fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.const_cast();
        let condition = condition.const_cast();
        return {
            temporary!(__tmp_7: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_35(
                    LvalueRef::bind(__tmp_7.as_pointer()),
                    LvalueRef::bind((condition).clone()),
                )
            }
        };
    }
}
impl std_error_category {
    pub fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.const_cast();
        let code = code.const_cast();
        return ({
            std_error_category::operator_eq(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind(
                    ({ std_error_code::category(LvalueRef::bind((code).clone())) }).const_cast(),
                ),
            )
        }) && ({ { std_error_code::value(LvalueRef::bind((code).clone())) } } == {
            condition
        });
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_generic_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_generic_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_generic_category>(
                    offset_of_field!(std___cpp2rust_generic_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_generic_category>(
                        offset_of_field!(std___cpp2rust_generic_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_generic_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_generic_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_generic_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"generic");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (libcc2rs::c_strerror(code)).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_system_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_system_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                    offset_of_field!(std___cpp2rust_system_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                        offset_of_field!(std___cpp2rust_system_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                        offset_of_field!(std___cpp2rust_system_category, __base),
                    ),
                ),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_system_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std___cpp2rust_system_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_system_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"system");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (libcc2rs::c_strerror(code)).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.const_cast();
        let mut known: bool =
            (code >= 0) && (code <= libc::EHWPOISON) && (code != 41) && (code != 58);
        if known {
            return {
                let __v: Value<std_error_condition> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_error_condition::constructor_2(
                    __v.as_pointer(),
                    code,
                    LvalueRef::bind(({ generic_category_33() }).const_cast()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind(field_ptr!(this, __base)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub fn generic_category_33() -> LvalueRef<Const<std_error_category>> {
    let _ = category_38.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_38.with(|v| v.as_pointer()), __base));
}
pub fn system_category_34() -> LvalueRef<Const<std_error_category>> {
    let _ = category_39.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_39.with(|v| v.as_pointer()), __base));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_system_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
    #[offset(40)]
    #[byte_size(16)]
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
}
impl std_system_error {
    fn delete_virtual(__p: Ptr<std_system_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub fn constructor_1(this: Ptr<Self>, code: std_error_code) {
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_8, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_8.as_pointer(),
                    )
                })),
            )
        };
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, code: std_error_code, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_9 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_10, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_10.as_pointer(),
                                )
                            })
                            .upgrade()
                            .deref())
                            .chars(),
                        );
                        __s
                    }))
                )),
            )
        };
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut code: std_error_code, mut what: Ptr<i8>) {
        {
            temporary!(__tmp_11: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_11 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        std_system_error::constructor_1(this.clone(), {
            let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_code::constructor_2(
                __v.as_pointer(),
                value,
                LvalueRef::bind((category).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<i8>>>,
    ) {
        let category = category.const_cast();
        let what = what.const_cast();
        std_system_error::constructor_2(
            this.clone(),
            {
                let __v: Value<std_error_code> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_error_code::constructor_2(
                    __v.as_pointer(),
                    value,
                    LvalueRef::bind((category).clone()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((what).clone()),
        );
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: Ptr<i8>,
    ) {
        let category = category.const_cast();
        {
            temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                {
                    let __v: Value<std_error_code> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_error_code::constructor_2(
                        __v.as_pointer(),
                        value,
                        LvalueRef::bind((category).clone()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                LvalueRef::bind(temporary!(
                    __tmp_12 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_8(this: Ptr<Self>, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write(field!(_a0, code_).cloned());
    }
    pub fn constructor_9(this: Ptr<Self>, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
libcc2rs::shared_static!(
    static category_38: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_38.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static category_39: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_39.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn __cpp2rust_check_thread_40(mut error: i32) {
    if error != 0 {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_system_error as ZeroInitialization>::zero_init());
                std_system_error::constructor_4(
                    __p.clone(),
                    error,
                    LvalueRef::bind(({ generic_category_33() }).const_cast()),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_defer_lock_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_try_to_lock_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_adopt_lock_t {}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_mutex {
    #[offset(0)]
    #[byte_size(40)]
    mutex_: PthreadMutex,
}
impl std_mutex {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, mutex_).write(Default::default());
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_check_thread_40(libcc2rs::c_pthread_mutex_lock(field_ptr!(this, mutex_)))
        };
    }
    pub fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return libcc2rs::c_pthread_mutex_trylock(field_ptr!(this, mutex_)) == 0;
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_unlock(field_ptr!(this, mutex_));
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadMutex> {
        let this = this.as_pointer();
        return field_ptr!(this, mutex_);
    }
}
impl Destructible for std_mutex {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_destroy(field_ptr!(this, mutex_));
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std_lock_guard_std_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_mutex>,
}
impl std_lock_guard_std_mutex_ {
    pub fn constructor_1(this: Ptr<Self>, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        {
            std_mutex::lock(LvalueRef::bind((field!(this, mutex_).cloned()).clone()))
        };
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_mutex::unlock(LvalueRef::bind((field!(this, mutex_).cloned()).clone()))
        };
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_thread_exit_action {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_thread_exit_action_VTable>,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_thread_exit_action>,
}
pub struct std___cpp2rust_thread_exit_action_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_thread_exit_action>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_thread_exit_action>),
    pub __destroy: fn(Ptr<std___cpp2rust_thread_exit_action>),
    pub run: fn(LvalueRef<std___cpp2rust_thread_exit_action>),
}
impl std___cpp2rust_thread_exit_action {
    const __VTABLE_0: std___cpp2rust_thread_exit_action_VTable =
        std___cpp2rust_thread_exit_action_VTable {
            __type: TypeInfo::of::<std___cpp2rust_thread_exit_action>(
                c"St29__cpp2rust_thread_exit_action",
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
            run: |__this| pure_virtual_call(),
        };
    pub fn run_virtual(this: LvalueRef<std___cpp2rust_thread_exit_action>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this)
    }
}
impl std___cpp2rust_thread_exit_action {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_exit_action>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_action {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_exit_action>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_action {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_exit_action>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_exit_action::__VTABLE_0));
        field!(this, next).write(field!(_a0, next).cloned());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_exit_action::__VTABLE_0));
        field!(this, next).write(Ptr::<std___cpp2rust_thread_exit_action>::null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(32)]
pub struct std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_thread_exit_action,
    #[offset(16)]
    #[byte_size(16)]
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    const __VTABLE_0: std___cpp2rust_thread_exit_action_VTable = std___cpp2rust_thread_exit_action_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>(c"St27__cpp2rust_thread_exit_callIZNSt18__cpp2rust_promiseIvE21finish_at_thread_exitEvEUlvE_E"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>(offset_of_field!(std___cpp2rust_thread_exit_call__lambda_at_future_400_31__, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>(offset_of_field!(std___cpp2rust_thread_exit_call__lambda_at_future_400_31__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>(offset_of_field!(std___cpp2rust_thread_exit_call__lambda_at_future_400_31__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, |  { std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>(offset_of_field!(std___cpp2rust_thread_exit_call__lambda_at_future_400_31__, __base))), ) },};
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>,
    ) {
        std___cpp2rust_thread_exit_action::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_exit_call__lambda_at_future_400_31__ {
    pub fn constructor_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_thread_exit_action::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            ({ ((*this.upgrade().deref()).f_).clone() }).call()
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_exit_action::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_exit_action::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_thread_exit_actions {
    #[offset(0)]
    #[byte_size(8)]
    pub first: Ptr<std___cpp2rust_thread_exit_action>,
}
impl std___cpp2rust_thread_exit_actions {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for std___cpp2rust_thread_exit_actions {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while !((field!(this, first).cloned()).is_null()) {
            let mut action: Ptr<std___cpp2rust_thread_exit_action> = field!(this, first).cloned();
            field!(this, first).write(field!(action, next).cloned());
            {
                std___cpp2rust_thread_exit_action::run_virtual(LvalueRef::bind((action).clone()))
            };
            {
                let __p = (action).clone();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
        }
    }
}
impl Default for std___cpp2rust_thread_exit_actions {
    fn default() -> Self {
        {
            std___cpp2rust_thread_exit_actions {
                first: Ptr::<std___cpp2rust_thread_exit_action>::null(),
            }
        }
    }
}
pub fn __cpp2rust_at_thread_exit_41(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    let _ = actions_42.with(|_| ());
    let mut action : Ptr< std___cpp2rust_thread_exit_action > = ({ let __p = Ptr::alloc(<std___cpp2rust_thread_exit_call__lambda_at_future_400_31__  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_exit_call__lambda_at_future_400_31__::constructor_1(__p.clone(), RvalueRef::bind(f .as_pointer() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    field!(action, next).write({ (*actions_42.with(Value::clone).borrow()).first.clone() });
    (*actions_42.with(Value::clone).borrow_mut()).first = (action).clone();
}
libcc2rs::thread_static!(
    static actions_42: Value<std___cpp2rust_thread_exit_actions> = {
        let __static: Value<std___cpp2rust_thread_exit_actions> =
            Rc::new(RefCell::new(<std___cpp2rust_thread_exit_actions>::default()));
        libcc2rs::register_thread_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                actions_42.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_lock_std_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_mutex>,
    #[offset(8)]
    owns_: bool,
}
impl std_unique_lock_std_mutex_ {
    pub fn constructor_2(this: Ptr<Self>, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        field!(this, owns_).write(false);
        {
            std_unique_lock_std_mutex_::lock(LvalueRef::bind(this.clone()))
        };
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_unique_lock_std_mutex_::check(LvalueRef::bind(this.clone()))
        };
        {
            std_mutex::lock(LvalueRef::bind(field!(this, mutex_).cloned()))
        };
        field!(this, owns_).write(true);
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std_mutex> {
        let this = this.as_pointer();
        let mut mutex: Ptr<std_mutex> = field!(this, mutex_).cloned();
        field!(this, mutex_).write(Ptr::<std_mutex>::null());
        field!(this, owns_).write(false);
        return mutex;
    }
    pub fn mutex(this: LvalueRef<Const<Self>>) -> Ptr<std_mutex> {
        let this = this.const_cast();
        return field!(this, mutex_).cloned();
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (field!(this, mutex_).cloned()).is_null() {
            {
                __cpp2rust_check_thread_40(libc::EPERM)
            };
        }
        if field!(this, owns_).read() {
            {
                __cpp2rust_check_thread_40(libc::EDEADLK)
            };
        }
    }
}
impl Destructible for std_unique_lock_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, owns_).read() {
            {
                std_mutex::unlock(LvalueRef::bind(field!(this, mutex_).cloned()))
            };
        }
    }
}
pub type std_cv_status = i32;
pub const std_cv_status_no_timeout: std_cv_status = 0;
pub const std_cv_status_timeout: std_cv_status = 1;
#[derive(TypeTraits, CppRecord)]
#[byte_size(48)]
pub struct std_condition_variable {
    #[offset(0)]
    #[byte_size(48)]
    cond_: PthreadCond,
}
impl std_condition_variable {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, cond_).write(Default::default());
    }
    pub fn notify_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_cond_signal(field_ptr!(this, cond_));
    }
    pub fn notify_all(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_cond_broadcast(field_ptr!(this, cond_));
    }
    pub fn wait(this: LvalueRef<Self>, lock: LvalueRef<std_unique_lock_std_mutex_>) {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        libcc2rs::c_pthread_cond_wait(field_ptr!(this, cond_), {
            std_mutex::native_handle(LvalueRef::bind({
                std_unique_lock_std_mutex_::mutex(LvalueRef::bind((lock).clone()))
            }))
        });
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadCond> {
        let this = this.as_pointer();
        return field_ptr!(this, cond_);
    }
}
impl Destructible for std_condition_variable {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        0;
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_thread_main {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_thread_main_VTable>,
}
pub struct std___cpp2rust_thread_main_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___cpp2rust_thread_main>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_thread_main>),
    pub __destroy: fn(Ptr<std___cpp2rust_thread_main>),
    pub run: fn(LvalueRef<std___cpp2rust_thread_main>),
}
impl std___cpp2rust_thread_main {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_main>(c"St22__cpp2rust_thread_main"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this| pure_virtual_call(),
    };
    pub fn run_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this)
    }
}
impl std___cpp2rust_thread_main {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_main>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_main>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ {
    pub fn constructor_1_1(this: Ptr<Self>, f: FnPtr<fn(u64)>, values: RvalueRef<u64>) {
        let values = values.as_pointer();
        std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_::__VTABLE_0,
        ));
        field!(this, f_).write((f).clone());
        std_tuple_unsigned_long_::constructor_3_1(
            field_ptr!(this, args_),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn(u64)>,
    #[offset(16)]
    #[byte_size(8)]
    args_: std_tuple_unsigned_long_,
}
impl std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>(
            c"St22__cpp2rust_thread_callIPFvmEJmEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>(offset_of_field!(std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>(offset_of_field!(std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>(offset_of_field!(std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        run: |__this| {
            std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>(offset_of_field!(std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_, __base))), )
        },
    };
    pub fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_ {
    pub fn run(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_::call_3_0(
                LvalueRef::bind(this.clone()),
                <std___cpp2rust_indices_0_>::default(),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_::__VTABLE_0,
        ));
        field!(this, f_).write(field!(_a0, f_).cloned());
        field!(this, args_).write(field!(_a0, args_).cloned());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_thread_main::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
        field!(this, args_).write({ (*_a0.upgrade().deref()).args_.clone() });
    }
    fn call_3_0(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0_) {
        let this = this.as_pointer();
        {
            __invoke_2(
                RvalueRef::bind(field_ptr!(this, f_)),
                RvalueRef::bind(
                    ({ get_16(LvalueRef::bind(field_ptr!(this, args_))) }).as_pointer(),
                ),
            )
        };
    }
}
impl std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ { pub  fn constructor_1_1(this: Ptr<Self>, f: FnPtr<fn(LvalueRef<std_future_void_ >,)> , values: RvalueRef<Ptr<std_future_void_> >, ) { let values = values.as_pointer(); std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___::__VTABLE_0)); field!(this, f_).write((f ).clone() ); std_tuple_std_reference_wrapper_std_future_void___::constructor_3_1(field_ptr!(this, args_), RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_thread_main,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn(LvalueRef<std_future_void_>)>,
    #[offset(16)]
    #[byte_size(8)]
    args_: std_tuple_std_reference_wrapper_std_future_void___,
}
impl std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___>(c"St22__cpp2rust_thread_callIPFvRSt6futureIvEEJSt17reference_wrapperIS1_EEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___>(offset_of_field!(std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___>(offset_of_field!(std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___, __base)); __p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___>(offset_of_field!(std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, |  { std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___>(offset_of_field!(std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___, __base))), ) },}; pub  fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ { pub fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___::call_3_0 ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0_ >::default() , ) }   ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___::__VTABLE_0)); field!(this, f_).write(field!(_a0, f_).cloned() ); field!(this, args_).write(field!(_a0, args_).cloned() ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___::__VTABLE_0)); field!(this, f_).write({ (*_a0.upgrade().deref()) . f_ .clone() } ); std_tuple_std_reference_wrapper_std_future_void___::constructor_5(field_ptr!(this, args_), RvalueRef::bind(field_ptr!(_a0 , args_) )) ;
} fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer();   { __invoke_3 ( RvalueRef ::bind ( field_ptr!(this , f_) ) , RvalueRef ::bind ( (  { get_17 ( LvalueRef ::bind ( field_ptr!(this , args_) ) , ) }   ).as_pointer() ) , ) }   ;
} }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { pub  fn constructor_1_1(this: Ptr<Self>, f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> > >, values: RvalueRef<Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > >, ) { let f = f.as_pointer(); let values = values.as_pointer(); std___cpp2rust_thread_main::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::__VTABLE_0)); field!(this, f_).write( f.read()  ); std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::constructor_3_1(field_ptr!(this, args_), RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_thread_main , #[offset(8)] #[byte_size(16)] f_ : MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> > , #[offset(24)] #[byte_size(8)] args_ : std_tuple_std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ , }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_>(c"St22__cpp2rust_thread_callIMSt22__cpp2rust_async_stateImSt21__cpp2rust_async_callImPFmmEJiEEEFvvEJPS5_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_, __base)); __p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, |  { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::run(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_>(offset_of_field!(std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_, __base))), ) },}; pub  fn run_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_>, ) { std___cpp2rust_thread_main::run_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ { pub fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::call_3_0 ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0_ >::default() , ) }   ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::__VTABLE_0)); field!(this, f_).write(field!(_a0, f_).cloned() ); field!(this, args_).write(field!(_a0, args_).cloned() ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_thread_main::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::__VTABLE_0)); field!(this, f_).write({ (*_a0.upgrade().deref()) . f_ .clone() } ); field!(this, args_).write({ (*_a0.upgrade().deref()) . args_ .clone() } ); } fn call_3_0 ( this: LvalueRef<Self> , mut _a0 : std___cpp2rust_indices_0_ , ) { let this = this.as_pointer();   { __invoke_6 ( RvalueRef ::bind ( field_ptr!(this , f_) ) , RvalueRef ::bind ( (  { get_20 ( LvalueRef ::bind ( field_ptr!(this , args_) ) , ) }   ).as_pointer() ) , ) }   ;
} }
pub fn __cpp2rust_run_thread_43(mut main: AnyPtr) -> AnyPtr {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(main .reinterpret_cast::<std___cpp2rust_thread_main>() ));
    {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(owner .as_pointer() ) , )
        }))
    };
    return AnyPtr::default();
}
impl std_thread {
    pub fn constructor_2_1(this: Ptr<Self>, f: FnPtr<fn(u64)>, args: RvalueRef<u64>) {
        let args = args.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call_void__ptr__unsigned_long___unsigned_long_::constructor_1_1(__p.clone(), (f ).clone() , RvalueRef::bind((args ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        {
            __cpp2rust_check_thread_40 ( libcc2rs::c_pthread_create(   field_ptr!(field_ptr!(this , id_) , thread_)    ,  Ptr::<PthreadAttr>::null()  ,  FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_43)  ,  (  { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) }   ).to_any()  ) , )
        };
        {
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        };
    }
}
impl std_thread {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        f: FnPtr<fn(LvalueRef<std_future_void_>)>,
        args: RvalueRef<Ptr<std_future_void_>>,
    ) {
        let args = args.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call_void__ptr__std_future_void__ref___std_reference_wrapper_std_future_void___::constructor_1_1(__p.clone(), (f ).clone() , RvalueRef::bind((args ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        {
            __cpp2rust_check_thread_40 ( libcc2rs::c_pthread_create(   field_ptr!(field_ptr!(this , id_) , thread_)    ,  Ptr::<PthreadAttr>::null()  ,  FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_43)  ,  (  { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) }   ).to_any()  ) , )
        };
        {
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        };
    }
}
impl std_thread {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> > >,
        args: RvalueRef<Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > >,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(({ let __p = Ptr::alloc(<std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_thread_call_void__std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_____std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int___ptr_::constructor_1_1(__p.clone(), RvalueRef::bind((f ).clone() ), RvalueRef::bind((args ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        {
            __cpp2rust_check_thread_40 ( libcc2rs::c_pthread_create(   field_ptr!(field_ptr!(this , id_) , thread_)    ,  Ptr::<PthreadAttr>::null()  ,  FnPtr::<fn(AnyPtr ,) -> AnyPtr >::new(__cpp2rust_run_thread_43)  ,  (  { std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(main .as_pointer() ) , ) }   ).to_any()  ) , )
        };
        {
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(main .as_pointer() ) , )
        };
    }
}
pub fn operator_eq_44(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return a.thread_ == b.thread_;
}
pub fn operator_ne_45(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({ operator_eq_44(a, b) });
}
pub fn operator_lt_46(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return a.thread_ < b.thread_;
}
pub fn operator_gt_47(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return { operator_lt_46(b, a) };
}
pub fn operator_le_48(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({ operator_lt_46(b, a) });
}
pub fn operator_ge_49(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({ operator_lt_46(a, b) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_thread_id {
    #[offset(0)]
    thread_: u64,
}
impl std_thread_id {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut thread: u64) {
        field!(this, thread_).write(thread);
    }
}
impl Default for std_thread_id {
    fn default() -> Self {
        { std_thread_id { thread_: 0_u64 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_thread {
    #[offset(0)]
    #[byte_size(8)]
    id_: std_thread_id,
}
impl std_thread {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_thread>) {
        let other = other.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        {
            std_thread::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, id_)).bind_lvalue(),
            (field_ptr!(other, id_)).bind_lvalue(),
        );
    }
    pub fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({ operator_eq_44(field!(this, id_).read(), <std_thread_id>::default()) });
    }
    pub fn join(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_check_thread_40(if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
                libcc2rs::c_pthread_join(
                    field!(field!(this, id_), thread_).read(),
                    Ptr::<AnyPtr>::null(),
                )
            } else {
                libc::EINVAL
            })
        };
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn detach(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_check_thread_40(if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
                libcc2rs::c_pthread_detach(field!(field!(this, id_), thread_).read())
            } else {
                libc::EINVAL
            })
        };
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.const_cast();
        return field!(this, id_).read();
    }
    pub fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        return field!(field!(this, id_), thread_).read();
    }
    pub fn hardware_concurrency() -> u32 {
        return (libcc2rs::c_sysconf((84_u32) as i32)) as u32;
    }
}
impl Destructible for std_thread {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_thread>) -> LvalueRef<std_thread> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
            libcc2rs::terminate();
        }
        ({
            std_thread::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_thread {
    fn default() -> Self {
        {
            std_thread {
                id_: <std_thread_id>::default(),
            }
        }
    }
}
pub type std_future_errc = i32;
pub const std_future_errc_future_already_retrieved: std_future_errc = 1;
pub const std_future_errc_promise_already_satisfied: std_future_errc = 2;
pub const std_future_errc_no_state: std_future_errc = 3;
pub const std_future_errc_broken_promise: std_future_errc = 4;
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_future_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_future_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_category>(c"St26__cpp2rust_future_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_future_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_future_category>(
                    offset_of_field!(std___cpp2rust_future_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_future_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_future_category>(
                        offset_of_field!(std___cpp2rust_future_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_future_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_future_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"future");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        'switch: {
            match { (code) as std_future_errc } {
                __v if __v == std_future_errc_broken_promise => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Broken promise")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == std_future_errc_future_already_retrieved => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Future already retrieved"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == std_future_errc_promise_already_satisfied => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Promise already satisfied"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == std_future_errc_no_state => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"No associated state")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                _ => {}
            }
        };
        __return.write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"Unknown error")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_future_category::__VTABLE_0));
    }
}
pub fn future_category_50() -> LvalueRef<Const<std_error_category>> {
    let _ = category_51.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_51.with(|v| v.as_pointer()), __base));
}
pub fn make_error_code_52(mut e: std_future_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            e as i32,
            LvalueRef::bind(({ future_category_50() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_future_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
    #[offset(40)]
    #[byte_size(16)]
    code_: std_error_code,
}
impl std_future_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_future_error>(c"St12future_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_future_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl std_future_error {
    fn delete_virtual(__p: Ptr<std_future_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_future_error {
    fn destroy_virtual(this: LvalueRef<std_future_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_future_error {
    pub fn constructor_1(this: Ptr<Self>, mut e: std_future_errc) {
        {
            temporary!(__tmp_15: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_14: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_logic_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_13 = Rc::new(RefCell::new({
                        let mut __s =
                            (Ptr::<i8>::from_string_literal(b"std::future_error: ")).to_c_bytes();
                        __s.extend_from_slice(
                            &(*temporary!(__tmp_14, {
                                std_error_code::message(
                                    LvalueRef::bind(temporary!(
                                        __tmp_15 =
                                            Rc::new(RefCell::new({ make_error_code_52(e,) }))
                                    )),
                                    __tmp_14.as_pointer(),
                                )
                            })
                            .upgrade()
                            .deref()),
                        );
                        __s
                    }))
                )),
            )
        };
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write({ make_error_code_52(e) });
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_future_error>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write(field!(_a0, code_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_future_error>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
pub type std_future_status = i32;
pub const std_future_status_ready: std_future_status = 0;
pub const std_future_status_timeout: std_future_status = 1;
pub const std_future_status_deferred: std_future_status = 2;
pub type std_launch = i32;
pub const std_launch_async: std_launch = 1;
pub const std_launch_deferred: std_launch = 2;
pub fn operator_bitand_53(mut a: std_launch, mut b: std_launch) -> std_launch {
    return ((a as i32) & (b as i32)) as std_launch;
}
pub fn operator_bitor_54(mut a: std_launch, mut b: std_launch) -> std_launch {
    return ((a as i32) | (b as i32)) as std_launch;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_future_void_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_void_,
}
impl std_future_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let state = state.as_pointer();
        {
            temporary!(__tmp_16: Value<std_shared_ptr_std___cpp2rust_future_state_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_void_::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_16,
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(
                        __tmp_16.as_pointer(),
                        RvalueRef::bind((state).clone())
                    )
                )),
            )
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_future_void_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_void_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn get(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_future_void_::state(LvalueRef::bind(field_ptr!(this, __base)))
        };
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(RvalueRef::bind(
                field_ptr!(field_ptr!(this, __base), state_)
            ))
        );
        {
            std___cpp2rust_future_state_void_::get(LvalueRef::bind({
                std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(LvalueRef::bind(
                    state.as_pointer(),
                ))
            }))
        };
    }
}
impl MoveAssignable for std_future_void_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_future_void_>,
    ) -> LvalueRef<std_future_void_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        assign!(
            *field_ptr!(field_ptr!(this, __base), state_) =
                RvalueRef(*field_ptr!(field_ptr!(other, __base), state_))
        );
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_future_void_ {
    fn default() -> Self {
        {
            std_future_void_ {
                __base: <std___cpp2rust_future_void_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_future_unsigned_long_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_unsigned_long_,
}
impl std_future_unsigned_long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>,
    ) {
        let state = state.as_pointer();
        {
            temporary!(__tmp_17: Value<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_unsigned_long_::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_17,
                    std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
                        __tmp_17.as_pointer(),
                        RvalueRef::bind((state).clone())
                    )
                )),
            )
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_future_unsigned_long_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_unsigned_long_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn get(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        {
            std___cpp2rust_future_unsigned_long_::state(LvalueRef::bind(field_ptr!(this, __base)))
        };
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
                RvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_))
            )
        );
        return ({
            std___cpp2rust_future_state_unsigned_long_::get(LvalueRef::bind({
                std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::operator_arrow(
                    LvalueRef::bind(state.as_pointer()),
                )
            }))
        })
        .as_pointer()
        .read();
    }
}
impl Default for std_future_unsigned_long_ {
    fn default() -> Self {
        {
            std_future_unsigned_long_ {
                __base: <std___cpp2rust_future_unsigned_long_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_shared_future_void_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_void_,
}
impl std_shared_future_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, other: RvalueRef<std_future_void_>) {
        let other = other.as_pointer();
        {
            temporary!(__tmp_18: Value<std_shared_ptr_std___cpp2rust_future_state_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_future_void_::constructor_2(
                field_ptr!(this, __base),
                ParameterObject::bind(temporary!(
                    __tmp_18,
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(
                        __tmp_18.as_pointer(),
                        RvalueRef::bind(field_ptr!(field_ptr!(other, __base), state_))
                    )
                )),
            )
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        {
            std___cpp2rust_future_state_void_::get(LvalueRef::bind(
                ({ std___cpp2rust_future_void_::state(LvalueRef::bind(field_ptr!(this, __base))) })
                    .as_pointer(),
            ))
        };
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_shared_future_void_>>) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_future_void_::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_shared_future_void_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_void_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
impl Default for std_shared_future_void_ {
    fn default() -> Self {
        {
            std_shared_future_void_ {
                __base: <std___cpp2rust_future_void_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_shared_future_unsigned_long_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_unsigned_long_,
}
impl std_shared_future_unsigned_long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_shared_future_unsigned_long_>>) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_future_unsigned_long_::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_shared_future_unsigned_long_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_unsigned_long_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
impl Default for std_shared_future_unsigned_long_ {
    fn default() -> Self {
        {
            std_shared_future_unsigned_long_ {
                __base: <std___cpp2rust_future_unsigned_long_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_promise_void_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_promise_void_,
}
impl std_promise_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_promise_void_::constructor_1(field_ptr!(this, __base));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std_promise_void_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_promise_void_::constructor_2(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_promise_void_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_shared_ptr_std___cpp2rust_future_state_void__::swap(
                LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
                LvalueRef::bind(field_ptr!(field_ptr!(other, __base), state_)),
            )
        };
    }
    pub fn set_value(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_future_state_void_::set(LvalueRef::bind(
                ({
                    std___cpp2rust_promise_void_::state(LvalueRef::bind(field_ptr!(this, __base)))
                })
                .as_pointer(),
            ))
        };
        {
            std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                {
                    std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                        LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
                    )
                },
                __base
            )))
        };
    }
    pub fn set_value_at_thread_exit(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_future_state_void_::set(LvalueRef::bind(
                ({
                    std___cpp2rust_promise_void_::state(LvalueRef::bind(field_ptr!(this, __base)))
                })
                .as_pointer(),
            ))
        };
        {
            std___cpp2rust_promise_void_::finish_at_thread_exit(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        };
    }
}
impl MoveAssignable for std_promise_void_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_promise_void_>,
    ) -> LvalueRef<std_promise_void_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_19: Value<std_promise_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_promise_void_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_19,
                        std_promise_void_::constructor_2(
                            __tmp_19.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(112)]
pub struct std___cpp2rust_future_base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_future_base_VTable>,
    #[offset(8)]
    #[byte_size(40)]
    mutex_: std_mutex,
    #[offset(48)]
    #[byte_size(48)]
    cond_: std_condition_variable,
    #[offset(96)]
    #[byte_size(8)]
    exception_: ExceptionPtr,
    #[offset(104)]
    claimed_: bool,
    #[offset(105)]
    ready_: bool,
    #[offset(106)]
    retrieved_: bool,
}
pub struct std___cpp2rust_future_base_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___cpp2rust_future_base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_future_base>),
    pub __destroy: fn(Ptr<std___cpp2rust_future_base>),
    pub is_deferred: fn(LvalueRef<Const<std___cpp2rust_future_base>>) -> bool,
    pub complete: fn(LvalueRef<std___cpp2rust_future_base>),
}
impl std___cpp2rust_future_base {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_base>(c"St22__cpp2rust_future_base"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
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
        is_deferred: |__this| {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
        },
        complete: |__this| {
            std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
        },
    };
    pub fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_future_base>>) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().is_deferred;
        __f(this)
    }
    pub fn complete_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().complete;
        __f(this)
    }
}
impl std___cpp2rust_future_base {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        std_mutex::constructor_1(field_ptr!(this, mutex_));
        std_condition_variable::constructor_1(field_ptr!(this, cond_));
        field!(this, exception_).write(ExceptionPtr::default());
        field!(this, claimed_).write(false);
        field!(this, ready_).write(false);
        field!(this, retrieved_).write(false);
    }
    pub fn is_deferred(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn complete(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn wait(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_future_base::complete_virtual(LvalueRef::bind(this.clone()))
        };
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        'loop_: while !(field!(this, ready_).read()) {
            {
                std_condition_variable::wait(
                    LvalueRef::bind(field_ptr!(this, cond_)),
                    LvalueRef::bind(lock.as_pointer()),
                )
            };
        }
    }
    pub fn claim(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if field!(this, claimed_).read() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(
                        __p.clone(),
                        std_future_errc_promise_already_satisfied,
                    );
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        field!(this, claimed_).write(true);
    }
    pub fn check_unclaimed(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if field!(this, claimed_).read() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(
                        __p.clone(),
                        std_future_errc_promise_already_satisfied,
                    );
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
    }
    pub fn unclaim(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        field!(this, claimed_).write(false);
    }
    pub fn finish(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        field!(this, ready_).write(true);
        {
            std_condition_variable::notify_all(LvalueRef::bind(field_ptr!(this, cond_)))
        };
    }
    pub fn set_exception(this: LvalueRef<Self>, exception: ExceptionPtr) {
        let this = this.as_pointer();
        let exception: Value<ExceptionPtr> = Rc::new(RefCell::new(exception));
        {
            std___cpp2rust_future_base::claim(LvalueRef::bind(this.clone()))
        };
        {
            field!(this, exception_).write({ ::std::mem::take(&mut (*exception.borrow_mut())) });
        };
    }
    pub fn abandon(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            object!(
                lock,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
            );
            if field!(this, claimed_).read() {
                return;
            }
            field!(this, claimed_).write(true);
        }
        {
            temporary!(__tmp_21: Value<std_future_error > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_20: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (temporary!(
                __tmp_20 = Rc::new(RefCell::new({
                    temporary!(
                        __tmp_21,
                        std_future_error::constructor_1(
                            __tmp_21.as_pointer(),
                            std_future_errc_broken_promise
                        )
                    );
                    make_exception_ptr_55(ParameterObject::bind(__tmp_21.as_pointer()))
                }))
            ))
            .with_mut(|__b0| {
                field!(this, exception_).write(::std::mem::take(__b0));
            })
        };
        {
            std___cpp2rust_future_base::finish(LvalueRef::bind(this.clone()))
        };
    }
    pub fn retrieve(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if field!(this, retrieved_).read() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(
                        __p.clone(),
                        std_future_errc_future_already_retrieved,
                    );
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        field!(this, retrieved_).write(true);
    }
    pub fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if {
            temporary!(__tmp_22: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ((*this.upgrade().deref()).exception_)
                != (*temporary!(__tmp_22 = Rc::new(RefCell::new(ExceptionPtr::default())))
                    .upgrade()
                    .deref())
        } {
            libcc2rs::rethrow_exception(field!(this, exception_).cloned());
        }
    }
}
impl Destructible for std___cpp2rust_future_base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cond_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(112)]
pub struct std___cpp2rust_future_state_void_ {
    #[offset(0)]
    #[byte_size(112)]
    pub __base: std___cpp2rust_future_base,
}
impl std___cpp2rust_future_state_void_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable =
        std___cpp2rust_future_base_VTable {
            __type: TypeInfo::of::<std___cpp2rust_future_state_void_>(
                c"St23__cpp2rust_future_stateIvE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_future_state_void_>(
                    offset_of_field!(std___cpp2rust_future_state_void_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_void_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_future_state_void_>(
                    offset_of_field!(std___cpp2rust_future_state_void_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_future_state_void_>(
                    offset_of_field!(std___cpp2rust_future_state_void_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            is_deferred: |__this| {
                std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
            },
            complete: |__this| {
                std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
            },
        };
}
impl std___cpp2rust_future_state_void_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_state_void_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_void_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_void_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_void_ {
    pub fn set(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_future_base::claim(LvalueRef::bind(field_ptr!(this, __base)))
        };
    }
    pub fn get(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_future_base::wait(LvalueRef::bind(field_ptr!(this, __base)))
        };
        {
            std___cpp2rust_future_base::rethrow(LvalueRef::bind(field_ptr!(this, __base)))
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_future_base::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_void_::__VTABLE_0));
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(120)]
pub struct std___cpp2rust_future_state_unsigned_long_ {
    #[offset(0)]
    #[byte_size(112)]
    pub __base: std___cpp2rust_future_base,
    #[offset(112)]
    #[byte_size(8)]
    value_: std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__,
}
impl std___cpp2rust_future_state_unsigned_long_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_unsigned_long_>(
            c"St23__cpp2rust_future_stateImE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_unsigned_long_>(
                offset_of_field!(std___cpp2rust_future_state_unsigned_long_, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_unsigned_long_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_unsigned_long_>(
                offset_of_field!(std___cpp2rust_future_state_unsigned_long_, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_unsigned_long_>(
                offset_of_field!(std___cpp2rust_future_state_unsigned_long_, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
        },
        complete: |__this| {
            std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
        },
    };
}
impl std___cpp2rust_future_state_unsigned_long_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_state_unsigned_long_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_unsigned_long_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_unsigned_long_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_unsigned_long_ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<u64> {
        let this = this.as_pointer();
        {
            std___cpp2rust_future_base::wait(LvalueRef::bind(field_ptr!(this, __base)))
        };
        {
            std___cpp2rust_future_base::rethrow(LvalueRef::bind(field_ptr!(this, __base)))
        };
        return LvalueRef::bind(
            ({
                std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::operator_deref(
                    LvalueRef::bind(field_ptr!(this, value_)),
                )
            })
            .as_pointer(),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_future_base::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_future_state_unsigned_long_::__VTABLE_0,
        ));
        std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::construct(field_ptr!(
            this, value_
        ));
    }
    pub fn set_1_unsigned_long(this: LvalueRef<Self>, value: RvalueRef<u64>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std___cpp2rust_future_base::claim(LvalueRef::bind(field_ptr!(this, __base)))
        };
        match ::libcc2rs::catch::<()>(&["..."], || {
            {
                std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::reset(
                    LvalueRef::bind(field_ptr!(this, value_)),
                    Ptr::alloc(value.read()),
                )
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                {
                    std___cpp2rust_future_base::unclaim(LvalueRef::bind(field_ptr!(this, __base)))
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
    }
    pub fn set_result_2_class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ref(
        this: LvalueRef<Self>,
        f: LvalueRef<
            std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_,
        >,
    ) {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            temporary!(__tmp_23: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_23 = Rc::new(RefCell::new({
                        std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_ :: operator_call ( LvalueRef::bind((f ).clone()) , )
                    }))
                );
                std___cpp2rust_future_state_unsigned_long_::set_1_unsigned_long(
                    LvalueRef::bind(__object),
                    RvalueRef::bind(__tmp_23.as_pointer()),
                )
            }
        };
    }
}
impl Destructible for std___cpp2rust_future_state_unsigned_long_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_future_state_unsigned_long_::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn __cpp2rust_set_result_56(
    state: LvalueRef<std___cpp2rust_future_state_unsigned_long_>,
    f: LvalueRef<std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_>,
) {
    let state = state.as_pointer();
    let f = f.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        {
            std___cpp2rust_future_state_unsigned_long_::set_result_2_class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ref ( LvalueRef::bind((state ).clone()) , LvalueRef ::bind ( (f ).clone() ) , )
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            {
                std___cpp2rust_future_base::set_exception(
                    LvalueRef::bind(field_ptr!(state, __base)),
                    libcc2rs::current_exception(),
                )
            };
        }
        _ => unreachable!(),
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_future_void_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_void__,
}
impl std___cpp2rust_future_void_ {
    pub fn wait(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        {
            std___cpp2rust_future_base::wait(LvalueRef::bind(field_ptr!(
                ({ std___cpp2rust_future_void_::state(LvalueRef::bind(this.clone()),) })
                    .as_pointer(),
                __base
            )))
        };
    }
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_void__>,
    ) {
        let state = state.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(
            field_ptr!(this, state_),
            RvalueRef::bind((state).clone()),
        );
    }
    fn state(this: LvalueRef<Const<Self>>) -> LvalueRef<std___cpp2rust_future_state_void_> {
        let this = this.const_cast();
        if {
            operator_eq_28(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        } {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            ({
                std_shared_ptr_std___cpp2rust_future_state_void__::operator_deref(LvalueRef::bind(
                    field_ptr!(this, state_),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_future_void_>>) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_9(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(_a0, state_)),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_future_void_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
    }
}
impl Default for std___cpp2rust_future_void_ {
    fn default() -> Self {
        {
            std___cpp2rust_future_void_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_void__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_future_unsigned_long_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_unsigned_long__,
}
impl std___cpp2rust_future_unsigned_long_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(
        this: Ptr<Self>,
        state: ParameterObject<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>,
    ) {
        let state = state.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
            field_ptr!(this, state_),
            RvalueRef::bind((state).clone()),
        );
    }
    fn state(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_future_state_unsigned_long_> {
        let this = this.const_cast();
        if {
            operator_eq_29(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        } {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            ({
                std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::operator_deref(
                    LvalueRef::bind(field_ptr!(this, state_)),
                )
            })
            .as_pointer(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_future_unsigned_long_>>,
    ) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_9(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(_a0, state_)),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_future_unsigned_long_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
    }
}
impl Default for std___cpp2rust_future_unsigned_long_ {
    fn default() -> Self {
        {
            std___cpp2rust_future_unsigned_long_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>::default(),
            }
        }
    }
}
impl std_future_void_ {
    pub fn share(this: LvalueRef<Self>, __return: Ptr<std_shared_future_void_>) {
        let this = this.as_pointer();
        std_shared_future_void_::constructor_2(__return.clone(), RvalueRef::bind((this).clone()));
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_promise_void_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_void__,
}
impl std___cpp2rust_promise_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        {
            make_shared_27(field_ptr!(this, state_))
        };
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_promise_void_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
    }
    pub fn get_future(this: LvalueRef<Self>, __return: Ptr<std_future_void_>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_future_base::retrieve(LvalueRef::bind(field_ptr!(
                ({ std___cpp2rust_promise_void_::state(LvalueRef::bind(this.clone()),) })
                    .as_pointer(),
                __base
            )))
        };
        {
            temporary!(__tmp_24: Value<std_shared_ptr_std___cpp2rust_future_state_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_future_void_::constructor_2(
                __return.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_24,
                    std_shared_ptr_std___cpp2rust_future_state_void__::constructor_9(
                        __tmp_24.as_pointer(),
                        LvalueRef::bind(field_ptr!(this, state_))
                    )
                )),
            )
        };
        return;
    }
    fn state(this: LvalueRef<Self>) -> LvalueRef<std___cpp2rust_future_state_void_> {
        let this = this.as_pointer();
        if {
            operator_eq_28(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        } {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(__p.clone(), std_future_errc_no_state);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }
        return LvalueRef::bind(
            ({
                std_shared_ptr_std___cpp2rust_future_state_void__::operator_deref(LvalueRef::bind(
                    field_ptr!(this, state_),
                ))
            })
            .as_pointer(),
        );
    }
    fn finish_at_thread_exit(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            state,
            std_shared_ptr_std___cpp2rust_future_state_void__::constructor_9(LvalueRef::bind(
                field_ptr!(this, state_)
            ))
        );
        {
            __cpp2rust_at_thread_exit_41(lambda!(
                {
                    #[copy_constructor(
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_9
                    )]
                    #[move_constructor(
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_11
                    )]
                    let state: Value<
                        std_shared_ptr_std___cpp2rust_future_state_void__,
                    > = Rc::new(RefCell::new({
                        let __v: Value<std_shared_ptr_std___cpp2rust_future_state_void__> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_shared_ptr_std___cpp2rust_future_state_void__::constructor_9(
                            __v.as_pointer(),
                            LvalueRef::bind(state.as_pointer()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }));
                },
                || {
                    {
                        std___cpp2rust_future_base::finish(LvalueRef::bind(field_ptr!(
                            {
                                std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                                    LvalueRef::bind(state.as_pointer()),
                                )
                            },
                            __base
                        )))
                    };
                }
            ))
        };
    }
}
impl Destructible for std___cpp2rust_promise_void_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if {
            operator_ne_30(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        } {
            {
                std___cpp2rust_future_base::abandon(LvalueRef::bind(field_ptr!(
                    {
                        std_shared_ptr_std___cpp2rust_future_state_void__::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, state_)),
                        )
                    },
                    __base
                )))
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(144)]
pub struct std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__
{
    #[offset(0)]
    #[byte_size(120)]
    pub __base: std___cpp2rust_future_state_unsigned_long_,
    #[offset(120)]
    #[byte_size(16)]
    f_: std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_,
    #[offset(136)]
    #[byte_size(1)]
    called_: std_atomic_bool_,
}
impl std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>(c"St25__cpp2rust_deferred_stateImSt21__cpp2rust_async_callImPFmmEJiEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_unsigned_long_>(offset_of_field!(std___cpp2rust_future_state_unsigned_long_, __base)).derived_ptr::<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>(offset_of_field!(std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_unsigned_long_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_unsigned_long_>(offset_of_field!(std___cpp2rust_future_state_unsigned_long_, __base)).derived_ptr::<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>(offset_of_field!(std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_unsigned_long_>(offset_of_field!(std___cpp2rust_future_state_unsigned_long_, __base)).derived_ptr::<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>(offset_of_field!(std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::is_deferred(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_future_state_unsigned_long_>(offset_of_field!(std___cpp2rust_future_state_unsigned_long_, __base)).derived_ptr::<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>(offset_of_field!(std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base))), ) },complete: |__this, |  { std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::complete(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_future_state_unsigned_long_>(offset_of_field!(std___cpp2rust_future_state_unsigned_long_, __base)).derived_ptr::<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>(offset_of_field!(std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base))), ) },}; pub  fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>>, )  -> bool { std___cpp2rust_future_base::is_deferred_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))), ) } pub  fn complete_virtual(this: LvalueRef<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>, ) { std___cpp2rust_future_base::complete_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))), ) } }
impl std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ {  fn delete_virtual(__p: Ptr< std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { pub  fn constructor_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_ >, ) { let f = f.as_pointer(); std___cpp2rust_future_state_unsigned_long_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::__VTABLE_0)); field!(this, f_).write(( *f.upgrade().deref()  ).clone() ); std_atomic_bool_::constructor_2(field_ptr!(this, called_), false ) ;
} pub fn is_deferred ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! (   { std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::load ( LvalueRef::bind(field_ptr!(field_ptr!(this , called_) , __base) ) , std_memory_order_memory_order_seq_cst , ) }   ) ;
} pub fn complete ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! (   { std___cpp2rust_atomic_scalar_bool__std___cpp2rust_atomic_object_bool__::exchange ( LvalueRef::bind(field_ptr!(field_ptr!(this , called_) , __base) ) , true , std_memory_order_memory_order_seq_cst , ) }   ) {   { __cpp2rust_set_result_56 ( LvalueRef ::bind ( field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(this , f_) ) , ) }   ;
  { std___cpp2rust_future_base::finish ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) }   ;
} } }
#[derive(TypeTraits, CppRecord)]
#[byte_size(144)]
pub struct std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__
{
    #[offset(0)]
    #[byte_size(120)]
    pub __base: std___cpp2rust_future_state_unsigned_long_,
    #[offset(120)]
    #[byte_size(16)]
    f_: std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_,
    #[offset(136)]
    #[byte_size(8)]
    thread_: std_thread,
}
impl std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {__type: TypeInfo::of::<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>(c"St22__cpp2rust_async_stateImSt21__cpp2rust_async_callImPFmmEJiEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_unsigned_long_>(offset_of_field!(std___cpp2rust_future_state_unsigned_long_, __base)).derived_ptr::<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>(offset_of_field!(std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_unsigned_long_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_unsigned_long_>(offset_of_field!(std___cpp2rust_future_state_unsigned_long_, __base)).derived_ptr::<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>(offset_of_field!(std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_future_state_unsigned_long_>(offset_of_field!(std___cpp2rust_future_state_unsigned_long_, __base)).derived_ptr::<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>(offset_of_field!(std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },is_deferred: |__this, |  { std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()), ) },complete: |__this, |  { std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()), ) },}; }
impl std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ {  fn delete_virtual(__p: Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { pub  fn constructor_1(this: Ptr<Self>, f: RvalueRef<std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_ >, ) { let f = f.as_pointer(); std___cpp2rust_future_state_unsigned_long_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::__VTABLE_0)); field!(this, f_).write(( *f.upgrade().deref()  ).clone() ); field!(this, thread_).write(<std_thread >::default() ); { temporary!(__tmp_26: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)> > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_27: Value<Ptr< std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_25: Value<std_thread > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_25, std_thread::constructor_2_3(__tmp_25.as_pointer(), RvalueRef::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(MemberFunctionPointer::new ( FnPtr::<fn(LvalueRef<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ >,)>::new(std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::run) ) ))) ), RvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new((this ).clone()))) )) ); assign!(*field_ptr!(this , thread_)  = RvalueRef(__tmp_25)) }   } ;
} fn run ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { __cpp2rust_set_result_56 ( LvalueRef ::bind ( field_ptr!(this , __base) ) , LvalueRef ::bind ( field_ptr!(this , f_) ) , ) }   ;
  { std___cpp2rust_future_base::finish ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , __base) ) , ) }   ;
} }
impl Destructible for std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::__VTABLE_0));   { std_thread::join ( LvalueRef::bind(field_ptr!(this , thread_) ) , ) }   ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, thread_)));
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
}  fn delete_object(this: Ptr<Self>) { Self::delete_virtual(this) } }
impl std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        _a0: TrueType,
        f: FnPtr<fn(u64) -> u64>,
        values: RvalueRef<i32>,
    ) {
        let values = values.as_pointer();
        let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
        field!(this, f_).write((f).clone());
        std_tuple_int_::constructor_3_1(field_ptr!(this, args_), RvalueRef::bind((values).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_ {
    #[offset(0)]
    #[byte_size(8)]
    f_: FnPtr<fn(u64) -> u64>,
    #[offset(8)]
    #[byte_size(4)]
    args_: std_tuple_int_,
}
impl std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_ {
    pub fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        return {
            std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_::call_3_0 ( LvalueRef::bind(this.clone()) , <std___cpp2rust_indices_0_ >::default() , )
        };
    }
    fn call_3_0(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices_0_) -> u64 {
        let this = this.as_pointer();
        return {
            __invoke_5(
                RvalueRef::bind(field_ptr!(this, f_)),
                RvalueRef::bind(
                    ({ get_19(LvalueRef::bind(field_ptr!(this, args_))) }).as_pointer(),
                ),
            )
        };
    }
}
pub fn async_57(
    __return: Ptr<std_future_unsigned_long_>,
    mut policy: std_launch,
    f: FnPtr<fn(u64) -> u64>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    let state: Value<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__> = Rc::new(
        RefCell::new(<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__>::default()),
    );
    let _dtor_state = DestroyGuard::new(&state);
    if ({ operator_bitand_53(policy, std_launch_async) }) == std_launch_async {
        match ::libcc2rs::catch::<()>(&["St12system_error"], || {
            object!(call, std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_::constructor_1_1(TrueType , (f ).clone() , RvalueRef::bind((args ).clone() )));
            {
                std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::reset_25_class_std___cpp2rust_async_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  as ZeroInitialization>::zero_init()); std___cpp2rust_async_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
            };
            {
                temporary!(__tmp_28: Value<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_future_unsigned_long_::constructor_2(
                    __return.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_28,
                        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
                            __tmp_28.as_pointer(),
                            RvalueRef::bind(state.as_pointer())
                        )
                    )),
                )
            };
            return ::libcc2rs::Flow::Return(());
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<std_system_error>>("St12system_error") {
                    let error: Ptr<std_system_error> = (__thrown).clone();
                    if {
                        temporary!(__tmp_29: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            let _a: Ptr<std_error_code> =
                                ({ std_system_error::code(LvalueRef::bind((error).clone())) })
                                    .const_cast();
                            temporary!(
                                __tmp_29,
                                std_error_condition::constructor_3_1(
                                    __tmp_29.as_pointer(),
                                    std_errc_resource_unavailable_try_again
                                )
                            );
                            operator_ne_37(
                                LvalueRef::bind(_a),
                                LvalueRef::bind(__tmp_29.as_pointer()),
                            )
                        }) || (({ operator_bitand_53(policy, std_launch_deferred) })
                            != std_launch_deferred)
                    } {
                        ::libcc2rs::rethrow();
                    }
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
    object!(call, std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int_::constructor_1_1(TrueType , (f ).clone() , RvalueRef::bind((args ).clone() )));
    {
        std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::reset_25_class_std___cpp2rust_deferred_state_unsigned_long__class_std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int____void ( LvalueRef::bind(state .as_pointer() ) , { let __p = Ptr::alloc(<std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__  as ZeroInitialization>::zero_init()); std___cpp2rust_deferred_state_unsigned_long__std___cpp2rust_async_call_unsigned_long__unsigned_long__ptr__unsigned_long___int__::constructor_1(__p.clone(), RvalueRef::bind(call .as_pointer() )) ;
__p } , )
    };
    {
        temporary!(__tmp_30: Value<std_shared_ptr_std___cpp2rust_future_state_unsigned_long__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_future_unsigned_long_::constructor_2(
            __return.clone(),
            ParameterObject::bind(temporary!(
                __tmp_30,
                std_shared_ptr_std___cpp2rust_future_state_unsigned_long__::constructor_11(
                    __tmp_30.as_pointer(),
                    RvalueRef::bind(state.as_pointer())
                )
            )),
        )
    };
    return;
}
pub fn async_58(
    __return: Ptr<std_future_unsigned_long_>,
    f: FnPtr<fn(u64) -> u64>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    {
        async_57(
            __return.clone(),
            { operator_bitor_54(std_launch_async, std_launch_deferred) },
            (f).clone(),
            RvalueRef::bind((args).clone()),
        )
    };
    return;
}
libcc2rs::shared_static!(
    static category_51: Value<std___cpp2rust_future_category> = {
        let __static: Value<std___cpp2rust_future_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_future_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_future_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_51.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn worker_59(mut i: usize) {
    if i == 7_usize {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"seven")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
}
pub fn twice_60(mut i: usize) -> usize {
    return (2_usize).wrapping_mul(i);
}
pub fn wait_for_61(f: LvalueRef<std_future_void_>) {
    let f = f.as_pointer();
    {
        std___cpp2rust_future_void_::wait(LvalueRef::bind(field_ptr!(f, __base)))
    };
}
pub fn cmp_62(mut a: AnyPtr, mut b: AnyPtr) -> i32 {
    return ({ a.reinterpret_cast::<usize>().read() } < { b.reinterpret_cast::<usize>().read() })
        as i32;
}
pub fn apply_63(mut f: FnPtr<fn(u64) -> u64>, mut x: usize) -> usize {
    return ({ f.call(x as u64) }) as usize;
}
pub fn fwd_64(f: FnPtr<fn(u64) -> u64>, mut x: usize) -> usize {
    return ({ f.call(x as u64) }) as usize;
}
pub fn deduced_65(mut f: FnPtr<fn(u64) -> u64>, mut a: u64) -> u64 {
    return { f.call(a) };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut p: FnPtr<fn(u64) -> u64> =
        (FnPtr::<fn(usize) -> usize>::new(twice_60)).cast::<fn(u64) -> u64>();
    let mut q: FnPtr<fn(usize) -> usize> = (p).cast::<fn(usize) -> usize>();
    q = FnPtr::<fn(usize) -> usize>::new(twice_60);
    p = (q).cast::<fn(u64) -> u64>();
    printf!(b"%zu %zu\n", { q.call(3_usize,) }, { p.call(4_u64,) });
    printf!(
        b"%zu %zu %zu\n",
        {
            apply_63(
                (FnPtr::<fn(usize) -> usize>::new(twice_60)).cast::<fn(u64) -> u64>(),
                5_usize,
            )
        },
        {
            fwd_64(
                (FnPtr::<fn(usize) -> usize>::new(twice_60)).cast::<fn(u64) -> u64>(),
                6_usize,
            )
        },
        {
            deduced_65(
                (FnPtr::<fn(usize) -> usize>::new(twice_60)).cast::<fn(u64) -> u64>(),
                7_usize as u64,
            )
        }
    );
    object!(
        fn_,
        std_function_unsigned_long__unsigned_long__::constructor_5_1(
            (FnPtr::<fn(usize) -> usize>::new(twice_60)).cast::<fn(u64) -> u64>()
        )
    );
    printf!(b"%lu\n", {
        std_function_unsigned_long__unsigned_long__::operator_call(
            LvalueRef::bind(fn_.as_pointer()),
            8_u64,
        )
    });
    object!(t, std_thread, |t| {
        temporary!(__tmp_31: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_thread::constructor_2_1(
            t.clone(),
            (FnPtr::<fn(usize)>::new(worker_59)).cast::<fn(u64)>(),
            RvalueRef::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(7_usize as u64)))),
        )
    });
    {
        std_thread::join(LvalueRef::bind(t.as_pointer()))
    };
    object!(mut ts, CxxVector<std_thread>, |ts| CxxVector::construct(
        ts,
        ()
    ));
    {
        temporary!(__tmp_33: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<std_thread > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut ts,
            (temporary!(
                __tmp_32,
                std_thread::constructor_2_1(
                    __tmp_32.as_pointer(),
                    (FnPtr::<fn(usize)>::new(worker_59)).cast::<fn(u64)>(),
                    RvalueRef::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(7_u64))))
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        std_thread::join(LvalueRef::bind((ts).back()))
    };
    object!(pr, std_promise_void_::constructor_1());
    object!(f, std_future_void_, |f| ({
        std___cpp2rust_promise_void_::get_future(
            LvalueRef::bind(field_ptr!(pr.as_pointer(), __base)),
            f.clone(),
        )
    }));
    object!(w, std_thread, |w| {
        temporary!(__tmp_34: Value<Ptr<std_future_void_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_thread::constructor_2_2(
            w.clone(),
            FnPtr::<fn(LvalueRef<std_future_void_>)>::new(wait_for_61),
            RvalueRef::bind(temporary!(
                __tmp_34 = Rc::new(RefCell::new({ ref_66(LvalueRef::bind(f.as_pointer()),) }))
            )),
        )
    });
    {
        std_promise_void_::set_value(LvalueRef::bind(pr.as_pointer()))
    };
    {
        std_thread::join(LvalueRef::bind(w.as_pointer()))
    };
    let b : Value<std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ > = Rc::new(RefCell::new(  { bind_26 ( (FnPtr::<fn(usize ,) -> usize >::new(twice_60) ).cast::<fn(u64 ,) -> u64 >() , LvalueRef ::bind ( _1_24.with(|v| v.as_pointer()) ) , ) }   )) ;
    {
        temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%zu\n", {
            temporary!(__tmp_35 = Rc::new(RefCell::new(9)));
            std___cpp2rust_bind_std___cpp2rust_deduced__unsigned_long__ptr__unsigned_long___std___cpp2rust_placeholder_1__ :: operator_call_2_int ( LvalueRef::bind(b .as_pointer() ) , RvalueRef ::bind ( __tmp_35.as_pointer() ) , )
        })
    };
    object!(mut v, CxxVector<u64>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1_u64, 2_u64, 3_u64,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_36: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<u64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<u64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_36 = Rc::new(RefCell::new((v).begin())));
                temporary!(__tmp_37 = Rc::new(RefCell::new((v).end())));
                temporary!(__tmp_38 = Rc::new(RefCell::new((v).begin())));
                transform_67(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_36.as_pointer()),
                    ParameterObject::bind(__tmp_37.as_pointer()),
                    ParameterObject::bind(__tmp_38.as_pointer()),
                    (FnPtr::<fn(usize) -> usize>::new(twice_60)).cast::<fn(u64) -> u64>(),
                )
            };
        }
    };
    printf!(b"%zu\n", (v).element(2_usize).read());
    {
        temporary!(__tmp_40: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<std_future_unsigned_long_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%zu\n", {
            std_future_unsigned_long_::get(LvalueRef::bind(temporary!(__tmp_39, {
                temporary!(__tmp_40 = Rc::new(RefCell::new(11)));
                async_58(
                    __tmp_39.as_pointer(),
                    (FnPtr::<fn(usize) -> usize>::new(twice_60)).cast::<fn(u64) -> u64>(),
                    RvalueRef::bind(__tmp_40.as_pointer()),
                )
            })))
        })
    };
    0
}
pub fn transform_67(
    __return: Ptr<RandomAccessIterator<u64>>,
    first: ParameterObject<RandomAccessIterator<u64>>,
    last: ParameterObject<RandomAccessIterator<u64>>,
    out: ParameterObject<RandomAccessIterator<u64>>,
    mut op: FnPtr<fn(u64) -> u64>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let __rhs = {
                op.call(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read(),
                )
            };
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(__rhs);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn make_exception_ptr_55(object: ParameterObject<std_future_error>) -> ExceptionPtr {
    let object = object.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                std_future_error::constructor_3(__p.clone(), LvalueRef::bind((object).clone()));
                __p
            },
            "std::future_error",
            [
                ("St12future_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            return libcc2rs::current_exception();
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub fn type_info_of_7(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_68> = (*first_69.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_68 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_69.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_69.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_69.with(Value::clone).borrow(), info));
}
pub fn ref_66(object: LvalueRef<std_future_void_>) -> Ptr<std_future_void_> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_68 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_68>,
}
libcc2rs::shared_static!(
    static first_69: Value<Ptr<Node_68>> = Rc::new(RefCell::new(Ptr::<Node_68>::null()));
);
pub fn allocator_allocate_70(
    self_: LvalueRef<CxxAllocator<u64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_71(
    self_: LvalueRef<CxxAllocator<std_thread>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_thread> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_thread> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_72(_a0: LvalueRef<Const<CxxAllocator<u64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u64>() as u64) as usize;
}
pub fn allocator_max_size_73(_a0: LvalueRef<Const<CxxAllocator<std_thread>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_74(
    _a0: LvalueRef<CxxAllocator<std_thread>>,
    mut object: Ptr<std_thread>,
    args: RvalueRef<std_thread>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_thread>();
        std_thread::constructor_4(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_75(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: Ptr<u64>,
    args: LvalueRef<Const<u64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_76(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: Ptr<u64>,
    args: RvalueRef<u64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_77(_a0: LvalueRef<CxxAllocator<u64>>, mut object: Ptr<u64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_78(_a0: LvalueRef<CxxAllocator<std_thread>>, mut object: Ptr<std_thread>) {
    let _a0 = _a0.as_pointer();
    {
        <std_thread as Destructible>::destroy(LvalueRef::bind((object).clone()))
    };
}
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_thread::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_std___cpp2rust_future_state_void__ {}
libcc2rs::foreign_struct!(std_is_array_std___cpp2rust_future_state_void__);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_std___cpp2rust_future_state_unsigned_long__ {}
libcc2rs::foreign_struct!(std_is_array_std___cpp2rust_future_state_unsigned_long__);
libcc2rs::foreign_struct!(__pthread_cond_s);
libcc2rs::foreign_struct!(__atomic_wide_counter);
libcc2rs::foreign_struct!(anon_0);
impl CopyAssignable for std_function_unsigned_long__unsigned_long__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_unsigned_long__unsigned_long__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_unsigned_long__unsigned_long__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_unsigned_long__unsigned_long__::move_assign is never defined")
    }
}
impl MoveAssignable for std_future_unsigned_long_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_future_unsigned_long_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std___cpp2rust_placeholder_1__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std___cpp2rust_placeholder_1__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_mutex_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_unsigned_long__std_default_delete_unsigned_long__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = _1_24.with(|_| ());
}
