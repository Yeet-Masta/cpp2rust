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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_typeid {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_typeid {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_typeid>(c"St10bad_typeid"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_typeid>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_typeid::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_typeid>(offset_of_field!(std_bad_typeid, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_typeid>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_typeid {
    fn delete_virtual(__p: Ptr<std_bad_typeid>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_typeid {
    fn destroy_virtual(this: LvalueRef<std_bad_typeid>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_typeid {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_typeid");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_typeid>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_typeid>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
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
        __type: TypeInfo::of::<std_bad_function_call>(c"St17bad_function_call"),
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
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_function_call>(offset_of_field!(
                std_bad_function_call,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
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
impl std_bad_function_call {
    fn delete_virtual(__p: Ptr<std_bad_function_call>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_function_call {
    fn destroy_virtual(this: LvalueRef<std_bad_function_call>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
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
impl std_function_int__int__ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(  { std_function_int__int__::make_17_class__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10_ ( RvalueRef ::bind ( (f ).clone() ) , ) }   );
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
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_function_int__int__>>) {
        let other = other.const_cast();
        field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_int__int_>::null());
        if !((field!(other, callable_).cloned()).is_null()) {
            let __rhs = {
                std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
                    field!(other, callable_).cloned(),
                ))
            };
            field!(this, callable_).write(__rhs);
        }
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_function_int__int__>) {
        let other = other.as_pointer();
        field!(this, callable_).write(field!(other, callable_).cloned());
        field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_int__int_>::null());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            {
                throwing___throw_bad_function_call_0()
            };
        }
        return {
            std___cpp2rust_callable_base_int__int_::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                args,
            )
        };
    }
    fn make_17_class__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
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
impl std_function_void__std_function_int__int____ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        f: RvalueRef<FnPtr<fn(ParameterObject<std_function_int__int__>)>>,
    ) {
        let f = f.as_pointer();
        field!(this, callable_).write(  { std_function_void__std_function_int__int____::make_17_class__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10_ ( RvalueRef ::bind ( (f ).clone() ) , ) }   );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_void__std_function_int__int____ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_void__std_function_int__int___>,
}
impl std_function_void__std_function_int__int____ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        args: ParameterObject<std_function_int__int__>,
    ) {
        let args = args.as_pointer();
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            {
                throwing___throw_bad_function_call_0()
            };
        }
        ({
            std___cpp2rust_callable_base_void__std_function_int__int___::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                RvalueRef::bind((args).clone()),
            )
        });
        return;
    }
    fn make_17_class__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10_(
        f: RvalueRef<FnPtr<fn(ParameterObject<std_function_int__int__>)>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__std_function_int__int___> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_void__std_function_int__int____ {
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
impl std_function_Vec_2__double___std_function_int__int____ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        f: RvalueRef<FnPtr<fn(ParameterObject<std_function_int__int__>) -> Vec_2__double_>>,
    ) {
        let f = f.as_pointer();
        field!(this, callable_).write(  { std_function_Vec_2__double___std_function_int__int____::make_17_class__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7_ ( RvalueRef ::bind ( (f ).clone() ) , ) }   );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_Vec_2__double___std_function_int__int____ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
}
impl std_function_Vec_2__double___std_function_int__int____ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_function_Vec_2__double___std_function_int__int____>>,
    ) {
        let other = other.const_cast();
        field!(this, callable_).write(Ptr::<
            std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___,
        >::null());
        if !((field!(other, callable_).cloned()).is_null()) {
            let __rhs = {
                std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::clone_virtual(
                    LvalueRef::bind(field!(other, callable_).cloned()),
                )
            };
            field!(this, callable_).write(__rhs);
        }
    }
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        args: ParameterObject<std_function_int__int__>,
    ) -> Vec_2__double_ {
        let args = args.as_pointer();
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            {
                throwing___throw_bad_function_call_0()
            };
        }
        return {
            std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn make_17_class__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7_(
        f: RvalueRef<FnPtr<fn(ParameterObject<std_function_int__int__>) -> Vec_2__double_>>,
    ) -> Ptr<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_Vec_2__double___std_function_int__int____ {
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
pub struct std___cpp2rust_callable_base_void__std_function_int__int___ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__std_function_int__int____VTable>,
}
pub struct std___cpp2rust_callable_base_void__std_function_int__int____VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_void__std_function_int__int___>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_void__std_function_int__int___>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_void__std_function_int__int___>),
    pub call: fn(
        LvalueRef<std___cpp2rust_callable_base_void__std_function_int__int___>,
        RvalueRef<std_function_int__int__>,
    ),
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__std_function_int__int___>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__std_function_int__int___>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__std_function_int__int___>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void__std_function_int__int___ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__std_function_int__int____VTable =
        std___cpp2rust_callable_base_void__std_function_int__int____VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void__std_function_int__int___>(
                c"St24__cpp2rust_callable_baseIvJSt8functionIFiiEEEE",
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
        this: LvalueRef<std___cpp2rust_callable_base_void__std_function_int__int___>,
        __a0: RvalueRef<std_function_int__int__>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__std_function_int__int___>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__std_function_int__int___> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__std_function_int__int___>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_void__std_function_int__int___ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_void__std_function_int__int___>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__std_function_int__int___ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__std_function_int__int___>,
    ) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__std_function_int__int___ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__std_function_int__int___>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__std_function_int__int___::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__std_function_int__int___::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_void__std_function_int__int___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__std_function_int__int___::__VTABLE_0,
        ));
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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int____VTable>,
}
pub struct std___cpp2rust_callable_base_Vec_2__double___std_function_int__int____VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>),
    pub call: fn(
        LvalueRef<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
        RvalueRef<std_function_int__int__>,
    ) -> Vec_2__double_,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>>,
    )
        -> Ptr<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
    const __VTABLE_0: std___cpp2rust_callable_base_Vec_2__double___std_function_int__int____VTable =
        std___cpp2rust_callable_base_Vec_2__double___std_function_int__int____VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___,
            >(c"St24__cpp2rust_callable_baseI3VecILi2EdEJSt8functionIFiiEEEE"),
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
        this: LvalueRef<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
        __a0: RvalueRef<std_function_int__int__>,
    ) -> Vec_2__double_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
    ) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
    ) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::__VTABLE_0,
        ));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(24)]
pub struct std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_void__std_function_int__int___,
    #[offset(8)]
    #[byte_size(16)]
    f_: FnPtr<fn(ParameterObject<std_function_int__int__>)>,
}
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ { const __VTABLE_0: std___cpp2rust_callable_base_void__std_function_int__int____VTable = std___cpp2rust_callable_base_void__std_function_int__int____VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>(c"St19__cpp2rust_callableIZ4wrapIdESt8functionIFvS1_IFiiEEEES1_IF3VecILi2ET_ES3_EERS8_EUlS3_E_vJS3_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>, __a0: RvalueRef<std_function_int__int__ >,) { std___cpp2rust_callable_base_void__std_function_int__int___::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>>, )  -> Ptr< std___cpp2rust_callable_base_void__std_function_int__int___ > { std___cpp2rust_callable_base_void__std_function_int__int___::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void__std_function_int__int___::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(ParameterObject<std_function_int__int__ >,)> >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_void__std_function_int__int___::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
 } }); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(ParameterObject<std_function_int__int__ >,)> >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_void__std_function_int__int___::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
 } }); } pub fn call ( this: LvalueRef<Self> , args: RvalueRef<std_function_int__int__ >, ) { let this = this.as_pointer(); let args = args.as_pointer(); { { temporary!(__tmp_0: Value<std_function_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0, std_function_int__int__::constructor_4(__tmp_0.as_pointer(), RvalueRef::bind((args ).clone() )) ); ({ ((*this .upgrade().deref()) . f_ ).clone() }) .call ( ParameterObject::bind(__tmp_0.as_pointer()) , ) }   } ;
return ;
;
} } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_void__std_function_int__int___ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return LvalueRef ::bind ( (  { type_info_of_1 ( Ptr::<i8 >::from_string_literal(b"Z4wrapIdESt8functionIFvS0_IFiiEEEES0_IF3VecILi2ET_ES2_EERS7_EUlS2_E_" ) , ) }   ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_void__std_function_int__int___::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
 } }); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_void__std_function_int__int___::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_19_10___void__std_function_int__int___::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, f_)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<fn(ParameterObject<std_function_int__int__>) -> Vec_2__double_>,
}
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ { const __VTABLE_0: std___cpp2rust_callable_base_Vec_2__double___std_function_int__int____VTable = std___cpp2rust_callable_base_Vec_2__double___std_function_int__int____VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>(c"St19__cpp2rust_callableIZ4mainE3$_03VecILi2EdEJSt8functionIFiiEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>, __a0: RvalueRef<std_function_int__int__ >,)  -> Vec_2__double_ { std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>>, )  -> Ptr< std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ > { std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(ParameterObject<std_function_int__int__ >,) -> Vec_2__double_ > >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(ParameterObject<std_function_int__int__ >,) -> Vec_2__double_ > >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , args: RvalueRef<std_function_int__int__ >, ) -> Vec_2__double_ { let this = this.as_pointer(); let args = args.as_pointer(); { return { temporary!(__tmp_1: Value<std_function_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_1, std_function_int__int__::constructor_4(__tmp_1.as_pointer(), RvalueRef::bind((args ).clone() )) ); ({ ((*this .upgrade().deref()) . f_ ).clone() }) .call ( ParameterObject::bind(__tmp_1.as_pointer()) , ) }   } ;
} panic!("ub: non-void function does not return a value") } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.const_cast(); return LvalueRef ::bind ( (  { type_info_of_1 ( Ptr::<i8 >::from_string_literal(b"Z4mainE3$_0" ) , ) }   ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_Vec_2__double___std_function_int__int___::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_39_7___Vec_2__double___std_function_int__int___::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable = std___cpp2rust_callable_base_int__int__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_, __base))), ) },};
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ {
    fn delete_virtual(
        __p: Ptr< std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return { ({ ((*this.upgrade().deref()).f_).clone() }).call(args) };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_1(Ptr::<i8>::from_string_literal(b"Z4mainE3$_0")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_wrappers_of_functions_and_typeid_cpp_45_10___int__int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Vec_2__double_ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(2)]
    pub at: Box<[f64]>,
}
impl Vec_2__double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_index(this: LvalueRef<Self>, mut i: i32) -> LvalueRef<f64> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, at).offset((i) as isize));
    }
}
impl Default for Vec_2__double_ {
    fn default() -> Self {
        {
            Vec_2__double_ {
                at: (0..2).map(|_| 0_f64).collect::<Box<[f64]>>(),
            }
        }
    }
}
pub fn wrap_2(
    __return: Ptr<std_function_void__std_function_int__int____>,
    est: ParameterObject<std_function_Vec_2__double___std_function_int__int____>,
    out: LvalueRef<Vec_2__double_>,
) {
    let est = est.const_cast();
    let out = out.as_pointer();
    {
        temporary!(__tmp_2: Value<FnPtr<fn(ParameterObject<std_function_int__int__ >,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_void__std_function_int__int____::constructor_5_1(
            __return.clone(),
            RvalueRef::bind(temporary!(
                __tmp_2 = Rc::new(RefCell::new(lambda!(
                    {
                        #[copy_constructor(
                            std_function_Vec_2__double___std_function_int__int____::constructor_3
                        )]
                        let est: Value<
                            std_function_Vec_2__double___std_function_int__int____,
                        > = Rc::new(RefCell::new({
                            let __v: Value<std_function_Vec_2__double___std_function_int__int____> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_function_Vec_2__double___std_function_int__int____::constructor_3(
                                __v.as_pointer(),
                                LvalueRef::bind((est).clone()),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }));
                        let out: Ptr<Vec_2__double_> = (out).clone();
                    },
                    |m: ParameterObject<std_function_int__int__>| {
                        let m = m.as_pointer();
                        {
                            temporary!(__tmp_3: Value<std_function_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            let __rhs = {
                                let __object = est.as_pointer();
                                temporary!(
                                    __tmp_3,
                                    std_function_int__int__::constructor_3(
                                        __tmp_3.as_pointer(),
                                        LvalueRef::bind((m).clone())
                                    )
                                );
                                std_function_Vec_2__double___std_function_int__int____ :: operator_call ( LvalueRef::bind(__object) , ParameterObject::bind(__tmp_3.as_pointer()) , )
                            };
                            out.write(__rhs)
                        };
                    }
                )))
            )),
        )
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Poly {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Poly_VTable>,
}
pub struct Poly_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Poly>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Poly>),
    pub __destroy: fn(Ptr<Poly>),
}
impl Poly {
    const __VTABLE_0: Poly_VTable = Poly_VTable {
        __type: TypeInfo::of::<Poly>(c"4Poly"),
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
    };
}
impl Poly {
    fn delete_virtual(__p: Ptr<Poly>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Poly {
    fn destroy_virtual(this: LvalueRef<Poly>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Poly {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Poly::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Poly>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Poly::__VTABLE_0));
    }
}
impl Destructible for Poly {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Poly::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct PolyPtr {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<Poly>,
}
impl PolyPtr {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Poly> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, p).cloned());
    }
}
thread_local!(
    pub static last_3: Value<Ptr<std_type_info>> =
        Rc::new(RefCell::new(Ptr::<std_type_info>::null()));
);
pub fn evaluated_4() -> bool {
    let mut r: bool = false;
    let t: Ptr<std_type_info> =
        ({ type_info_of_1(Ptr::<i8>::from_string_literal(b"i")) }).const_cast();
    last_3.with(|rc| *rc.borrow_mut() = (t).clone());
    return r;
}
pub fn evaluated_5() -> bool {
    let mut r: bool = false;
    let t: Ptr<std_type_info> =
        ({ type_info_of_1(Ptr::<i8>::from_string_literal(b"5Plain")) }).const_cast();
    last_3.with(|rc| *rc.borrow_mut() = (t).clone());
    return r;
}
pub fn evaluated_6() -> bool {
    let mut r: bool = false;
    let t: Ptr<std_type_info> = ({
        type_info_of_1({
            let __p: Ptr<Poly> = {
                r = true;
                Ptr::<Poly>::null()
            };
            if __p.is_null() {
                Ptr::<i8>::null()
            } else {
                let __p = __p.clone();
                __p.with(|__s| __s.__vptr).get().__type.name()
            }
        })
    })
    .const_cast();
    last_3.with(|rc| *rc.borrow_mut() = (t).clone());
    return r;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Plain {}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<Vec_2__double_> = Rc::new(RefCell::new(<Vec_2__double_>::default()));
    {
        temporary!(__tmp_6: Value<FnPtr<fn(ParameterObject<std_function_int__int__ >,) -> Vec_2__double_ > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std_function_Vec_2__double___std_function_int__int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<std_function_void__std_function_int__int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std_function_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = temporary!(__tmp_4, {
                temporary!(
                    __tmp_5,
                    std_function_Vec_2__double___std_function_int__int____::constructor_5_1(
                        __tmp_5.as_pointer(),
                        RvalueRef::bind(temporary!(
                            __tmp_6 = Rc::new(RefCell::new(FnPtr::<
                                fn(ParameterObject<std_function_int__int__>) -> Vec_2__double_,
                            >::new(
                                |m: ParameterObject<std_function_int__int__>| -> Vec_2__double_ {
                                    {
                                        let m = m.as_pointer();
                                        let r: Value<Vec_2__double_> =
                                            Rc::new(RefCell::new(<Vec_2__double_>::default()));
                                        let __rhs = ({
                                            std_function_int__int__::operator_call(
                                                LvalueRef::bind((m).clone()),
                                                1,
                                            )
                                        })
                                            as f64;
                                        ({
                                            Vec_2__double_::operator_index(
                                                LvalueRef::bind(r.as_pointer()),
                                                0,
                                            )
                                        })
                                        .as_pointer()
                                        .write(__rhs);
                                        let __rhs = ({
                                            std_function_int__int__::operator_call(
                                                LvalueRef::bind((m).clone()),
                                                2,
                                            )
                                        })
                                            as f64;
                                        ({
                                            Vec_2__double_::operator_index(
                                                LvalueRef::bind(r.as_pointer()),
                                                1,
                                            )
                                        })
                                        .as_pointer()
                                        .write(__rhs);
                                        return (*r.borrow()).clone();
                                    }
                                }
                            )))
                        ))
                    )
                );
                wrap_2(
                    __tmp_4.as_pointer(),
                    ParameterObject::bind(__tmp_5.as_pointer()),
                    LvalueRef::bind(v.as_pointer()),
                )
            });
            temporary!(
                __tmp_7,
                std_function_int__int__::constructor_5_1(
                    __tmp_7.as_pointer(),
                    RvalueRef::bind(temporary!(
                        __tmp_8 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
                            |mut x: i32| -> i32 {
                                {
                                    return x * 3;
                                }
                            }
                        )))
                    ))
                )
            );
            std_function_void__std_function_int__int____::operator_call(
                LvalueRef::bind(__object),
                ParameterObject::bind(__tmp_7.as_pointer()),
            )
        }
    };
    printf!(
        b"%g %g\n",
        ({ Vec_2__double_::operator_index(LvalueRef::bind(v.as_pointer()), 0,) })
            .as_pointer()
            .read(),
        ({ Vec_2__double_::operator_index(LvalueRef::bind(v.as_pointer()), 1,) })
            .as_pointer()
            .read()
    );
    let p: Value<PolyPtr> = Rc::new(RefCell::new(PolyPtr {
        p: {
            let __p = Ptr::alloc(<Poly as ZeroInitialization>::zero_init());
            Poly::constructor_1(__p.clone());
            __p
        },
    }));
    let mut t: Ptr<std_type_info> = ({
        type_info_of_1({
            let __p: Ptr<Poly> =
                ({ PolyPtr::operator_deref(LvalueRef::bind(p.as_pointer())) }).as_pointer();
            if __p.is_null() {
                Ptr::<i8>::null()
            } else {
                let __p = __p.clone();
                __p.with(|__s| __s.__vptr).get().__type.name()
            }
        })
    })
    .const_cast();
    printf!(
        b"%d\n",
        ({
            std_type_info::operator_eq(
                LvalueRef::bind((t).clone()),
                LvalueRef::bind(
                    ({ type_info_of_1(Ptr::<i8>::from_string_literal(b"4Poly")) }).const_cast(),
                ),
            )
        }) as i32
    );
    {
        let __p = { (*p.borrow()).p.clone() };
        if !__p.is_null() {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    printf!(
        b"%d %d\n",
        ({ evaluated_4() }) as i32,
        ({ evaluated_5() }) as i32
    );
    match ::libcc2rs::catch::<()>(&["St10bad_typeid"], || {
        {
            evaluated_6()
        };
        printf!(b"no\n");
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_bad_typeid>>("St10bad_typeid") {
                printf!(b"bad typeid\n");
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
pub fn type_info_of_1(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        {
            throwing___throw_bad_typeid_9()
        };
    }
    {
        let mut node: Ptr<Node_7> = (*first_8.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_7 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_8.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_8.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_8.with(Value::clone).borrow(), info));
}
pub fn throwing___throw_bad_typeid_9() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_typeid as ZeroInitialization>::zero_init());
            std_bad_typeid::constructor_1(__p.clone());
            __p
        },
        "std::bad_typeid",
        [
            ("St10bad_typeid", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing___throw_bad_function_call_0() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_function_call as ZeroInitialization>::zero_init());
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
thread_local!(
    static first_8: Value<Ptr<Node_7>> = Rc::new(RefCell::new(Ptr::<Node_7>::null()));
);
impl CopyAssignable for std_function_Vec_2__double___std_function_int__int____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_function_Vec_2__double___std_function_int__int____::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_function_Vec_2__double___std_function_int__int____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_function_Vec_2__double___std_function_int__int____::move_assign is never defined"
        )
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
impl CopyAssignable for std_function_void__std_function_int__int____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_void__std_function_int__int____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_void__std_function_int__int____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_void__std_function_int__int____::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = last_3.with(|_| ());
}
