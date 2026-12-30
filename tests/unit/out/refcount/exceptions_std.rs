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
    pub what: fn(LvalueRef<Const<std_exception>>) -> Ptr<i8>,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>("std_exception"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        what: |__this| std_exception::what(LvalueRef::bind(__this.const_cast())),
    };
    pub fn what_virtual(this: LvalueRef<Const<std_exception>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_exception>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
#[byte_size(1)]
pub struct std_less_int_ {}
impl std_less_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } < { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_function_call {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_function_call {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_function_call>("std_bad_function_call"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_function_call>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        what: |__this| {
            std_bad_function_call::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_function_call>(offset_of_field!(
                    std_bad_function_call,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_function_call>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_bad_function_call {
    fn upcast(__p: Ptr<std_bad_function_call>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_function_call> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_function_call> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ))
        })
    }
}
impl Polymorphic for std_bad_function_call {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_function_call>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_bad_function_call {
    fn delete_virtual(__p: Ptr<std_bad_function_call>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_function_call {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"bad_function_call");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_function_call>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_function_call>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
}
impl std_function_void__int__ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32)>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(
            ({
                std_function_void__int__::make_14_class__lambda_at_exceptions_std_cpp_109_32_(
                    RvalueRef::bind((f).clone()),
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
pub struct std_function_void__int__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_void__int_>,
}
impl std_function_void__int__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) {
        let this = this.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            ({ throwing___throw_bad_function_call_0() });
        }
        ({
            std___cpp2rust_callable_base_void__int_::call_virtual(
                LvalueRef::bind(this.with(|__s| __s.callable_.clone())),
                args,
            )
        });
        return;
    }
    fn make_14_class__lambda_at_exceptions_std_cpp_109_32_(
        f: RvalueRef<FnPtr<fn(i32)>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ >::zero_init()); std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_void__int__ {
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
pub struct std___cpp2rust_callable_base_void__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__int__VTable>,
}
pub struct std___cpp2rust_callable_base_void__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_void__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_void__int_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_void__int_>, i32),
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__int_>,
}
impl std___cpp2rust_callable_base_void__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__int__VTable =
        std___cpp2rust_callable_base_void__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void__int_>(
                "std___cpp2rust_callable_base_void__int_",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__int_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_void__int_>, __a0: i32) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_void__int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_base_void__int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_void__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_void__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_void__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__int_::__VTABLE_0,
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
pub struct std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_void__int_,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<fn(i32)>,
}
impl std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__int__VTable =
        std___cpp2rust_callable_base_void__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_,
            >(
                "std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_"
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            call: |__this, __a0| {
                std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_, __base))), __a0,)
            },
            clone: |__this| {
                std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>,
        __a0: i32,
    ) {
        std___cpp2rust_callable_base_void__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_void__int_> {
        std___cpp2rust_callable_base_void__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_void__int_>
    for std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>,
    ) -> Ptr<std___cpp2rust_callable_base_void__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>
    for std___cpp2rust_callable_base_void__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_void__int_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_, __base)))
    }
}
impl Polymorphic for std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>,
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
impl std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i32)>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_void__int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32)>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_void__int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) {
        let this = this.as_pointer();
        {
            ({ ({ ((*this.upgrade().deref()).f_).clone() }).call(args) });
            return;
        }
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_void__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_ >::zero_init()); std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_void__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_void__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_exceptions_std_cpp_109_32___void__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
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
        __type: TypeInfo::of::<std_logic_error>("std_logic_error"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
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
impl Upcast<std_exception> for std_logic_error {
    fn upcast(__p: Ptr<std_logic_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_logic_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
        })
    }
}
impl Polymorphic for std_logic_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_logic_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_invalid_argument {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_invalid_argument {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_invalid_argument>("std_invalid_argument"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_invalid_argument>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(
                    std_invalid_argument,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_invalid_argument {
    fn upcast(__p: Ptr<std_invalid_argument>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_invalid_argument> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_invalid_argument> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_invalid_argument>(offset_of_field!(std_invalid_argument, __base))
        })
    }
}
impl Upcast<std_exception> for std_invalid_argument {
    fn upcast(__p: Ptr<std_invalid_argument>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_invalid_argument> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_invalid_argument> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_invalid_argument>(offset_of_field!(std_invalid_argument, __base))
        })
    }
}
impl Polymorphic for std_invalid_argument {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_invalid_argument>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_invalid_argument {
    fn delete_virtual(__p: Ptr<std_invalid_argument>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_invalid_argument {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_invalid_argument>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_invalid_argument>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_out_of_range {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>("std_out_of_range"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        what: |__this| {
            std_logic_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base)),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Upcast<std_exception> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_out_of_range> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Polymorphic for std_out_of_range {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_out_of_range>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_out_of_range {
    fn delete_virtual(__p: Ptr<std_out_of_range>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_logic_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_logic_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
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
        __type: TypeInfo::of::<std_runtime_error>("std_runtime_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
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
impl Upcast<std_exception> for std_runtime_error {
    fn upcast(__p: Ptr<std_runtime_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_runtime_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
        })
    }
}
impl Polymorphic for std_runtime_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_runtime_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_range_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
}
impl std_range_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_range_error>("std_range_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_range_error>(offset_of_field!(std_range_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_range_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_range_error>(offset_of_field!(std_range_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
}
impl Upcast<std_runtime_error> for std_range_error {
    fn upcast(__p: Ptr<std_range_error>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_range_error> for std_runtime_error {
    fn downcast(__p: Ptr<std_runtime_error>) -> Ptr<std_range_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_range_error>(offset_of_field!(std_range_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_range_error {
    fn upcast(__p: Ptr<std_range_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_range_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_range_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_range_error>(offset_of_field!(std_range_error, __base))
        })
    }
}
impl Polymorphic for std_range_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_range_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_range_error {
    fn delete_virtual(__p: Ptr<std_range_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_range_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_runtime_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_range_error::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_runtime_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_range_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_range_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_range_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_range_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_range_error::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_overflow_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
}
impl std_overflow_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_overflow_error>("std_overflow_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_overflow_error>(offset_of_field!(std_overflow_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_overflow_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_overflow_error>(offset_of_field!(std_overflow_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        what: |__this| {
            std_runtime_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base)),
            ))
        },
    };
}
impl Upcast<std_runtime_error> for std_overflow_error {
    fn upcast(__p: Ptr<std_overflow_error>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_overflow_error> for std_runtime_error {
    fn downcast(__p: Ptr<std_runtime_error>) -> Ptr<std_overflow_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_overflow_error>(offset_of_field!(std_overflow_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_overflow_error {
    fn upcast(__p: Ptr<std_overflow_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_overflow_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_overflow_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_overflow_error>(offset_of_field!(std_overflow_error, __base))
        })
    }
}
impl Polymorphic for std_overflow_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_overflow_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_overflow_error {
    fn delete_virtual(__p: Ptr<std_overflow_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_overflow_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        std_runtime_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((what).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_overflow_error::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_runtime_error::constructor_2(field_ptr!(this, __base), (what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_overflow_error::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_overflow_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_overflow_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_overflow_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_overflow_error::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct G {
    #[offset(0)]
    #[byte_size(8)]
    pub n: Ptr<i8>,
}
impl Destructible for G {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"~%s\n", this.with(|__s| __s.n.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct A {
    #[offset(0)]
    #[byte_size(8)]
    pub g: G,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, mut n: Ptr<i8>, mut t: bool) {
        field!(this, g).write(G { n: (n).clone() });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, g)));
            }
        });
        if t {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_logic_error>::zero_init());
                    std_logic_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"A"),
                    );
                    __p
                },
                "std::logic_error",
                [
                    ("St11logic_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Two {
    #[offset(0)]
    #[byte_size(8)]
    pub a: A,
    #[offset(8)]
    #[byte_size(8)]
    pub b: A,
}
impl Two {
    pub fn constructor_1(this: Ptr<Self>, mut t: bool) {
        match ::libcc2rs::catch::<()>(&["St11logic_error"], || {
            A::constructor_1(
                field_ptr!(this, a),
                Ptr::<i8>::from_string_literal(b"a"),
                false,
            );
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let this = this.clone();
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
                }
            });
            A::constructor_1(field_ptr!(this, b), Ptr::<i8>::from_string_literal(b"b"), t);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let this = this.clone();
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, b)));
                }
            });
            printf!(b"two\n");
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<std_logic_error>>("St11logic_error") {
                    let e: Ptr<std_logic_error> = (__thrown).clone();
                    printf!(
                        b"ctor caught %s\n",
                        ({ std_logic_error::what_virtual(LvalueRef::bind((e).clone()),) })
                    );
                    ::libcc2rs::rethrow();
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        }
    }
}
pub fn ftb_1(mut x: i32) -> i32 {
    match ::libcc2rs::catch::<i32>(&["i"], || {
        if (x != 0) {
            ::libcc2rs::throw(Ptr::alloc(x), "int", [("i", |__p| Box::new(__p))]);
        }
        return ::libcc2rs::Flow::Return(1);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => return __value,
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut e: i32 = (__thrown.read());
                printf!(b"ftb %d\n", e);
                return 2;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct MyError {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
    #[offset(40)]
    pub code: i32,
}
impl MyError {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<MyError>("MyError"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<MyError>(offset_of_field!(MyError, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<MyError>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<MyError>(offset_of_field!(MyError, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        what: |__this| {
            MyError::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                    .derived_ptr::<MyError>(offset_of_field!(MyError, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<MyError>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl Upcast<std_runtime_error> for MyError {
    fn upcast(__p: Ptr<MyError>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<MyError> for std_runtime_error {
    fn downcast(__p: Ptr<std_runtime_error>) -> Ptr<MyError> {
        (__p).map_non_null(|__p| __p.derived_ptr::<MyError>(offset_of_field!(MyError, __base)))
    }
}
impl Upcast<std_exception> for MyError {
    fn upcast(__p: Ptr<MyError>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<MyError> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<MyError> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<MyError>(offset_of_field!(MyError, __base))
        })
    }
}
impl Polymorphic for MyError {
    fn dynamic_cast<__D: 'static>(__p: Ptr<MyError>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl MyError {
    fn delete_virtual(__p: Ptr<MyError>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl MyError {
    pub fn constructor_1(this: Ptr<Self>, m: LvalueRef<Const<Vec<i8>>>, mut c: i32) {
        let m = m.const_cast();
        std_runtime_error::constructor_1(field_ptr!(this, __base), LvalueRef::bind((m).clone()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&MyError::__VTABLE_0));
        field!(this, code).write(c);
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"mine");
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<MyError>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&MyError::__VTABLE_0));
        field!(this, code).write(_a0.with(|__s| __s.code));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<MyError>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(&MyError::__VTABLE_0));
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Unc {}
impl Destructible for Unc {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        printf!(b"uncaught %d\n", libcc2rs::uncaught_exceptions());
    }
}
pub fn attempt_2(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St16invalid_argument", "St9exception"], || {
        ({ (*f.borrow()).call() });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_invalid_argument>>("St16invalid_argument")
            {
                let e: Ptr<std_invalid_argument> = (__thrown).clone();
                printf!(
                    b"ia %s\n",
                    ({ std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)),) })
                );
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(
                    b"ex %s\n",
                    ({ std_exception::what_virtual(LvalueRef::bind((e).clone()),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_3(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St16invalid_argument", "St9exception"], || {
        ({ (*f.borrow()).call() });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_invalid_argument>>("St16invalid_argument")
            {
                let e: Ptr<std_invalid_argument> = (__thrown).clone();
                printf!(
                    b"ia %s\n",
                    ({ std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)),) })
                );
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(
                    b"ex %s\n",
                    ({ std_exception::what_virtual(LvalueRef::bind((e).clone()),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn attempt_4(f: FnPtr<fn()>) {
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(f));
    match ::libcc2rs::catch::<()>(&["St16invalid_argument", "St9exception"], || {
        ({ (*f.borrow()).call() });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_invalid_argument>>("St16invalid_argument")
            {
                let e: Ptr<std_invalid_argument> = (__thrown).clone();
                printf!(
                    b"ia %s\n",
                    ({ std_logic_error::what_virtual(LvalueRef::bind(field_ptr!(e, __base)),) })
                );
            } else if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(
                    b"ex %s\n",
                    ({ std_exception::what_virtual(LvalueRef::bind((e).clone()),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Throwing {}
impl Throwing {
    pub fn operator_assign_1(this: LvalueRef<Self>, mut _a0: i32) -> LvalueRef<Throwing> {
        let this = this.as_pointer();
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_out_of_range>::zero_init());
                std_out_of_range::constructor_2(
                    __p.clone(),
                    Ptr::<i8>::from_string_literal(b"assign"),
                );
                __p
            },
            "std::out_of_range",
            [
                ("St12out_of_range", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
        panic!("ub: non-void function does not return a value")
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        object!(t, Two::constructor_1(true));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                printf!(
                    b"main caught %s\n",
                    ({ std_exception::what_virtual(LvalueRef::bind((e).clone()),) })
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        object!(t, Two::constructor_1(false));
    }
    printf!(b"%d %d\n", ({ ftb_1(0,) }), ({ ftb_1(3,) }));
    match ::libcc2rs::catch::<()>(&["St13runtime_error"], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<MyError>::zero_init());
                {
                    temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    MyError::constructor_1(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_0 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"m")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        3,
                    )
                };
                __p
            },
            "MyError",
            [
                ("7MyError", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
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
            if let Some(__thrown) = __caught.get::<Ptr<std_runtime_error>>("St13runtime_error") {
                let e: Ptr<std_runtime_error> = (__thrown).clone();
                printf!(
                    b"%s %s\n",
                    ({ std_runtime_error::what_virtual(LvalueRef::bind((e).clone()),) }),
                    ({ std_runtime_error::what(LvalueRef::bind((e).clone()),) })
                );
                let mut m: Ptr<MyError> = {
                    let __p = (e).clone();
                    if __p.is_null() {
                        Ptr::<MyError>::null()
                    } else {
                        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__cast;
                        __f(__p.clone(), ::std::any::TypeId::of::<MyError>())
                            .map_or(Ptr::<MyError>::null(), |__r| *__r.downcast().unwrap())
                    }
                };
                printf!(
                    b"%d\n",
                    if !(m).is_null() {
                        m.with(|__s| __s.code)
                    } else {
                        -1_i32
                    }
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["..."], || {
        let u: Value<Unc> = Rc::new(RefCell::new(<Unc>::default()));
        let _dtor_u = DestroyGuard::new(&u);
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            printf!(b"now %d\n", libcc2rs::uncaught_exceptions());
        }
        _ => unreachable!(),
    };
    ({
        attempt_2(FnPtr::<fn()>::new(|| {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_invalid_argument>::zero_init());
                    std_invalid_argument::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"bad"),
                    );
                    __p
                },
                "std::invalid_argument",
                [
                    ("St16invalid_argument", |__p| Box::new(__p)),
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
        }))
    });
    ({
        attempt_3(FnPtr::<fn()>::new(|| {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_overflow_error>::zero_init());
                    std_overflow_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"over"),
                    );
                    __p
                },
                "std::overflow_error",
                [
                    ("St14overflow_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                    ("St9exception", |__p| {
                        Box::new(
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                ],
            );
        }))
    });
    ({
        attempt_4(FnPtr::<fn()>::new(|| {
            let t: Value<Throwing> = Rc::new(RefCell::new(<Throwing>::default()));
            Throwing::operator_assign_1(LvalueRef::bind(t.as_pointer()), 3);
        }))
    });
    let p: Value<ExceptionPtr> = Rc::new(RefCell::new(ExceptionPtr::default()));
    let _dtor_p = DestroyGuard::new(&p);
    {
        temporary!(__tmp_1: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (((*p.borrow())
                == (*temporary!(__tmp_1 = Rc::new(RefCell::new(ExceptionPtr::default())))
                    .upgrade()
                    .deref())) as i32)
        )
    };
    match ::libcc2rs::catch::<()>(&["..."], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_range_error>::zero_init());
                std_range_error::constructor_2(__p.clone(), Ptr::<i8>::from_string_literal(b"rng"));
                __p
            },
            "std::range_error",
            [
                ("St11range_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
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
            (*p.borrow_mut()) = libcc2rs::current_exception();
        }
        _ => unreachable!(),
    };
    if !(*p.borrow()).is_null() {
        match ::libcc2rs::catch::<()>(&["St9exception"], || {
            libcc2rs::rethrow_exception(({ (*p.borrow()).clone() }));
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                    let e: Ptr<std_exception> = (__thrown).clone();
                    printf!(
                        b"again %s\n",
                        ({ std_exception::what_virtual(LvalueRef::bind((e).clone()),) })
                    );
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
    let q: Value<ExceptionPtr> = Rc::new(RefCell::new(({ make_exception_ptr_5(5) })));
    let _dtor_q = DestroyGuard::new(&q);
    match ::libcc2rs::catch::<()>(&["i"], || {
        libcc2rs::rethrow_exception(({ (*q.borrow()).clone() }));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = (__thrown.read());
                printf!(b"int %d\n", i);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(f, (std_function_void__int__), |f| {
        temporary!(__tmp_2: Value<FnPtr<fn(i32 ,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_void__int__::constructor_5_1(
            f.clone(),
            RvalueRef::bind(temporary!(
                __tmp_2 = Rc::new(RefCell::new(FnPtr::<fn(i32)>::new(|mut x: i32| {
                    {
                        if (x > 1) {
                            ::libcc2rs::throw(
                                Ptr::alloc(
                                    (x).format_into(&mut std::fmt::NumBuffer::new())
                                        .bytes()
                                        .map(|__b| __b as i8)
                                        .chain([0])
                                        .collect::<Vec<_>>(),
                                ),
                                "string",
                                [(
                                    "NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
                                    |__p| Box::new(__p),
                                )],
                            );
                        }
                    }
                })))
            )),
        )
    });
    match ::libcc2rs::catch::<()>(
        &["NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE"],
        || {
            std_function_void__int__::operator_call(LvalueRef::bind(f.as_pointer()), 1);
            std_function_void__int__::operator_call(LvalueRef::bind(f.as_pointer()), 2);
            ::libcc2rs::Flow::Next
        },
    ) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<Vec<i8>>>("NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE")
            {
                let s: Ptr<Vec<i8>> = (__thrown).clone();
                printf!(b"s=%s\n", (s.decay()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["c"], || {
        let u: Value<UniquePtr<G>> = Rc::new(RefCell::new({
            temporary!(__tmp_3: Value<G > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            UniquePtr::<G>::make((<RvalueRef<G>>::bind(temporary!(
                __tmp_3 = Rc::new(RefCell::new(G {
                    n: Ptr::<i8>::from_string_literal(b"uniq"),
                }))
            )),))
        }));
        let _dtor_u = DestroyGuard::new(&u);
        object!(mut v, (CxxVector<G>), |v| CxxVector::construct((v), ()));
        {
            temporary!(__tmp_4: Value<G > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(
                (&mut v),
                (temporary!(
                    __tmp_4 = Rc::new(RefCell::new(G {
                        n: Ptr::<i8>::from_string_literal(b"vec"),
                    }))
                ))
                .bind_rvalue(),
            )
        };
        let s: Value<SharedPtr<G>> = Rc::new(RefCell::new(
            SharedPtr::<G>::new(
                (Ptr::alloc(G {
                    n: Ptr::<i8>::from_string_literal(b"sh"),
                })),
            )
            .cast::<G>(),
        ));
        let _dtor_s = DestroyGuard::new(&s);
        ::libcc2rs::throw(
            Ptr::alloc(('x' as i8)),
            "char",
            [("c", |__p| Box::new(__p))],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i8>>("c") {
                let mut c: i8 = (__thrown.read());
                printf!(b"%c\n", (c as i32));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    let mut n: i32 = 0;
    match ::libcc2rs::catch::<()>(&["i"], || {
        let moved: Value<Vec<i8>> = Rc::new(RefCell::new((*s.borrow_mut()).take_chars()));
        let _dtor_moved = DestroyGuard::new(&moved);
        n = 4;
        ::libcc2rs::throw(Ptr::alloc(n), "int", [("i", |__p| Box::new(__p))]);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut e: i32 = (__thrown.read());
                printf!(b"%zu %d\n", ((*s.borrow()).len() - 1), (e + n));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let lam: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
        |mut x: i32| -> i32 {
            {
                match ::libcc2rs::catch::<i32>(&["i"], || {
                    if (x != 0) {
                        ::libcc2rs::throw(Ptr::alloc(x), "int", [("i", |__p| Box::new(__p))]);
                    }
                    return ::libcc2rs::Flow::Return(10);
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Ok(::libcc2rs::Flow::Return(__value)) => return __value,
                    Err(__caught) => {
                        if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                            let mut e: i32 = (__thrown.read());
                            return e;
                        } else {
                            unreachable!()
                        }
                    }
                    _ => unreachable!(),
                };
                panic!("ub: non-void function does not return a value")
            }
        },
    )));
    printf!(
        b"%d %d\n",
        { ({ (*lam.borrow()).call(0,) }) },
        ({ (*lam.borrow()).call(4,) })
    );
    let mut __do_while = true;
    'loop_: while __do_while || (true) {
        __do_while = false;
        match ::libcc2rs::catch::<()>(&["..."], || {
            return ::libcc2rs::Flow::Break;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Break) => break,
            Err(__caught) => {}
            _ => unreachable!(),
        };
    }
    object!(m, (Map<i32, (Value<i32>, Value<i32>)>), |m| {
        temporary!(__tmp_6: Value<Box<[ (Value<i32>, Value<i32>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_5: Value<CxxInitializerList<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_6 = Rc::new(RefCell::new(Box::<[_]>::from([(
                            Rc::new(RefCell::new((1))),
                            Rc::new(RefCell::new((2)))
                        ),])))
                    )
                    .decay()),
                    1
                )))
            );
            temporary!(__tmp_7 = Rc::new(RefCell::new(<std_less_int_>::default())));
            temporary!(__tmp_8 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            map_construct_6(
                m.clone(),
                ParameterObject::bind(__tmp_5.as_pointer()),
                LvalueRef::bind(__tmp_7.as_pointer()),
                LvalueRef::bind(__tmp_8.as_pointer()),
            )
        })
    });
    let mut total: i32 = 0;
    {
        let __begin1: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(Map::begin((m.as_pointer()))));
        let __end1: Value<BidirectionalIterator<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(Map::end((m.as_pointer()))));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let __decomp_7: Ptr<(Value<i32>, Value<i32>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            let k: Ptr<i32> = ({
                (*__decomp_7.upgrade().deref())
                    .get_value::<0>()
                    .as_pointer()
            });
            let v: Ptr<i32> = ({
                (*__decomp_7.upgrade().deref())
                    .get_value::<1>()
                    .as_pointer()
            });
            match ::libcc2rs::catch::<()>(&["..."], || {
                total += (k.read());
                if ((k.read()) == 1) {
                    return ::libcc2rs::Flow::Continue;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Ok(::libcc2rs::Flow::Continue) => continue 'loop_,
                Err(__caught) => {}
                _ => unreachable!(),
            };
            total += 100;
        }
    }
    printf!(b"%d\n", total);
    0
}
pub fn make_exception_ptr_5(mut object: i32) -> ExceptionPtr {
    match ::libcc2rs::catch::<()>(&["..."], || {
        ::libcc2rs::throw(Ptr::alloc(object), "int", [("i", |__p| Box::new(__p))]);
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
pub fn throwing___throw_bad_function_call_0() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_function_call>::zero_init());
            std_bad_function_call::constructor_1(__p.clone());
            __p
        },
        "std::bad_function_call",
        [
            ("St17bad_function_call", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn map_construct_6(
    __return: Ptr<Map<i32, (Value<i32>, Value<i32>)>>,
    list: ParameterObject<CxxInitializerList<(Value<i32>, Value<i32>)>>,
    _a1: LvalueRef<Const<std_less_int_>>,
    _a2: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let list = list.as_pointer();
    let _a1 = _a1.const_cast();
    let _a2 = _a2.const_cast();
    let map: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_map = DestroyGuard::new(&map);
    {
        let __begin0: Value<Ptr<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(({ (*list.upgrade().deref()).begin() })));
        let __end0: Value<Ptr<(Value<i32>, Value<i32>)>> =
            Rc::new(RefCell::new(({ (*list.upgrade().deref()).end() })));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let value: Ptr<(Value<i32>, Value<i32>)> = (*__begin0.borrow()).clone();
            {
                let __v: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    map_insert_8(
                        __v.as_pointer(),
                        LvalueRef::bind(map.as_pointer()),
                        LvalueRef::bind((value).clone()),
                    )
                });
            };
        }
    }
    __return.write(std::mem::take((&mut (*map.borrow_mut()))));
    return;
}
pub fn map_insert_8(
    __return: Ptr<(
        Value<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
        Value<bool>,
    )>,
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i32>)>>,
    value: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) {
    let self_ = self_.as_pointer();
    let value = value.const_cast();
    __return.write({
        let __entry = map_emplace_constructed::<
            (Value<i32>, Value<i32>),
            CxxAllocator<(Value<i32>, Value<i32>)>,
            _,
            _,
        >((
            Rc::new(RefCell::new(({ (*(*value.upgrade().deref()).0.borrow()) }))),
            Rc::new(RefCell::new(({ (*(*value.upgrade().deref()).1.borrow()) }))),
        ));
        let (__it, __inserted) = Map::emplace(
            ((self_).clone()).bind_lvalue().as_pointer(),
            &__entry.0.as_pointer().into(),
            || __entry,
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    });
    return;
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(RvalueRef<Self>,), OrphanRuleMarker> for G {
    fn construct_from(p: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            (__p.clone()).write((*args.upgrade().deref()).clone());
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for G {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl CopyAssignable for std_function_void__int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_void__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_void__int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_void__int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
