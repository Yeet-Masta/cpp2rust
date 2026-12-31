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
impl std_function_void____ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(( { std_function_void____::make_17_class__lambda_at_lambdas_of_template_instances_cpp_9_18_ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) );
    }
}
impl std_function_void____ {
    pub fn constructor_5_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(( { std_function_void____::make_17_class__lambda_at_lambdas_of_template_instances_cpp_9_18__2 ( RvalueRef ::bind ( (f ).clone() ) , ) } ) );
    }
}
impl std_function_void____ {
    pub fn constructor_5_3(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(( { std_function_void____::make_17_class__lambda_at_lambdas_of_template_instances_cpp_9_18__3 ( RvalueRef ::bind ( (f ).clone() ) , ) } ) );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_void____ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_void_>,
}
impl std_function_void____ {
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_function_void____>) {
        let other = other.as_pointer();
        field!(this, callable_).write(other.with(|__s| __s.callable_.clone()));
        field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_void_>::null());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        ({
            std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind(
                this.with(|__s| __s.callable_.clone()),
            ))
        });
        return;
    }
    fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_9_18_(
        f: RvalueRef<FnPtr<fn()>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_9_18__2(
        f: RvalueRef<FnPtr<fn()>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_9_18__3(
        f: RvalueRef<FnPtr<fn()>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_void____ {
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
impl std_function_int____ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(( { std_function_int____::make_17_class__lambda_at_lambdas_of_template_instances_cpp_14_12_ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_int____ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int_>,
}
impl std_function_int____ {
    pub fn operator_call(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        return ({
            std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(
                this.with(|__s| __s.callable_.clone()),
            ))
        });
    }
    fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_14_12_(
        f: RvalueRef<FnPtr<fn() -> i32>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int____ {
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
impl std_function_double____ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn() -> f64>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(( { std_function_double____::make_17_class__lambda_at_lambdas_of_template_instances_cpp_14_12_ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_double____ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_double_>,
}
impl std_function_double____ {
    pub fn operator_call(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        return ({
            std___cpp2rust_callable_base_double_::call_virtual(LvalueRef::bind(
                this.with(|__s| __s.callable_.clone()),
            ))
        });
    }
    fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_14_12_(
        f: RvalueRef<FnPtr<fn() -> f64>>,
    ) -> Ptr<std___cpp2rust_callable_base_double_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_double____ {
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
impl std_function_int__int__ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(( { std_function_int__int__::make_17_class__lambda_at_lambdas_of_template_instances_cpp_18_10_ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) );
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
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        return ({
            std___cpp2rust_callable_base_int__int_::call_virtual(
                LvalueRef::bind(this.with(|__s| __s.callable_.clone())),
                args,
            )
        });
    }
    fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_18_10_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int__int__ {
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
impl std_function_double__double__ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(f64) -> f64>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(( { std_function_double__double__::make_17_class__lambda_at_lambdas_of_template_instances_cpp_18_10_ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_double__double__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_double__double_>,
}
impl std_function_double__double__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: f64) -> f64 {
        let this = this.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        return ({
            std___cpp2rust_callable_base_double__double_::call_virtual(
                LvalueRef::bind(this.with(|__s| __s.callable_.clone())),
                args,
            )
        });
    }
    fn make_17_class__lambda_at_lambdas_of_template_instances_cpp_18_10_(
        f: RvalueRef<FnPtr<fn(f64) -> f64>>,
    ) -> Ptr<std___cpp2rust_callable_base_double__double_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_double__double__ {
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
pub struct std___cpp2rust_callable_base_void_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__VTable>,
}
pub struct std___cpp2rust_callable_base_void__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_void_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_void_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_void_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_void_>),
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_>,
    pub type_:
        fn(LvalueRef<Const<std___cpp2rust_callable_base_void_>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void_>(
                c"St24__cpp2rust_callable_baseIvJEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_base_void_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_void_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_void_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_void_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_int_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_int_>) -> i32,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_>,
    pub type_:
        fn(LvalueRef<Const<std___cpp2rust_callable_base_int_>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int_>(
                c"St24__cpp2rust_callable_baseIiJEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_base_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_double__VTable>,
}
pub struct std___cpp2rust_callable_base_double__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_double_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_double_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_double_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_double_>) -> f64,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> Ptr<std___cpp2rust_callable_base_double_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_double_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__VTable =
        std___cpp2rust_callable_base_double__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_double_>(
                c"St24__cpp2rust_callable_baseIdJEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_double_>) -> f64 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> Ptr<std___cpp2rust_callable_base_double_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_double_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_base_double_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_double_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_double_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_double_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_double_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_double_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_double_::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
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
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() {
                    return Some(Box::new(__p.clone()));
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
impl Polymorphic for std___cpp2rust_callable_base_int__int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_base_int__int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_double__double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_double__double__VTable>,
}
pub struct std___cpp2rust_callable_base_double__double__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_double__double_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_double__double_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_double__double_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_double__double_>, f64) -> f64,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_double__double_>>,
    ) -> Ptr<std___cpp2rust_callable_base_double__double_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_double__double_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_double__double_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__double__VTable =
        std___cpp2rust_callable_base_double__double__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_double__double_>(
                c"St24__cpp2rust_callable_baseIdJdEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double__double_>()
                {
                    return Some(Box::new(__p.clone()));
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
        this: LvalueRef<std___cpp2rust_callable_base_double__double_>,
        __a0: f64,
    ) -> f64 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double__double_>>,
    ) -> Ptr<std___cpp2rust_callable_base_double__double_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double__double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_double__double_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable_base_double__double_>,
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
impl std___cpp2rust_callable_base_double__double_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_double__double_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double__double_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_double__double_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double__double_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_double__double_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_double__double_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_double__double_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_double__double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_double__double_::__VTABLE_0,
        ));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_void_,
    #[offset(8)]
    #[byte_size(4)]
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
            >(c"St19__cpp2rust_callableIZ3addIiEvT_EUlvE_vJEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>() { return Some(Box::new(__p.clone())); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base))), )
            },
            clone: |__this| {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
        >,
    ) {
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
            >,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_void_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>
    for std___cpp2rust_callable_base_void_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_void_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_, __base)))
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>,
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
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn()>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_void_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_void_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            ({ ({ ((*this.upgrade().deref()).f_).clone() }).call() });
            return;
        }
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_void_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"Z3addIiEvT_EUlvE_")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_void_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
            >(c"St19__cpp2rust_callableIZ3addIPKcEvT_EUlvE_vJEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2>() { return Some(Box::new(__p.clone())); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base))), )
            },
            clone: |__this| {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
        >,
    ) {
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
            >,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_void_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2>
    for std___cpp2rust_callable_base_void_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_void_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2, __base)))
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
        >,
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
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 {
    fn delete_virtual(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
        >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2 {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn()>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_void_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_void_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            ({ ({ ((*this.upgrade().deref()).f_).clone() }).call() });
            return;
        }
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_void_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"Z3addIPKcEvT_EUlvE_")) })
                .const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__2::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_void_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn()>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
            >(c"St19__cpp2rust_callableIZ3addIdEvT_EUlvE_vJEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3>() { return Some(Box::new(__p.clone())); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base))), )
            },
            clone: |__this| {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
        >,
    ) {
        std___cpp2rust_callable_base_void_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
            >,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_void_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_void_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3>
    for std___cpp2rust_callable_base_void_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_void_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3, __base)))
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
        >,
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
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 {
    fn delete_virtual(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
        >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3 {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn()>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_void_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_void_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            ({ ({ ((*this.upgrade().deref()).f_).clone() }).call() });
            return;
        }
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_void_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"Z3addIdEvT_EUlvE_")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_void_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_9_18___void__3::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn() -> i32>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
            >(c"St19__cpp2rust_callableIZN3BoxIiE3getEvEUlvE_iJEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>() { return Some(Box::new(__p.clone())); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base))), )
            },
            clone: |__this| {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
        >,
    ) -> i32 {
        std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
            >,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>
    for std___cpp2rust_callable_base_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_, __base)))
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>,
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
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn() -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        {
            return ({ ({ ((*this.upgrade().deref()).f_).clone() }).call() });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"ZN3BoxIiE3getEvEUlvE_")) })
                .const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_double_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn() -> f64>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__VTable = std___cpp2rust_callable_base_double__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>(c"St19__cpp2rust_callableIZN3BoxIdE3getEvEUlvE_dJEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, |  { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base))), ) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base))), ) },};
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_,
        >,
    ) -> f64 {
        std___cpp2rust_callable_base_double_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>>,
    ) -> Ptr<std___cpp2rust_callable_base_double_> {
        std___cpp2rust_callable_base_double_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_double_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_double_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_double_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>
    for std___cpp2rust_callable_base_double_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_double_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_, __base)))
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_,
        >,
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
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ {
    fn delete_virtual(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_,
        >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn() -> f64>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_double_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn() -> f64>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_double_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>) -> f64 {
        let this = this.as_pointer();
        {
            return ({ ({ ((*this.upgrade().deref()).f_).clone() }).call() });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_double_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"ZN3BoxIdE3getEvEUlvE_")) })
                .const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_double_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_double_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_14_12___double_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(4)]
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable = std___cpp2rust_callable_base_int__int__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>(c"St19__cpp2rust_callableIZ5adderIiEDaT_EUliE_iJiEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int__int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base))), ) },};
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int__int_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl
    Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>
    for std___cpp2rust_callable_base_int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int__int_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_, __base)))
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_,
        >,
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
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ {
    fn delete_virtual(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_,
        >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return ({ ({ ((*this.upgrade().deref()).f_).clone() }).call(args) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"Z5adderIiEDaT_EUliE_")) })
                .const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___int__int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_double__double_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn(f64) -> f64>,
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__double__VTable = std___cpp2rust_callable_base_double__double__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>(c"St19__cpp2rust_callableIZ5adderIdEDaT_EUldE_dJdEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double__double_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base))), ) },};
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>,
        __a0: f64,
    ) -> f64 {
        std___cpp2rust_callable_base_double__double_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>>,
    ) -> Ptr<std___cpp2rust_callable_base_double__double_> {
        std___cpp2rust_callable_base_double__double_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_double__double_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_double__double_>
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_
{
    fn upcast(
        __p: Ptr< std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ >,
    ) -> Ptr<std___cpp2rust_callable_base_double__double_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_> for std___cpp2rust_callable_base_double__double_ {  fn downcast(__p: Ptr< std___cpp2rust_callable_base_double__double_ > ) -> Ptr< std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_, __base))) } }
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr< std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ >,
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
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ {
    fn delete_virtual(
        __p: Ptr< std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(f64) -> f64>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_double__double_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(f64) -> f64>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_double__double_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>, mut args: f64) -> f64 {
        let this = this.as_pointer();
        {
            return ({ ({ ((*this.upgrade().deref()).f_).clone() }).call(args) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_callable_base_double__double_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"Z5adderIdEDaT_EUldE_")) })
                .const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_double__double_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_double__double_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_lambdas_of_template_instances_cpp_18_10___double__double_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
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
libcc2rs::shared_static!(
    pub static q_1: Value<CxxVector<std_function_void____>> = {
        let __static: Value<CxxVector<std_function_void____>> = Rc::new(RefCell::new({
            let __v: Value<CxxVector<std_function_void____>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CxxVector::construct((__v.as_pointer()), ());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                q_1.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn add_2(t: i32) {
    let t: Value<i32> = Rc::new(RefCell::new(t));
    CxxVector::emplace_back(
        (q_1.with(|v| v.as_pointer())).bind_lvalue(),
        (<RvalueRef<FnPtr<fn()>>>::bind(
            (Rc::new(RefCell::new(lambda!(
                {
                    let t: Value<i32> = Rc::new(RefCell::new((*t.borrow())));
                },
                || {
                    {
                        {
                            libcc2rs::cout()
                                .with_mut(|__v: &mut Stream| __v.put(({ (*t.borrow()) })));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                        }
                    };
                }
            ))))
            .as_pointer(),
        ),),
    );
}
pub fn add_3(t: Ptr<i8>) {
    let t: Value<Ptr<i8>> = Rc::new(RefCell::new(t));
    CxxVector::emplace_back(
        (q_1.with(|v| v.as_pointer())).bind_lvalue(),
        (<RvalueRef<FnPtr<fn()>>>::bind(
            (Rc::new(RefCell::new(lambda!(
                {
                    let t: Value<Ptr<i8>> = Rc::new(RefCell::new((*t.borrow()).clone()));
                },
                || {
                    {
                        {
                            let __bytes = (*t.borrow()).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                        }
                    };
                }
            ))))
            .as_pointer(),
        ),),
    );
}
pub fn add_4(t: f64) {
    let t: Value<f64> = Rc::new(RefCell::new(t));
    CxxVector::emplace_back(
        (q_1.with(|v| v.as_pointer())).bind_lvalue(),
        (<RvalueRef<FnPtr<fn()>>>::bind(
            (Rc::new(RefCell::new(lambda!(
                {
                    let t: Value<f64> = Rc::new(RefCell::new((*t.borrow())));
                },
                || {
                    {
                        {
                            libcc2rs::cout()
                                .with_mut(|__v: &mut Stream| __v.put(({ (*t.borrow()) })));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                        }
                    };
                }
            ))))
            .as_pointer(),
        ),),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Box_int_ {
    #[offset(0)]
    pub v: i32,
}
impl Box_int_ {
    pub fn get(this: LvalueRef<Self>, __return: Ptr<std_function_int____>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_0: Value<FnPtr<fn() -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_function_int____::constructor_5_1(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new(lambda!(
                        {
                            let this_: Value<Ptr<Box_int_>> = Rc::new(RefCell::new((this).clone()));
                        },
                        || -> i32 {
                            return (*this_.borrow()).with(|__s| __s.v);
                        }
                    )))
                )),
            )
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Box_double_ {
    #[offset(0)]
    pub v: f64,
}
impl Box_double_ {
    pub fn get(this: LvalueRef<Self>, __return: Ptr<std_function_double____>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_1: Value<FnPtr<fn() -> f64 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_function_double____::constructor_5_1(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_1 = Rc::new(RefCell::new(lambda!(
                        {
                            let this_: Value<Ptr<Box_double_>> =
                                Rc::new(RefCell::new((this).clone()));
                        },
                        || -> f64 {
                            return (*this_.borrow()).with(|__s| __s.v);
                        }
                    )))
                )),
            )
        };
        return;
    }
}
pub fn adder_5(a: i32) -> FnPtr<fn(i32) -> i32> {
    let a: Value<i32> = Rc::new(RefCell::new(a));
    return lambda!(
        {
            let a: Value<i32> = Rc::new(RefCell::new((*a.borrow())));
        },
        |mut b: i32| -> i32 {
            return ((*a.borrow()) + b);
        }
    );
}
pub fn adder_6(a: f64) -> FnPtr<fn(f64) -> f64> {
    let a: Value<f64> = Rc::new(RefCell::new(a));
    return lambda!(
        {
            let a: Value<f64> = Rc::new(RefCell::new((*a.borrow())));
        },
        |mut b: f64| -> f64 {
            return ((*a.borrow()) + b);
        }
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ add_2(1) });
    ({ add_3(Ptr::<i8>::from_string_literal(b"two")) });
    ({ add_4(3.5_f64) });
    {
        let __begin1: Value<RandomAccessIterator<std_function_void____>> =
            Rc::new(RefCell::new((*q_1.with(Value::clone).borrow()).begin()));
        let __end1: Value<RandomAccessIterator<std_function_void____>> =
            Rc::new(RefCell::new((*q_1.with(Value::clone).borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let f: Ptr<std_function_void____> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            std_function_void____::operator_call(LvalueRef::bind((f).clone()));
        }
    }
    let a: Value<Box_int_> = Rc::new(RefCell::new(Box_int_ { v: 4 }));
    let b: Value<Box_double_> = Rc::new(RefCell::new(Box_double_ { v: 5.5_f64 }));
    {
        temporary!(__tmp_4: Value<std_function_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<std_function_double____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_3 = {
                        ({
                            std_function_int____::operator_call(LvalueRef::bind(temporary!(
                                __tmp_4,
                                ({
                                    Box_int_::get(
                                        LvalueRef::bind(a.as_pointer()),
                                        __tmp_4.as_pointer(),
                                    )
                                })
                            )))
                        })
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_3)));
                    libcc2rs::cout()
                },
                {
                    ({
                        std_function_double____::operator_call(LvalueRef::bind(temporary!(
                            __tmp_6,
                            ({
                                Box_double_::get(
                                    LvalueRef::bind(b.as_pointer()),
                                    __tmp_6.as_pointer(),
                                )
                            })
                        )))
                    })
                },
            ) {
                (__tmp_2, mut __tmp_5) => {
                    __tmp_2.with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(x, (std_function_int__int__), |x| {
        temporary!(__tmp_7: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int__int__::constructor_5_1(
            x.clone(),
            RvalueRef::bind(temporary!(
                __tmp_7 = Rc::new(RefCell::new(({ adder_5(1,) })))
            )),
        )
    });
    object!(y, (std_function_double__double__), |y| {
        temporary!(__tmp_8: Value<FnPtr<fn(f64 ,) -> f64 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_double__double__::constructor_5_1(
            y.clone(),
            RvalueRef::bind(temporary!(
                __tmp_8 = Rc::new(RefCell::new(({ adder_6(1.5_f64,) })))
            )),
        )
    });
    {
        match (
            {
                let mut __tmp_10 = {
                    ({ std_function_int__int__::operator_call(LvalueRef::bind(x.as_pointer()), 2) })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_10)));
                libcc2rs::cout()
            },
            {
                ({
                    std_function_double__double__::operator_call(
                        LvalueRef::bind(y.as_pointer()),
                        2_f64,
                    )
                })
            },
        ) {
            (__tmp_9, mut __tmp_11) => {
                __tmp_9.with_mut(|__v: &mut Stream| __v.put((__tmp_11)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub fn type_info_of_0(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_7> = (*first_8.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_7 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_8.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_8.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_8.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_7 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_7>,
}
libcc2rs::shared_static!(
    static first_8: Value<Ptr<Node_7>> = Rc::new(RefCell::new(Ptr::<Node_7>::null()));
);
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<FnPtr<fn()>>,), OrphanRuleMarker>
    for std_function_void____
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<FnPtr<fn()>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            std_function_void____::constructor_5_1(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_function_void____ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_function_void____::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_function_double____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_double____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_double____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_double____::move_assign is never defined")
    }
}
impl CopyAssignable for std_function_double__double__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_double__double__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_double__double__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_double__double__::move_assign is never defined")
    }
}
impl CopyAssignable for std_function_int____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int____::move_assign is never defined")
    }
}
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
impl CopyAssignable for std_function_void____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_void____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_void____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_void____::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = q_1.with(|_| ());
}
