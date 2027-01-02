extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __invoke_0(f: LvalueRef<Fn_>) -> i32 {
    let f = f.as_pointer();
    {
        return { Fn_::operator_call_2(LvalueRef::bind((f).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_1(f: LvalueRef<Const<Fn_>>) -> i32 {
    let f = f.const_cast();
    {
        return { Fn_::operator_call_1(LvalueRef::bind((f).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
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
impl std_function_int____ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<Ptr<Fn_>>) {
        let f = f.as_pointer();
        field!(this, callable_).write({
            std_function_int____::make_17_class_std_reference_wrapper_struct_Fn_(RvalueRef::bind(
                (f).clone(),
            ))
        });
    }
}
impl std_function_int____ {
    pub fn constructor_5_2(this: Ptr<Self>, f: RvalueRef<Ptr<Fn_>>) {
        let f = f.as_pointer();
        field!(this, callable_).write({
            std_function_int____::make_17_class_std_reference_wrapper_const_struct_Fn_(
                RvalueRef::bind((f).clone()),
            )
        });
    }
}
impl std_function_int____ {
    pub fn constructor_5_3(this: Ptr<Self>, f: LvalueRef<ThrowOnCopy_2>) {
        let f = f.as_pointer();
        field!(this, callable_).write({
            std_function_int____::make_17_struct_ThrowOnCopy_ref(LvalueRef::bind((f).clone()))
        });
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
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_function_int____>>) {
        let other = other.const_cast();
        field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_int_>::null());
        if !((field!(other, callable_).cloned()).is_null()) {
            let __rhs = {
                std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
                    field!(other, callable_).cloned(),
                ))
            };
            field!(this, callable_).write(__rhs);
        }
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_function_int____>) {
        let other = other.as_pointer();
        field!(this, callable_).write(field!(other, callable_).cloned());
        field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_int_>::null());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            {
                throwing___throw_bad_function_call_3()
            };
        }
        return {
            std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(
                field!(this, callable_).cloned(),
            ))
        };
    }
    pub fn target_15_class_std_reference_wrapper_struct_Fn_(
        this: LvalueRef<Self>,
    ) -> Ptr<Ptr<Fn_>> {
        let this = this.as_pointer();
        {
            {
                let mut found: Ptr<std___cpp2rust_callable_std_reference_wrapper_Fn___int_> = {
                    let __p = field!(this, callable_).cloned();
                    if __p.is_null() {
                        Ptr::<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>::null()
                    } else {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__cast;
                        __f(
                            __p.clone(),
                            ::std::any::TypeId::of::<
                                std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                            >(),
                        )
                        .map_or(
                            Ptr::<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>::null(),
                            |__r| *__r.downcast().unwrap(),
                        )
                    }
                };
                if !(found).is_null() {
                    return {
                        std___cpp2rust_callable_std_reference_wrapper_Fn___int_::object(
                            LvalueRef::bind(found),
                        )
                    };
                }
            }
        }
        return Ptr::<Ptr<Fn_>>::null();
    }
    pub fn target_15_class_std_reference_wrapper_const_struct_Fn_(
        this: LvalueRef<Self>,
    ) -> Ptr<Ptr<Fn_>> {
        let this = this.as_pointer();
        {
            {
                let mut found: Ptr<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_> = {
                    let __p = field!(this, callable_).cloned();
                    if __p.is_null() {
                        Ptr::<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>::null()
                    } else {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__cast;
                        __f(__p.clone(), ::std::any::TypeId::of::<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>()).map_or(Ptr::<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>::null(), |__r| *__r.downcast().unwrap())
                    }
                };
                if !(found).is_null() {
                    return {
                        std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::object(
                            LvalueRef::bind(found),
                        )
                    };
                }
            }
        }
        return Ptr::<Ptr<Fn_>>::null();
    }
    fn make_17_struct_ThrowOnCopy_ref(
        f: LvalueRef<ThrowOnCopy_2>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        let f = f.as_pointer();
        {}
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_ThrowOnCopy__int_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_callable_ThrowOnCopy__int_::constructor_1(
                __p.clone(),
                LvalueRef::bind((f).clone()),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    fn make_17_class_std_reference_wrapper_struct_Fn_(
        f: RvalueRef<Ptr<Fn_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std_reference_wrapper_Fn___int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std_reference_wrapper_Fn___int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    fn make_17_class_std_reference_wrapper_const_struct_Fn_(
        f: RvalueRef<Ptr<Fn_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int____ {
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
impl CopyAssignable for std_function_int____ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_function_int____>>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            let mut callable: Ptr<std___cpp2rust_callable_base_int_> =
                if (field!(other, callable_).cloned()).is_null() {
                    Ptr::<std___cpp2rust_callable_base_int_>::null()
                } else {
                    {
                        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
                            field!(other, callable_).cloned(),
                        ))
                    }
                };
            {
                let __p = field!(this, callable_).cloned();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, callable_).write((callable).clone());
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_function_int____ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_function_int____>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                let __p = field!(this, callable_).cloned();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, callable_).write(field!(other, callable_).cloned());
            field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_int_>::null());
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_function_int____ {
    fn default() -> Self {
        {
            std_function_int____ {
                callable_: Ptr::<std___cpp2rust_callable_base_int_>::null(),
            }
        }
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_callable_ThrowOnCopy__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int_,
    #[offset(8)]
    #[byte_size(1)]
    f_: ThrowOnCopy_2,
}
impl std___cpp2rust_callable_ThrowOnCopy__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable = std___cpp2rust_callable_base_int__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_ThrowOnCopy__int_>(c"St19__cpp2rust_callableIZ6copiesISt7variantIJiSt8functionIFivEEEEEiRT_E11ThrowOnCopyiJEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable_ThrowOnCopy__int_>(offset_of_field!(std___cpp2rust_callable_ThrowOnCopy__int_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_ThrowOnCopy__int_>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable_ThrowOnCopy__int_>(offset_of_field!(std___cpp2rust_callable_ThrowOnCopy__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable_ThrowOnCopy__int_>(offset_of_field!(std___cpp2rust_callable_ThrowOnCopy__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, |  { std___cpp2rust_callable_ThrowOnCopy__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_ThrowOnCopy__int_>(offset_of_field!(std___cpp2rust_callable_ThrowOnCopy__int_, __base))), ) },clone: |__this, |  { std___cpp2rust_callable_ThrowOnCopy__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_ThrowOnCopy__int_>(offset_of_field!(std___cpp2rust_callable_ThrowOnCopy__int_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable_ThrowOnCopy__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_ThrowOnCopy__int_>(offset_of_field!(std___cpp2rust_callable_ThrowOnCopy__int_, __base))), ) },};
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_ThrowOnCopy__int_>) -> i32 {
        std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_ThrowOnCopy__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_ThrowOnCopy__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable_ThrowOnCopy__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_ThrowOnCopy__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_ThrowOnCopy__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_ThrowOnCopy__int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_ThrowOnCopy__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<ThrowOnCopy_2>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_ThrowOnCopy__int_::__VTABLE_0,
        ));
        ThrowOnCopy_2::constructor_2(field_ptr!(this, f_), LvalueRef::bind((f).clone()));
    }
    pub fn call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        {
            return { ThrowOnCopy_2::operator_call(LvalueRef::bind(field_ptr!(this, f_))) };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int_> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(
                <std___cpp2rust_callable_ThrowOnCopy__int_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_callable_ThrowOnCopy__int_::constructor_1(
                __p.clone(),
                LvalueRef::bind(field_ptr!(this, f_)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                type_info_of_4(Ptr::<i8>::from_string_literal(
                    b"Z6copiesISt7variantIJiSt8functionIFivEEEEEiRT_E11ThrowOnCopy",
                ))
            })
            .const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_ThrowOnCopy__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int_::constructor_2(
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
            &std___cpp2rust_callable_ThrowOnCopy__int_::__VTABLE_0,
        ));
        ThrowOnCopy_2::constructor_2(field_ptr!(this, f_), LvalueRef::bind(field_ptr!(_a0, f_)));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_ThrowOnCopy__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int_::constructor_2(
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
            &std___cpp2rust_callable_ThrowOnCopy__int_::__VTABLE_0,
        ));
        ThrowOnCopy_2::constructor_2(field_ptr!(this, f_), LvalueRef::bind(field_ptr!(_a0, f_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_callable_std_reference_wrapper_Fn___int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int_,
    #[offset(8)]
    #[byte_size(8)]
    f_: Ptr<Fn_>,
}
impl std___cpp2rust_callable_std_reference_wrapper_Fn___int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>(
                c"St19__cpp2rust_callableISt17reference_wrapperI2FnEiJEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                            __base
                        ),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| {
                std___cpp2rust_callable_std_reference_wrapper_Fn___int_::call(LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>(
                            offset_of_field!(
                                std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                                __base
                            ),
                        ),
                ))
            },
            clone: |__this| {
                std___cpp2rust_callable_std_reference_wrapper_Fn___int_::clone(LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>(
                            offset_of_field!(
                                std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                                __base
                            ),
                        ),
                ))
            },
            type_: |__this| {
                std___cpp2rust_callable_std_reference_wrapper_Fn___int_::type_(LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>(
                            offset_of_field!(
                                std___cpp2rust_callable_std_reference_wrapper_Fn___int_,
                                __base
                            ),
                        ),
                ))
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>,
    ) -> i32 {
        std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_Fn___int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_Fn___int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_Fn___int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<Ptr<Fn_>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_reference_wrapper_Fn___int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<Ptr<Fn_>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_reference_wrapper_Fn___int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).clone());
    }
    pub fn call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        {
            return ({ reference_wrapper_operator_Call_5(LvalueRef::bind(field_ptr!(this, f_))) })
                as i32;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std_reference_wrapper_Fn___int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std_reference_wrapper_Fn___int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                type_info_of_4(Ptr::<i8>::from_string_literal(
                    b"St17reference_wrapperI2FnE",
                ))
            })
            .const_cast(),
        );
    }
    pub fn object(this: LvalueRef<Self>) -> Ptr<Ptr<Fn_>> {
        let this = this.as_pointer();
        return field_ptr!(this, f_);
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int_::constructor_2(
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
            &std___cpp2rust_callable_std_reference_wrapper_Fn___int_::__VTABLE_0,
        ));
        field!(this, f_).write(field!(_a0, f_).cloned());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_std_reference_wrapper_Fn___int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int_::constructor_2(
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
            &std___cpp2rust_callable_std_reference_wrapper_Fn___int_::__VTABLE_0,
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
pub struct std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int_,
    #[offset(8)]
    #[byte_size(8)]
    f_: Ptr<Fn_>,
}
impl std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>(
                c"St19__cpp2rust_callableISt17reference_wrapperIK2FnEiJEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
                            __base
                        ),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this| {
                std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_, __base))), )
            },
            clone: |__this| {
                std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>(offset_of_field!(std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>,
    ) -> i32 {
        std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<Ptr<Fn_>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<Ptr<Fn_>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).clone());
    }
    pub fn call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        {
            return ({ reference_wrapper_operator_Call_6(LvalueRef::bind(field_ptr!(this, f_))) })
                as i32;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                type_info_of_4(Ptr::<i8>::from_string_literal(
                    b"St17reference_wrapperIK2FnE",
                ))
            })
            .const_cast(),
        );
    }
    pub fn object(this: LvalueRef<Self>) -> Ptr<Ptr<Fn_>> {
        let this = this.as_pointer();
        return field_ptr!(this, f_);
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int_::constructor_2(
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
            &std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::__VTABLE_0,
        ));
        field!(this, f_).write(field!(_a0, f_).cloned());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int_::constructor_2(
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
            &std___cpp2rust_callable_std_reference_wrapper_const_Fn___int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_2_ {}
thread_local!(
    pub static in_place_index_7: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static in_place_index_8: Value<std_in_place_index_t_1_> =
        Rc::new(RefCell::new(<std_in_place_index_t_1_>::default()));
);
thread_local!(
    pub static in_place_index_9: Value<std_in_place_index_t_2_> =
        Rc::new(RefCell::new(<std_in_place_index_t_2_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_12(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_int_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<i32>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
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
}
impl Destructible for std_shared_ptr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_int_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_0: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_0,
                        std_shared_ptr_int_::constructor_10(
                            __tmp_0.as_pointer(),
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
impl MoveAssignable for std_shared_ptr_int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_int_>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_1: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_1,
                        std_shared_ptr_int_::constructor_12(
                            __tmp_1.as_pointer(),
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
impl Default for std_shared_ptr_int_ {
    fn default() -> Self {
        {
            std_shared_ptr_int_ {
                pointer_: Ptr::<i32>::null(),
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
pub fn __cpp2rust_construct_10(object: LvalueRef<NoCopy>) {
    let object = object.as_pointer();
    {
        construct_at_11((object).clone())
    };
}
pub fn __cpp2rust_construct_12(object: LvalueRef<NoCopy>, args: RvalueRef<NoCopy>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_13((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_14(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_15((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_16(object: LvalueRef<NonTrivial>, args: RvalueRef<NonTrivial>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_17((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_18(
    object: LvalueRef<std_shared_ptr_int_>,
    args: RvalueRef<std_shared_ptr_int_>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_19((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_20(
    object: LvalueRef<std_function_int____>,
    args: RvalueRef<std_function_int____>,
) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_21((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_22(object: LvalueRef<NonTrivial>, args: LvalueRef<Const<NonTrivial>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        construct_at_23((object).clone(), LvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_24(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        construct_at_25((object).clone(), LvalueRef::bind((args).clone()))
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
thread_local!(
    static trivial__27: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_optional_NoCopy_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_cpp2rust_optional_storage_NoCopy__true_,
}
impl std_optional_NoCopy_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_NoCopy__true_::constructor_1(field_ptr!(this, __base));
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
        }
    }
    pub fn operator_arrow_23(this: LvalueRef<Self>) -> Ptr<NoCopy> {
        let this = this.as_pointer();
        return (anon_26::value_(field_ptr!(field_ptr!(this, __base), anon_26))).clone();
    }
    pub fn emplace_18(this: LvalueRef<Self>) -> LvalueRef<NoCopy> {
        let this = this.as_pointer();
        {
            std_optional_NoCopy_::reset(LvalueRef::bind(this.clone()))
        };
        {
            std_optional_NoCopy_::construct_36(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind(
            (anon_26::value_(field_ptr!(field_ptr!(this, __base), anon_26))).clone(),
        );
    }
    fn construct_36(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_construct_10(LvalueRef::bind(
                (anon_26::value_(field_ptr!(field_ptr!(this, __base), anon_26))).clone(),
            ))
        };
        field!(field!(this, __base), has_value_).write(true);
    }
    fn construct_36_struct_NoCopy(this: LvalueRef<Self>, args: RvalueRef<NoCopy>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_12(
                LvalueRef::bind(
                    (anon_26::value_(field_ptr!(field_ptr!(this, __base), anon_26))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
impl MoveAssignable for std_optional_NoCopy_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_optional_NoCopy_>,
    ) -> LvalueRef<std_optional_NoCopy_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if !({ (*other.upgrade().deref()).__base.has_value_ }) {
            {
                std_optional_NoCopy_::reset(LvalueRef::bind(this.clone()))
            };
        } else if field!(field!(this, __base), has_value_).read() {
            assign!(
                *anon_26::value_(field_ptr!(field_ptr!(this, __base), anon_26)) = RvalueRef(
                    *anon_26::value_(field_ptr!(field_ptr!(other, __base), anon_26))
                )
            );
        } else {
            {
                std_optional_NoCopy_::construct_36_struct_NoCopy(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(
                        (anon_26::value_(field_ptr!(field_ptr!(other, __base), anon_26))).clone(),
                    ),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable_false_ {}
impl std_cpp2rust_optional_unusable_false_ {}
thread_local!(
    pub static cpp2rust_is_trivial_optional_28: Value<bool> = Rc::new(RefCell::new(
        (false) && (true) && (true) && (true) && (true),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_26 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_26 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<NoCopy> {
        this.reinterpret_cast()
    }
}
impl Default for anon_26 {
    fn default() -> Self {
        <anon_26 as ZeroInitialization>::zero_init()
    }
}
impl anon_26 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<anon_26>) {
        let _a0 = _a0.as_pointer();
        this.write(<anon_26 as ZeroInitialization>::zero_init());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_cpp2rust_optional_storage_NoCopy__true_ {
    #[offset(0)]
    #[byte_size(4)]
    pub anon_26: anon_26,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_NoCopy__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_26).write({
            let __u: Value<anon_26> =
                Rc::new(RefCell::new(<anon_26 as ZeroInitialization>::zero_init()));
            anon_26::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std_cpp2rust_optional_storage_NoCopy__true_>,
    ) {
        let _a0 = _a0.as_pointer();
        anon_26::constructor_3(
            field_ptr!(this, anon_26),
            RvalueRef::bind(field_ptr!(_a0, anon_26)),
        );
        field!(this, has_value_).write({ (*_a0.upgrade().deref()).has_value_ });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_variant_access {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_variant_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_variant_access>(c"St18bad_variant_access"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_variant_access>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_variant_access::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                    std_bad_variant_access,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_variant_access>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_variant_access {
    fn delete_virtual(__p: Ptr<std_bad_variant_access>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_variant_access {
    fn destroy_virtual(this: LvalueRef<std_bad_variant_access>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_variant_access {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::get: wrong index for variant");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_variant_access>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_variant_access>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
}
thread_local!(
    pub static variant_npos_34: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_NonTrivial__int_ {
    pub fn construct(this: Ptr<Self>) {
        std___cpp2rust_variant_storage_false__NonTrivial__int_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_7.with(|rc| *rc.borrow()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static __trivial_35: Value<bool> = Rc::new(RefCell::new((false) && (true)));
);
thread_local!(
    static __copies_38: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_41: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_44: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_47: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_variant_NonTrivial__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_variant_storage_false__NonTrivial__int_,
}
impl std_variant_NonTrivial__int_ {
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_variant_NonTrivial__int_>>) {
        let other = other.const_cast();
        std___cpp2rust_variant_storage_false__NonTrivial__int_::constructor_1(field_ptr!(
            this, __base
        ));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        {
            std_variant_NonTrivial__int_::__copy_20_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_variant_NonTrivial__int_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        std___cpp2rust_variant_storage_false__NonTrivial__int_::constructor_1(field_ptr!(
            this, __base
        ));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        {
            std_variant_NonTrivial__int_::__move_21_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_NonTrivial__int_::valueless_by_exception(LvalueRef::bind(this.clone()))
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
    pub fn operator_assign_11_int_0_1_0(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_variant_NonTrivial__int_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
            let __rhs = value.read();
            ({
                __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer()
            .write(__rhs);
        } else {
            {
                std_variant_NonTrivial__int_::emplace_12_1_int_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_11_struct_NonTrivial_0_0_0(
        this: LvalueRef<Self>,
        value: RvalueRef<NonTrivial>,
    ) -> LvalueRef<std_variant_NonTrivial__int_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
            assign!(
                *({
                    __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer() = value
            );
        } else {
            {
                std_variant_NonTrivial__int_::emplace_12_0_struct_NonTrivial_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_12_1_int_0(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            };
            {
                std_variant_NonTrivial__int_::__construct_19_1_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_0_struct_NonTrivial_0(
        this: LvalueRef<Self>,
        args: RvalueRef<NonTrivial>,
    ) -> LvalueRef<NonTrivial> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            };
            {
                std_variant_NonTrivial__int_::__construct_19_0_struct_NonTrivial(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_1_const_int_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            {
                std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            };
            {
                std_variant_NonTrivial__int_::__construct_19_1_const_int_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_0_const_struct_NonTrivial_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<NonTrivial>>,
    ) -> LvalueRef<NonTrivial> {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            {
                std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            };
            {
                std_variant_NonTrivial__int_::__construct_19_0_const_struct_NonTrivial_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    fn __construct_19_1_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {}
        ({
            __cpp2rust_construct_14(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        });
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_0_struct_NonTrivial(this: LvalueRef<Self>, args: RvalueRef<NonTrivial>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {}
        ({
            __cpp2rust_construct_16(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        });
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __construct_19_0_const_struct_NonTrivial_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<NonTrivial>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {}
        ({
            __cpp2rust_construct_22(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        });
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __construct_19_1_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {}
        ({
            __cpp2rust_construct_24(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        });
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __copy_20_0(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_NonTrivial__int_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 0_u64 {
                {
                    std_variant_NonTrivial__int_::__construct_19_0_const_struct_NonTrivial_ref(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(
                            ({
                                __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .const_cast(),
                        ),
                    )
                };
            } else {
                {
                    std_variant_NonTrivial__int_::__copy_20_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_20_1(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_NonTrivial__int_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 1_u64 {
                {
                    std_variant_NonTrivial__int_::__construct_19_1_const_int_ref(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(
                            ({
                                __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .const_cast(),
                        ),
                    )
                };
            } else {
                {
                    std_variant_NonTrivial__int_::__copy_20_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_20_2(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_NonTrivial__int_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __move_21_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_NonTrivial__int_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 0_u64 {
                {
                    std_variant_NonTrivial__int_::__construct_19_0_struct_NonTrivial(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind(
                            ({
                                __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .as_pointer(),
                        ),
                    )
                };
            } else {
                {
                    std_variant_NonTrivial__int_::__move_21_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_NonTrivial__int_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 1_u64 {
                {
                    std_variant_NonTrivial__int_::__construct_19_1_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind(
                            ({
                                __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .as_pointer(),
                        ),
                    )
                };
            } else {
                {
                    std_variant_NonTrivial__int_::__move_21_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_NonTrivial__int_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __emplace_copy_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 0_u64 {
                {
                    std_variant_NonTrivial__int_::__emplace_copy_22_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_variant_NonTrivial__int_::emplace_12_0_const_struct_NonTrivial_ref_0(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(
                            ({
                                __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .const_cast(),
                        ),
                    )
                };
            }
        }
    }
    fn __emplace_copy_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 1_u64 {
                {
                    std_variant_NonTrivial__int_::__emplace_copy_22_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_variant_NonTrivial__int_::emplace_12_1_const_int_ref_0(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(
                            ({
                                __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .const_cast(),
                        ),
                    )
                };
            }
        }
    }
    fn __emplace_copy_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            {
                std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            };
        }
    }
    fn __assign_23_0(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_NonTrivial__int_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
                {
                    let _arg0: Ptr<NonTrivial> = ({
                        __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .const_cast();
                    assign!(
                        *({
                            __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(
                                field_ptr!(this, __base),
                                __all
                            )))
                        })
                        .as_pointer() = *_arg0
                    )
                };
            } else {
                {
                    std_variant_NonTrivial__int_::__assign_23_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_23_1(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_NonTrivial__int_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
                let __rhs = ({
                    __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .const_cast()
                .read();
                ({
                    __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_NonTrivial__int_::__assign_23_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_23_2(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_NonTrivial__int_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __assign_moved_24_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_NonTrivial__int_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
                {
                    let _arg0: Ptr<NonTrivial> = ({
                        __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer();
                    assign!(
                        *({
                            __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(
                                field_ptr!(this, __base),
                                __all
                            )))
                        })
                        .as_pointer() = *_arg0
                    )
                };
            } else {
                {
                    std_variant_NonTrivial__int_::__assign_moved_24_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_moved_24_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_NonTrivial__int_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
                let __rhs = ({
                    __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .as_pointer()
                .read();
                ({
                    __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_NonTrivial__int_::__assign_moved_24_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_moved_24_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_NonTrivial__int_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
}
impl CopyAssignable for std_variant_NonTrivial__int_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_NonTrivial__int_>>,
    ) -> LvalueRef<std_variant_NonTrivial__int_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if { field!(field!(this, __base), __index).read() as i32 } == {
            ({ (*other.upgrade().deref()).__base.__index } as i32)
        } {
            {
                std_variant_NonTrivial__int_::__assign_23_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                std_variant_NonTrivial__int_::__emplace_copy_22_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_variant_NonTrivial__int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_NonTrivial__int_>,
    ) -> LvalueRef<std_variant_NonTrivial__int_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if { field!(field!(this, __base), __index).read() as i32 } == {
            ({ (*other.upgrade().deref()).__base.__index } as i32)
        } {
            {
                std_variant_NonTrivial__int_::__assign_moved_24_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            };
            {
                std_variant_NonTrivial__int_::__move_21_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_variant_int__Counted__std_shared_ptr_int__ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_7.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static __trivial_54: Value<bool> = Rc::new(RefCell::new((true) && ((false) && (false))));
);
thread_local!(
    static __copies_57: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __moves_60: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __copy_assigns_63: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
thread_local!(
    static __move_assigns_66: Value<bool> =
        Rc::new(RefCell::new((true) && ((true) && ((true) && (true)))));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_variant_int__Counted__std_shared_ptr_int__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__,
}
impl std_variant_int__Counted__std_shared_ptr_int__ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn emplace_12_2_struct_Throws_0(
        this: LvalueRef<Self>,
        args: RvalueRef<Throws_69>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            object!(value, std_shared_ptr_int_, |value| ({
                Throws_69::to_std_shared_ptr_int_(LvalueRef::bind((args).clone()), value.clone())
            }));
            {
                std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
            {
                std_variant_int__Counted__std_shared_ptr_int__::__construct_19_2_class_std_shared_ptr_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( value .as_pointer() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_70(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_14_class_std_shared_ptr_int__struct_Throws_0(
        this: LvalueRef<Self>,
        args: RvalueRef<Throws_69>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return LvalueRef::bind(
            ({
                std_variant_int__Counted__std_shared_ptr_int__::emplace_12_2_struct_Throws_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    fn __construct_19_2_class_std_shared_ptr_int_(
        this: LvalueRef<Self>,
        args: RvalueRef<std_shared_ptr_int_>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {}
        ({
            __cpp2rust_construct_18(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_70(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        });
        field!(field!(this, __base), __index).write(2_u64 as u8);
    }
}
impl std_variant_int__std_function_int_____ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        std___cpp2rust_variant_storage_false__int__std_function_int_____::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_7.with(|rc| *rc.borrow()),
            RvalueRef::bind((value).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
thread_local!(
    static __trivial_71: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
thread_local!(
    static __copies_73: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __moves_75: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static __copy_assigns_77: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
thread_local!(
    static __move_assigns_79: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_variant_int__std_function_int_____ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_variant_storage_false__int__std_function_int_____,
}
impl std_variant_int__std_function_int_____ {
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), __index).read() as i32)
            == (((18446744073709551615 as usize) as u8) as i32);
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if {
            std_variant_int__std_function_int_____::valueless_by_exception(LvalueRef::bind(
                this.clone(),
            ))
        } {
            18446744073709551615 as usize
        } else {
            field!(field!(this, __base), __index).read() as usize
        };
    }
    pub fn emplace_12_1_struct_ThrowOnCopy_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<ThrowOnCopy_2>,
    ) -> LvalueRef<std_function_int____> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            object!(
                value,
                std_function_int____::constructor_5_3(LvalueRef::bind((args).clone()))
            );
            {
                std___cpp2rust_variant_storage_false__int__std_function_int_____::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
            {
                std_variant_int__std_function_int_____::__construct_19_1_class_std_function_int__void__ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( value .as_pointer() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_81(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    fn __construct_19_1_class_std_function_int__void__(
        this: LvalueRef<Self>,
        args: RvalueRef<std_function_int____>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {}
        ({
            __cpp2rust_construct_20(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_81(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        });
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
}
pub fn __cpp2rust_index_among_82() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_83() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_83() -> usize {
    {
        return (1_usize).wrapping_add(({ __cpp2rust_index_among_84() }) as usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_84() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static __cpp2rust_moves_into_variant_85: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_87: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_88: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_moves_into_variant_90: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __cpp2rust_is_made_first_92: Value<bool> = Rc::new(RefCell::new(
        (true)
            || ((((true) && (::std::mem::size_of::<i32>() <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_96: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (4usize <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_100: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (16usize <= 256_usize)) || (true))
                && (true)
                && (((true) && (true)) && (((true) && (true)) && ((true) && (true))))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_made_first_104: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (8usize <= 256_usize)) || (true))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_37: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_36: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (true) && (true) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_56: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_55: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (true) && (true) && (false),
    ));
);
thread_local!(
    pub static __cpp2rust_is_trivial_alternative_72: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_) {
        this.write({
            let __u: Value<std___cpp2rust_union_false__NonTrivial__int_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_false__NonTrivial__int_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_false__NonTrivial__int_::first(__u.as_pointer())
                .write(<NonTrivial>::default());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub fn construct_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<NonTrivial>,
    ) {
        let args = args.as_pointer();
        this.write({
            let __u: Value<std___cpp2rust_union_false__NonTrivial__int_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_false__NonTrivial__int_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_false__NonTrivial__int_::first(__u.as_pointer())
                .write((*args.upgrade().deref()).clone());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub fn construct_3(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_0_,
        args: LvalueRef<Const<NonTrivial>>,
    ) {
        let args = args.const_cast();
        this.write({
            let __u: Value<std___cpp2rust_union_false__NonTrivial__int_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_false__NonTrivial__int_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_false__NonTrivial__int_::first(__u.as_pointer())
                .write((*args.upgrade().deref()).clone());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub fn construct_4(this: Ptr<Self>, mut _a0: std_in_place_index_t_1_, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        this.write(
            <std___cpp2rust_union_false__NonTrivial__int_ as ZeroInitialization>::zero_init(),
        );
        std___cpp2rust_union_false__int_::construct_1(
            std___cpp2rust_union_false__NonTrivial__int_::rest(this.clone()),
            in_place_index_7.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub fn construct_5(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_1_,
        args: LvalueRef<Const<i32>>,
    ) {
        let args = args.const_cast();
        this.write(
            <std___cpp2rust_union_false__NonTrivial__int_ as ZeroInitialization>::zero_init(),
        );
        std___cpp2rust_union_false__int_::construct_2(
            std___cpp2rust_union_false__NonTrivial__int_::rest(this.clone()),
            in_place_index_7.with(|rc| *rc.borrow()),
            LvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Clone, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct std___cpp2rust_union_false__NonTrivial__int_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(4)]
    pub first: NonTrivial,
    #[object]
    #[offset(0)]
    #[byte_size(4)]
    pub rest: std___cpp2rust_union_false__int_,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<NonTrivial> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__int_> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__NonTrivial__int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write({
            let __u: Value<std___cpp2rust_union_false__NonTrivial__int_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_false__NonTrivial__int_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_false__NonTrivial__int_::none(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl Destructible for std___cpp2rust_union_false__NonTrivial__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl std___cpp2rust_union_false__int_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        this.write({
            let __u: Value<std___cpp2rust_union_false__int_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_false__int_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_false__int_::first(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl std___cpp2rust_union_false__int_ {
    pub fn construct_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_0_,
        args: LvalueRef<Const<i32>>,
    ) {
        let args = args.const_cast();
        this.write({
            let __u: Value<std___cpp2rust_union_false__int_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_false__int_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_false__int_::first(__u.as_pointer()).write(args.read());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[derive(Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct std___cpp2rust_union_false__int_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_false__int_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_false__int_ {}
impl Destructible for std___cpp2rust_union_false__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_false_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_false_ {}
impl std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        this.write({ let __u: Value<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__> = Rc::new(RefCell::new(<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__::first(__u.as_pointer()).write(  args.read()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ {
    pub fn construct_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_2_,
        args: RvalueRef<std_shared_ptr_int_>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__Counted__std_shared_ptr_int__::construct_1(
            std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__::rest(this.clone()),
            in_place_index_8.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(16)]
    pub rest: std___cpp2rust_union_false__Counted__std_shared_ptr_int__,
}
impl std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__Counted__std_shared_ptr_int__> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ {}
impl Destructible for std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl std___cpp2rust_union_false__Counted__std_shared_ptr_int__ {
    pub fn construct_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<std_shared_ptr_int_>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__Counted__std_shared_ptr_int__ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__std_shared_ptr_int__::construct_1(
            std___cpp2rust_union_false__Counted__std_shared_ptr_int__::rest(this.clone()),
            in_place_index_7.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_union_false__Counted__std_shared_ptr_int__ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(4)]
    pub first: Counted,
    #[object]
    #[offset(0)]
    #[byte_size(16)]
    pub rest: std___cpp2rust_union_false__std_shared_ptr_int__,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl std___cpp2rust_union_false__Counted__std_shared_ptr_int__ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<Counted> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__std_shared_ptr_int__> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__Counted__std_shared_ptr_int__ {}
impl Destructible for std___cpp2rust_union_false__Counted__std_shared_ptr_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl std___cpp2rust_union_false__std_shared_ptr_int__ {
    pub fn construct_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<std_shared_ptr_int_>,
    ) {
        let args = args.as_pointer();
        this.write(
            <std___cpp2rust_union_false__std_shared_ptr_int__ as ZeroInitialization>::zero_init(),
        );
        std_shared_ptr_int_::constructor_12(
            std___cpp2rust_union_false__std_shared_ptr_int__::first(this.clone()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_union_false__std_shared_ptr_int__ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(16)]
    pub first: std_shared_ptr_int_,
}
impl std___cpp2rust_union_false__std_shared_ptr_int__ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<std_shared_ptr_int_> {
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_false__std_shared_ptr_int__ {}
impl Destructible for std___cpp2rust_union_false__std_shared_ptr_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl std___cpp2rust_union_false__int__std_function_int_____ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        this.write({ let __u: Value<std___cpp2rust_union_false__int__std_function_int_____> = Rc::new(RefCell::new(<std___cpp2rust_union_false__int__std_function_int_____ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__int__std_function_int_____::first(__u.as_pointer()).write(  args.read()  ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl std___cpp2rust_union_false__int__std_function_int_____ {
    pub fn construct_2(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_1_,
        args: RvalueRef<std_function_int____>,
    ) {
        let args = args.as_pointer();
        this.write(<std___cpp2rust_union_false__int__std_function_int_____ as ZeroInitialization>::zero_init());
        std___cpp2rust_union_false__std_function_int_____::construct_1(
            std___cpp2rust_union_false__int__std_function_int_____::rest(this.clone()),
            in_place_index_7.with(|rc| *rc.borrow()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_union_false__int__std_function_int_____ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub rest: std___cpp2rust_union_false__std_function_int_____,
}
impl std___cpp2rust_union_false__int__std_function_int_____ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__std_function_int_____> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__int__std_function_int_____ {}
impl Destructible for std___cpp2rust_union_false__int__std_function_int_____ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl std___cpp2rust_union_false__std_function_int_____ {
    pub fn construct_1(
        this: Ptr<Self>,
        mut _a0: std_in_place_index_t_0_,
        args: RvalueRef<std_function_int____>,
    ) {
        let args = args.as_pointer();
        this.write(
            <std___cpp2rust_union_false__std_function_int_____ as ZeroInitialization>::zero_init(),
        );
        std_function_int____::constructor_4(
            std___cpp2rust_union_false__std_function_int_____::first(this.clone()),
            RvalueRef::bind((args).clone()),
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_union_false__std_function_int_____ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(8)]
    pub first: std_function_int____,
}
impl std___cpp2rust_union_false__std_function_int_____ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<std_function_int____> {
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_false__std_function_int_____ {}
impl Destructible for std___cpp2rust_union_false__std_function_int_____ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
pub fn __cpp2rust_alternative_51(
    all: LvalueRef<std___cpp2rust_union_false__NonTrivial__int_>,
) -> LvalueRef<NonTrivial> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__NonTrivial__int_::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_50(
    all: LvalueRef<std___cpp2rust_union_false__NonTrivial__int_>,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_133(LvalueRef::bind(
                    (std___cpp2rust_union_false__NonTrivial__int_::rest(all.clone())).clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_133(
    all: LvalueRef<std___cpp2rust_union_false__int_>,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind((std___cpp2rust_union_false__int_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_134(
    all: LvalueRef<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__>,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__::first(all.clone()))
                .clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_135(
    all: LvalueRef<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__>,
) -> LvalueRef<Counted> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_136(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_136(
    all: LvalueRef<std___cpp2rust_union_false__Counted__std_shared_ptr_int__>,
) -> LvalueRef<Counted> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__Counted__std_shared_ptr_int__::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_70(
    all: LvalueRef<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__>,
) -> LvalueRef<std_shared_ptr_int_> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_137(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__::rest(
                        all.clone(),
                    ))
                    .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_137(
    all: LvalueRef<std___cpp2rust_union_false__Counted__std_shared_ptr_int__>,
) -> LvalueRef<std_shared_ptr_int_> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_138(LvalueRef::bind(
                    (std___cpp2rust_union_false__Counted__std_shared_ptr_int__::rest(all.clone()))
                        .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_138(
    all: LvalueRef<std___cpp2rust_union_false__std_shared_ptr_int__>,
) -> LvalueRef<std_shared_ptr_int_> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_shared_ptr_int__::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_139(
    all: LvalueRef<std___cpp2rust_union_false__int__std_function_int_____>,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__int__std_function_int_____::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_81(
    all: LvalueRef<std___cpp2rust_union_false__int__std_function_int_____>,
) -> LvalueRef<std_function_int____> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_140(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__std_function_int_____::rest(all.clone()))
                        .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_140(
    all: LvalueRef<std___cpp2rust_union_false__std_function_int_____>,
) -> LvalueRef<std_function_int____> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_function_int_____::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_52(
    all: LvalueRef<Const<std___cpp2rust_union_false__NonTrivial__int_>>,
) -> LvalueRef<Const<NonTrivial>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__NonTrivial__int_::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_53(
    all: LvalueRef<Const<std___cpp2rust_union_false__NonTrivial__int_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_141(LvalueRef::bind(
                    (std___cpp2rust_union_false__NonTrivial__int_::rest(all.clone())).clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_141(
    all: LvalueRef<Const<std___cpp2rust_union_false__int_>>,
) -> LvalueRef<Const<i32>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind((std___cpp2rust_union_false__int_::first(all.clone())).clone());
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__NonTrivial__int_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_false__NonTrivial__int_::construct_1(field_ptr!(this, __all), index);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
            }
        });
        field!(this, __index).write(0_u64 as u8);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_variant_storage_false__NonTrivial__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __all: std___cpp2rust_union_false__NonTrivial__int_,
    #[offset(4)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__NonTrivial__int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_union_false__NonTrivial__int_::constructor_1(field_ptr!(this, __all));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
            }
        });
        field!(this, __index).write((18446744073709551615 as usize) as u8);
    }
    pub fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__NonTrivial__int_::__destroy_7_0(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 0_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                {
                    <NonTrivial as Destructible>::destroy(LvalueRef::bind(
                        ({ __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(this, __all))) })
                            .as_pointer(),
                    ))
                };
            } else {
                {
                    std___cpp2rust_variant_storage_false__NonTrivial__int_::__destroy_7_1(
                        LvalueRef::bind(this.clone()),
                    )
                };
            }
        }
    }
    pub fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 1_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                _ = ({ __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer();
            } else {
                {
                    std___cpp2rust_variant_storage_false__NonTrivial__int_::__destroy_7_2(
                        LvalueRef::bind(this.clone()),
                    )
                };
            }
        }
    }
    pub fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__NonTrivial__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__NonTrivial__int_::__reset(LvalueRef::bind(
                this.clone(),
            ))
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
    }
}
impl std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__::construct_1(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
            }
        });
        field!(this, __index).write(0_u64 as u8);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__,
    #[offset(16)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__ {
    pub fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::__destroy_7_0(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 0_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                _ = ({ __cpp2rust_alternative_134(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer();
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::__destroy_7_1 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 1_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                {
                    <Counted as Destructible>::destroy(LvalueRef::bind(
                        ({ __cpp2rust_alternative_135(LvalueRef::bind(field_ptr!(this, __all))) })
                            .as_pointer(),
                    ))
                };
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::__destroy_7_2 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 2_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                {
                    <std_shared_ptr_int_ as Destructible>::destroy(LvalueRef::bind(
                        ({ __cpp2rust_alternative_70(LvalueRef::bind(field_ptr!(this, __all))) })
                            .as_pointer(),
                    ))
                };
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::__destroy_7_3 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_3(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__int__Counted__std_shared_ptr_int__::__reset(
                LvalueRef::bind(this.clone()),
            )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
    }
}
impl std___cpp2rust_variant_storage_false__int__std_function_int_____ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut index: std_in_place_index_t_0_,
        args: RvalueRef<i32>,
    ) {
        let args = args.as_pointer();
        std___cpp2rust_union_false__int__std_function_int_____::construct_1(
            field_ptr!(this, __all),
            index,
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
            }
        });
        field!(this, __index).write(0_u64 as u8);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_variant_storage_false__int__std_function_int_____ {
    #[offset(0)]
    #[byte_size(8)]
    pub __all: std___cpp2rust_union_false__int__std_function_int_____,
    #[offset(8)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__int__std_function_int_____ {
    pub fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__int__std_function_int_____::__destroy_7_0(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 0_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                _ = ({ __cpp2rust_alternative_139(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer();
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__std_function_int_____::__destroy_7_1(
                        LvalueRef::bind(this.clone()),
                    )
                };
            }
        }
    }
    pub fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 1_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                {
                    <std_function_int____ as Destructible>::destroy(LvalueRef::bind(
                        ({ __cpp2rust_alternative_81(LvalueRef::bind(field_ptr!(this, __all))) })
                            .as_pointer(),
                    ))
                };
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__std_function_int_____::__destroy_7_2(
                        LvalueRef::bind(this.clone()),
                    )
                };
            }
        }
    }
    pub fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__int__std_function_int_____ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__int__std_function_int_____::__reset(
                LvalueRef::bind(this.clone()),
            )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
    }
}
impl std_variant_NonTrivial__int_ {}
impl std_variant_int__Counted__std_shared_ptr_int__ {}
impl std_variant_int__std_function_int_____ {}
pub fn get_142(v: LvalueRef<std_variant_NonTrivial__int_>) -> LvalueRef<NonTrivial> {
    let v = v.as_pointer();
    if ({ std_variant_NonTrivial__int_::index(LvalueRef::bind((v).clone())) }) != (0_u64 as usize) {
        {
            throwing___throw_bad_variant_access_143()
        };
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(field_ptr!(v, __base), __all))) })
            .as_pointer(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Fancy {
    #[offset(0)]
    #[byte_size(8)]
    p_: Ptr<i32>,
}
impl Fancy {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, p_).write((p).clone());
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, p_).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_pointer_traits_Fancy_ {}
impl std_pointer_traits_Fancy_ {
    pub fn to_address(p: LvalueRef<Const<Fancy>>) -> Ptr<i32> {
        let p = p.const_cast();
        return { Fancy::get(LvalueRef::bind((p).clone())) };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Arrow {
    #[offset(0)]
    #[byte_size(8)]
    p_: Ptr<i32>,
}
impl Arrow {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, p_).write((p).clone());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, p_).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(4)]
pub struct NoCopy {
    #[offset(0)]
    pub v: i32,
}
impl NoCopy {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<NoCopy>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
}
impl Default for NoCopy {
    fn default() -> Self {
        { NoCopy { v: 1 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct NonTrivial {
    #[offset(0)]
    pub x: i32,
}
impl NonTrivial {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: i32) {
        field!(this, x).write(p);
    }
}
impl Destructible for NonTrivial {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"gone")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
}
impl Default for NonTrivial {
    fn default() -> Self {
        { NonTrivial { x: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(12)]
pub struct Compose_NonTrivial_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: NonTrivial,
    #[offset(4)]
    #[byte_size(8)]
    pub v: std_variant_NonTrivial__int_,
}
impl Compose_NonTrivial_ {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Compose_NonTrivial_>>) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).cloned());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        std_variant_NonTrivial__int_::constructor_2(
            field_ptr!(this, v),
            LvalueRef::bind(field_ptr!(_a0, v)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Compose_NonTrivial_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(field_ptr!(_a0, __base).with(Clone::clone));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        std_variant_NonTrivial__int_::constructor_3(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<NonTrivial>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        std_variant_NonTrivial__int_::construct(field_ptr!(this, v));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, v)));
            }
        });
    }
}
pub fn bad_144(v: LvalueRef<std_variant_int__Counted__std_shared_ptr_int__>) -> bool {
    let v = v.as_pointer();
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            temporary!(__tmp_2: Value<Throws_69 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_2 = Rc::new(RefCell::new(<Throws_69>::default())));
                std_variant_int__Counted__std_shared_ptr_int__::emplace_14_class_std_shared_ptr_int__struct_Throws_0 ( LvalueRef::bind((v ).clone()) , RvalueRef ::bind ( __tmp_2.as_pointer() ) , )
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                return {
                    std_variant_int__Counted__std_shared_ptr_int__::valueless_by_exception(
                        LvalueRef::bind((v).clone()),
                    )
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    return false;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Throws_69 {}
impl Throws_69 {
    pub fn to_std_shared_ptr_int_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_shared_ptr_int_>,
    ) {
        let this = this.const_cast();
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
        panic!("ub: non-void function does not return a value")
    }
}
pub fn copies_145(v: LvalueRef<std_variant_int__std_function_int_____>) -> i32 {
    let v = v.as_pointer();
    let t: Value<ThrowOnCopy_2> = Rc::new(RefCell::new(<ThrowOnCopy_2>::default()));
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            std_variant_int__std_function_int_____::emplace_12_1_struct_ThrowOnCopy_ref_0(
                LvalueRef::bind((v).clone()),
                LvalueRef::bind(t.as_pointer()),
            )
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = __thrown.read();
                return i;
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    return 0;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
    Memberwise,
    MoveAssignable,
)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct ThrowOnCopy_2 {}
impl ThrowOnCopy_2 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<ThrowOnCopy_2>>) {
        let _a0 = _a0.const_cast();
        ::libcc2rs::throw(Ptr::alloc(2), "int", [("i", |__p| Box::new(__p))]);
    }
    pub fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 1;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Counted {
    #[offset(0)]
    pub i: i32,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, i).write(0);
        (*live_146.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Counted>>) {
        let _a0 = _a0.const_cast();
        field!(this, i).write(0);
        (*live_146.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for Counted {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*live_146.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
thread_local!(
    pub static live_146: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn same_147(f: LvalueRef<std_function_int____>, obj: LvalueRef<Fn_>) -> bool {
    let f = f.as_pointer();
    let obj = obj.as_pointer();
    let mut p: Ptr<Ptr<Fn_>> = {
        std_function_int____::target_15_class_std_reference_wrapper_struct_Fn_(LvalueRef::bind(
            (f).clone(),
        ))
    };
    return (!(p).is_null()) && ({ { (*p.upgrade().deref()).clone() } } == { (obj).clone() });
}
pub fn same_148(f: LvalueRef<std_function_int____>, obj: LvalueRef<Const<Fn_>>) -> bool {
    let f = f.as_pointer();
    let obj = obj.const_cast();
    let mut p: Ptr<Ptr<Fn_>> = {
        std_function_int____::target_15_class_std_reference_wrapper_const_struct_Fn_(
            LvalueRef::bind((f).clone()),
        )
    };
    return (!(p).is_null()) && ({ { (*p.upgrade().deref()).clone() } } == { (obj).clone() });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Fn_ {}
impl Fn_ {
    pub fn operator_call_1(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 42;
    }
    pub fn operator_call_2(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 17;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let i: Value<i32> = Rc::new(RefCell::new(5));
    object!(f, Fancy::constructor_1(i.as_pointer()));
    object!(a, Arrow::constructor_1(i.as_pointer()));
    printf!(
        b"%d %d\n",
        ({ to_address_149(LvalueRef::bind(f.as_pointer()),) }).read(),
        ({ to_address_150(LvalueRef::bind(a.as_pointer()),) }).read()
    );
    object!(o, std_optional_NoCopy_::constructor_1());
    object!(q, std_optional_NoCopy_::constructor_1());
    {
        std_optional_NoCopy_::emplace_18(LvalueRef::bind(o.as_pointer()))
    };
    {
        std_optional_NoCopy_::emplace_18(LvalueRef::bind(q.as_pointer()))
    };
    field!(
        { std_optional_NoCopy_::operator_arrow_23(LvalueRef::bind(o.as_pointer()),) },
        v
    )
    .write(4);
    assign!(q = RvalueRef(o));
    printf!(
        b"%d\n",
        field!(
            { std_optional_NoCopy_::operator_arrow_23(LvalueRef::bind(q.as_pointer()),) },
            v
        )
        .read()
    );
    {
        object!(c, Compose_NonTrivial_::constructor_1());
        {
            temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_3 = Rc::new(RefCell::new(3)));
                std_variant_NonTrivial__int_::operator_assign_11_int_0_1_0(
                    LvalueRef::bind(field_ptr!(c.as_pointer(), v)),
                    RvalueRef::bind(__tmp_3.as_pointer()),
                )
            }
        };
        {
            temporary!(__tmp_4: Value<NonTrivial > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_4, NonTrivial::constructor_2(__tmp_4.as_pointer(), 8));
                std_variant_NonTrivial__int_::operator_assign_11_struct_NonTrivial_0_0_0(
                    LvalueRef::bind(field_ptr!(c.as_pointer(), v)),
                    RvalueRef::bind(__tmp_4.as_pointer()),
                )
            }
        };
        printf!(
            b"%d %d\n",
            field!(
                ({ get_142(LvalueRef::bind(field_ptr!(c.as_pointer(), v)),) }).as_pointer(),
                x
            )
            .read(),
            { (*c.borrow()).__base.x }
        );
    }
    object!(v, std_variant_int__Counted__std_shared_ptr_int__, |v| {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__Counted__std_shared_ptr_int__::constructor_4_1(
            v.clone(),
            RvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(3)))),
        )
    });
    printf!(
        b"%d\n",
        ({ bad_144(LvalueRef::bind(v.as_pointer()),) }) as i32
    );
    object!(w, std_variant_int__std_function_int_____, |w| {
        temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__std_function_int_____::constructor_4_1(
            w.clone(),
            RvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(4)))),
        )
    });
    printf!(
        b"%d %zu\n",
        { copies_145(LvalueRef::bind(w.as_pointer()),) },
        ({ std_variant_int__std_function_int_____::index(LvalueRef::bind(w.as_pointer()),) })
            .wrapping_add(1_usize)
    );
    let x: Value<Fn_> = Rc::new(RefCell::new(<Fn_>::default()));
    let y: Ptr<Fn_> = x.as_pointer();
    object!(g, std_function_int____, |g| {
        temporary!(__tmp_7: Value<Ptr<Fn_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int____::constructor_5_1(
            g.clone(),
            RvalueRef::bind(temporary!(
                __tmp_7 = Rc::new(RefCell::new({ ref_151(LvalueRef::bind(x.as_pointer()),) }))
            )),
        )
    });
    object!(h, std_function_int____, |h| {
        temporary!(__tmp_8: Value<Ptr<Fn_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_int____::constructor_5_2(
            h.clone(),
            RvalueRef::bind(temporary!(
                __tmp_8 = Rc::new(RefCell::new({ cref_152(LvalueRef::bind(x.as_pointer()),) }))
            )),
        )
    });
    printf!(
        b"%d %d %d %d %d\n",
        { std_function_int____::operator_call(LvalueRef::bind(g.as_pointer()),) },
        { std_function_int____::operator_call(LvalueRef::bind(h.as_pointer()),) },
        ({
            same_147(
                LvalueRef::bind(g.as_pointer()),
                LvalueRef::bind(x.as_pointer()),
            )
        }) as i32,
        ({
            same_148(
                LvalueRef::bind(h.as_pointer()),
                LvalueRef::bind((y).clone()),
            )
        }) as i32,
        ({
            same_147(
                LvalueRef::bind(h.as_pointer()),
                LvalueRef::bind(x.as_pointer()),
            )
        }) as i32
    );
    0
}
pub fn ref_151(object: LvalueRef<Fn_>) -> Ptr<Fn_> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn cref_152(object: LvalueRef<Const<Fn_>>) -> Ptr<Fn_> {
    let object = object.const_cast();
    return ((object).clone()).bind_lvalue_const().const_cast();
}
pub fn reference_wrapper_operator_Call_5(wrapper: LvalueRef<Const<Ptr<Fn_>>>) -> i32 {
    let wrapper = wrapper.const_cast();
    return { __invoke_0(LvalueRef::bind({ (*wrapper.upgrade().deref()).clone() })) };
}
pub fn reference_wrapper_operator_Call_6(wrapper: LvalueRef<Const<Ptr<Fn_>>>) -> i32 {
    let wrapper = wrapper.const_cast();
    return { __invoke_1(LvalueRef::bind({ (*wrapper.upgrade().deref()).clone() })) };
}
pub fn to_address_153(mut p: Ptr<i32>) -> Ptr<i32> {
    return p;
}
pub fn to_address_149(p: LvalueRef<Const<Fancy>>) -> Ptr<i32> {
    let p = p.const_cast();
    {
        return { std_pointer_traits_Fancy_::to_address(LvalueRef::bind((p).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn to_address_150(p: LvalueRef<Const<Arrow>>) -> Ptr<i32> {
    let p = p.const_cast();
    {
        return { to_address_153({ Arrow::operator_arrow(LvalueRef::bind((p).clone())) }) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn raw_address_154(object: LvalueRef<NoCopy>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_155(object: LvalueRef<i32>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_156(object: LvalueRef<NonTrivial>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_157(object: LvalueRef<std_shared_ptr_int_>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_158(object: LvalueRef<std_function_int____>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_159(object: LvalueRef<std___cpp2rust_union_false__NonTrivial__int_>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_160(
    object: LvalueRef<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__>,
) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_161(
    object: LvalueRef<std___cpp2rust_union_false__int__std_function_int_____>,
) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_11(mut location: Ptr<NoCopy>) -> Ptr<NoCopy> {
    {
        return {
            let __p = ({ raw_address_154(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<NoCopy>();
            (__p.clone()).write(<NoCopy>::default());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_13(mut location: Ptr<NoCopy>, args: RvalueRef<NoCopy>) -> Ptr<NoCopy> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_154(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<NoCopy>();
            NoCopy::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_15(mut location: Ptr<i32>, args: RvalueRef<i32>) -> Ptr<i32> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_155(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<i32>();
            (__p.clone()).write(args.read());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_17(
    mut location: Ptr<NonTrivial>,
    args: RvalueRef<NonTrivial>,
) -> Ptr<NonTrivial> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_156(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<NonTrivial>();
            (__p.clone()).write((*args.upgrade().deref()).clone());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_19(
    mut location: Ptr<std_shared_ptr_int_>,
    args: RvalueRef<std_shared_ptr_int_>,
) -> Ptr<std_shared_ptr_int_> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_157(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std_shared_ptr_int_>();
            std_shared_ptr_int_::constructor_12(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_21(
    mut location: Ptr<std_function_int____>,
    args: RvalueRef<std_function_int____>,
) -> Ptr<std_function_int____> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_158(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std_function_int____>();
            std_function_int____::constructor_4(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_162(
    mut location: Ptr<std___cpp2rust_union_false__NonTrivial__int_>,
    args_1: LvalueRef<Const<std_in_place_index_t_1_>>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_union_false__NonTrivial__int_> {
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = ({ raw_address_159(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std___cpp2rust_union_false__NonTrivial__int_>();
            std___cpp2rust_union_false__NonTrivial__int_::construct_4(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_163(
    mut location: Ptr<std___cpp2rust_union_false__NonTrivial__int_>,
    args_1: LvalueRef<Const<std_in_place_index_t_0_>>,
    args_2: RvalueRef<NonTrivial>,
) -> Ptr<std___cpp2rust_union_false__NonTrivial__int_> {
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = ({ raw_address_159(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std___cpp2rust_union_false__NonTrivial__int_>();
            std___cpp2rust_union_false__NonTrivial__int_::construct_2(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_164(
    mut location: Ptr<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__>,
    args_1: LvalueRef<Const<std_in_place_index_t_2_>>,
    args_2: RvalueRef<std_shared_ptr_int_>,
) -> Ptr<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__> {
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = ({ raw_address_160(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__>(
            );
            std___cpp2rust_union_false__int__Counted__std_shared_ptr_int__::construct_2(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_165(
    mut location: Ptr<std___cpp2rust_union_false__int__std_function_int_____>,
    args_1: LvalueRef<Const<std_in_place_index_t_1_>>,
    args_2: RvalueRef<std_function_int____>,
) -> Ptr<std___cpp2rust_union_false__int__std_function_int_____> {
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = ({ raw_address_161(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std___cpp2rust_union_false__int__std_function_int_____>();
            std___cpp2rust_union_false__int__std_function_int_____::construct_2(
                __p.clone(),
                { *args_1.upgrade().deref() },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_23(
    mut location: Ptr<NonTrivial>,
    args: LvalueRef<Const<NonTrivial>>,
) -> Ptr<NonTrivial> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_156(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<NonTrivial>();
            (__p.clone()).write((*args.upgrade().deref()).clone());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_25(mut location: Ptr<i32>, args: LvalueRef<Const<i32>>) -> Ptr<i32> {
    let args = args.const_cast();
    {
        return {
            let __p = ({ raw_address_155(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<i32>();
            (__p.clone()).write(args.read());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_166(
    mut location: Ptr<std___cpp2rust_union_false__NonTrivial__int_>,
    args_1: LvalueRef<Const<std_in_place_index_t_0_>>,
    args_2: LvalueRef<Const<NonTrivial>>,
) -> Ptr<std___cpp2rust_union_false__NonTrivial__int_> {
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = ({ raw_address_159(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std___cpp2rust_union_false__NonTrivial__int_>();
            std___cpp2rust_union_false__NonTrivial__int_::construct_3(
                __p.clone(),
                { *args_1.upgrade().deref() },
                LvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_167(
    mut location: Ptr<std___cpp2rust_union_false__NonTrivial__int_>,
    args_1: LvalueRef<Const<std_in_place_index_t_1_>>,
    args_2: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_union_false__NonTrivial__int_> {
    let args_1 = args_1.const_cast();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = ({ raw_address_159(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<std___cpp2rust_union_false__NonTrivial__int_>();
            std___cpp2rust_union_false__NonTrivial__int_::construct_5(
                __p.clone(),
                { *args_1.upgrade().deref() },
                LvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn type_info_of_4(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        {
            throwing___throw_bad_typeid_170()
        };
    }
    {
        let mut node: Ptr<Node_168> = (*first_169.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_168 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_169.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_169.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_169.with(Value::clone).borrow(), info));
}
pub fn throwing___throw_bad_typeid_170() {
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
pub fn throwing___throw_bad_function_call_3() {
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
pub fn throwing___throw_bad_variant_access_143() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_variant_access as ZeroInitialization>::zero_init());
            std_bad_variant_access::constructor_1(__p.clone());
            __p
        },
        "std::bad_variant_access",
        [
            ("St18bad_variant_access", |__p| Box::new(__p)),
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
pub struct Node_168 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_168>,
}
thread_local!(
    static first_169: Value<Ptr<Node_168>> = Rc::new(RefCell::new(Ptr::<Node_168>::null()));
);
impl CopyAssignable for std_variant_int__Counted__std_shared_ptr_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__Counted__std_shared_ptr_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__Counted__std_shared_ptr_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__Counted__std_shared_ptr_int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__std_function_int_____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__std_function_int_____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__std_function_int_____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__std_function_int_____::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_7.with(|_| ());
    let _ = in_place_index_8.with(|_| ());
    let _ = in_place_index_9.with(|_| ());
    let _ = trivial__27.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_28.with(|_| ());
    let _ = variant_npos_34.with(|_| ());
    let _ = __trivial_35.with(|_| ());
    let _ = __copies_38.with(|_| ());
    let _ = __moves_41.with(|_| ());
    let _ = __copy_assigns_44.with(|_| ());
    let _ = __move_assigns_47.with(|_| ());
    let _ = __trivial_54.with(|_| ());
    let _ = __copies_57.with(|_| ());
    let _ = __moves_60.with(|_| ());
    let _ = __copy_assigns_63.with(|_| ());
    let _ = __move_assigns_66.with(|_| ());
    let _ = __trivial_71.with(|_| ());
    let _ = __copies_73.with(|_| ());
    let _ = __moves_75.with(|_| ());
    let _ = __copy_assigns_77.with(|_| ());
    let _ = __move_assigns_79.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_85.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_87.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_88.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_90.with(|_| ());
    let _ = __cpp2rust_is_made_first_92.with(|_| ());
    let _ = __cpp2rust_is_made_first_96.with(|_| ());
    let _ = __cpp2rust_is_made_first_100.with(|_| ());
    let _ = __cpp2rust_is_made_first_104.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_37.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_36.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_56.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_55.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_72.with(|_| ());
    let _ = live_146.with(|_| ());
}
