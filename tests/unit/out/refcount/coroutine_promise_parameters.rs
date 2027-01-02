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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_alloc {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_alloc::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_alloc {
    fn delete_virtual(__p: Ptr<std_bad_alloc>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_alloc");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_alloc>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_alloc>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_array_new_length {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                    std_bad_array_new_length,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_array_new_length::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
                    .derived_ptr::<std_bad_array_new_length>(offset_of_field!(
                        std_bad_array_new_length,
                        __base
                    )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_array_new_length>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl std_bad_array_new_length {
    fn delete_virtual(__p: Ptr<std_bad_array_new_length>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_array_new_length");
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_bad_alloc::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.const_cast();
        std_bad_alloc::constructor_2(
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
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_pointer();
        std_bad_alloc::constructor_3(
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
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_void_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, address_).write(AnyPtr::default());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        mut _a0: AnyPtr,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_pointer();
        field!(this, address_).write(AnyPtr::default());
        return LvalueRef::bind((this).clone());
    }
    pub fn address(this: LvalueRef<Const<Self>>) -> AnyPtr {
        let this = this.const_cast();
        return field!(this, address_).cloned();
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_void_ {
        let mut result: std_coroutine_handle_void_ = <std_coroutine_handle_void_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, address_).cloned()).is_null());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return libcc2rs::coroutine::done(field!(this, address_).cloned());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy(field!(this, address_).cloned());
    }
}
impl Default for std_coroutine_handle_void_ {
    fn default() -> Self {
        {
            std_coroutine_handle_void_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_std_noop_coroutine_promise_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_std_noop_coroutine_promise_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return { std_coroutine_handle_void_::from_address(field!(this, address_).cloned()) };
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<std_noop_coroutine_promise> {
        let this = this.const_cast();
        return LvalueRef::bind(__cpp2rust_noop_promise_0.with(|v| v.as_pointer()));
    }
    pub fn address(this: LvalueRef<Const<Self>>) -> AnyPtr {
        let this = this.const_cast();
        return field!(this, address_).cloned();
    }
}
impl Default for std_coroutine_handle_std_noop_coroutine_promise_ {
    fn default() -> Self {
        {
            std_coroutine_handle_std_noop_coroutine_promise_ {
                address_: <AnyPtr as libcc2rs::coroutine::Handle>::noop(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_Named_promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Named_promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(
        promise: LvalueRef<Named_promise_type>,
    ) -> std_coroutine_handle_Named_promise_type_ {
        let promise = promise.as_pointer();
        return {
            std_coroutine_handle_Named_promise_type_::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(((promise).clone()).to_any()),
            )
        };
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Named_promise_type_ {
        let mut result: std_coroutine_handle_Named_promise_type_ =
            <std_coroutine_handle_Named_promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return { std_coroutine_handle_void_::from_address(field!(this, address_).cloned()) };
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy(field!(this, address_).cloned());
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Named_promise_type> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise(field!(this, address_).cloned())
                .reinterpret_cast::<Named_promise_type>(),
        );
    }
}
impl Default for std_coroutine_handle_Named_promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_Named_promise_type_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_Task_int__promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Task_int__promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(
        promise: LvalueRef<Task_int__promise_type>,
    ) -> std_coroutine_handle_Task_int__promise_type_ {
        let promise = promise.as_pointer();
        return {
            std_coroutine_handle_Task_int__promise_type_::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(((promise).clone()).to_any()),
            )
        };
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Task_int__promise_type_ {
        let mut result: std_coroutine_handle_Task_int__promise_type_ =
            <std_coroutine_handle_Task_int__promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return { std_coroutine_handle_void_::from_address(field!(this, address_).cloned()) };
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume(field!(this, address_).cloned());
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy(field!(this, address_).cloned());
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<Task_int__promise_type> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise(field!(this, address_).cloned())
                .reinterpret_cast::<Task_int__promise_type>(),
        );
    }
}
impl Default for std_coroutine_handle_Task_int__promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_Task_int__promise_type_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_
{
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn from_promise ( promise: LvalueRef<Task_std_basic_string_char___promise_type >, ) -> std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { let promise = promise.as_pointer(); return   { std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( <AnyPtr as libcc2rs::coroutine::Handle>::from_promise( ( (promise ).clone()  ).to_any()  ) , ) }   ;
} pub fn from_address ( mut address : AnyPtr , ) -> std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { let mut result : std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ = <std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ >::default() ;
;
;
result . address_ = (address ).clone() ;
return result ;
} pub fn to_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , ) -> std_coroutine_handle_void_ { let this = this.const_cast(); return   { std_coroutine_handle_void_::from_address ( field!(this , address_).cloned() , ) }   ;
} pub fn resume ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); libcc2rs::coroutine::resume( field!(this , address_).cloned()  ) ;
} pub fn destroy ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); libcc2rs::coroutine::destroy( field!(this , address_).cloned()  ) ;
} pub fn promise ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Task_std_basic_string_char___promise_type > { let this = this.const_cast(); return LvalueRef ::bind ( libcc2rs::coroutine::promise( field!(this , address_).cloned()  ) .reinterpret_cast::<Task_std_basic_string_char___promise_type>() ) ;
} }
impl Default for std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { fn default() -> Self { { std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ { address_ : AnyPtr::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_Counted_promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_Counted_promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_Counted_promise_type_ {
        let mut result: std_coroutine_handle_Counted_promise_type_ =
            <std_coroutine_handle_Counted_promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return { std_coroutine_handle_void_::from_address(field!(this, address_).cloned()) };
    }
}
impl Default for std_coroutine_handle_Counted_promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_Counted_promise_type_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_noop_coroutine_promise {}
thread_local!(
    pub static __cpp2rust_noop_promise_0: Value<std_noop_coroutine_promise> =
        Rc::new(RefCell::new(<std_noop_coroutine_promise>::default()));
);
pub fn noop_coroutine_1() -> std_coroutine_handle_std_noop_coroutine_promise_ {
    return <std_coroutine_handle_std_noop_coroutine_promise_>::default();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_suspend_always {}
impl std_suspend_always {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.const_cast();
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_suspend_never {}
impl std_suspend_never {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.const_cast();
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Task_int__promise_type {
    #[offset(0)]
    pub value: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub log: CxxVector<i32>,
    #[offset(32)]
    #[byte_size(8)]
    pub next: std_coroutine_handle_void_,
}
impl Task_int__promise_type {
    pub fn get_return_object(this: LvalueRef<Self>, __return: Ptr<Task_int_>) {
        let this = this.as_pointer();
        __return.write(Task_int_ {
            handle: ({
                std_coroutine_handle_Task_int__promise_type_::from_promise(LvalueRef::bind(
                    (this).clone(),
                ))
            }),
        });
        return;
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_pointer();
        return <std_suspend_always>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_pointer();
        return <std_suspend_always>::default();
    }
    pub fn return_value(this: LvalueRef<Self>, mut x: i32) {
        let this = this.as_pointer();
        field!(this, value).write(x);
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::terminate();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Task_int__promise_type>) {
        let _a0 = _a0.as_pointer();
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
        CxxVector::construct(
            field_ptr!(this, log),
            ((field_ptr!(_a0, log)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, log)));
            }
        });
        field!(this, next).write({ (*_a0.upgrade().deref()).next.clone() });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(0_i32);
        CxxVector::construct(
            field_ptr!(this, log),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([7])))).decay(),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, log)));
            }
        });
        field!(this, next).write({ temporary!(__tmp_0: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(  { noop_coroutine_1 ( ) }   )))) , ) }   } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Task_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub handle: std_coroutine_handle_Task_int__promise_type_,
}
impl Task_int_ {
    pub fn get(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        {
            std_coroutine_handle_Task_int__promise_type_::resume(LvalueRef::bind(field_ptr!(
                this, handle
            )))
        };
        return field!(
            ({
                std_coroutine_handle_Task_int__promise_type_::promise(LvalueRef::bind(field_ptr!(
                    this, handle
                )))
            })
            .as_pointer(),
            value
        )
        .read();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for Task_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std_coroutine_handle_Task_int__promise_type_::destroy(LvalueRef::bind(field_ptr!(
                this, handle
            )))
        };
    }
}
impl Default for Task_int_ {
    fn default() -> Self {
        {
            Task_int_ {
                handle: <std_coroutine_handle_Task_int__promise_type_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(64)]
pub struct Task_std_basic_string_char___promise_type {
    #[offset(0)]
    #[byte_size(32)]
    pub value: Vec<i8>,
    #[offset(32)]
    #[byte_size(24)]
    pub log: CxxVector<i32>,
    #[offset(56)]
    #[byte_size(8)]
    pub next: std_coroutine_handle_void_,
}
impl Task_std_basic_string_char___promise_type {
    pub fn get_return_object(
        this: LvalueRef<Self>,
        __return: Ptr<Task_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let this = this.as_pointer();
        __return .write ( Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { handle : ( { std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_promise ( LvalueRef ::bind ( (this ).clone() ) , ) } ) , } ) ;
        return;
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_pointer();
        return <std_suspend_always>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_pointer();
        return <std_suspend_always>::default();
    }
    pub fn return_value(this: LvalueRef<Self>, x: ParameterObject<Vec<i8>>) {
        let x = x.as_pointer();
        let this = this.as_pointer();
        {
            field!(this, value).write(x.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        };
    }
    pub fn yield_value(this: LvalueRef<Self>, x: ParameterObject<Vec<i8>>) -> std_suspend_always {
        let x = x.as_pointer();
        let this = this.as_pointer();
        {
            field!(this, value).write(x.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        };
        CxxVector::push_back((field_ptr!(this, log)).bind_lvalue(), 1);
        return <std_suspend_always>::default();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::terminate();
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<Task_std_basic_string_char___promise_type>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, log),
            ((field_ptr!(_a0, log)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, log)));
            }
        });
        field!(this, next).write({ (*_a0.upgrade().deref()).next.clone() });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
        CxxVector::construct(
            field_ptr!(this, log),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([7])))).decay(),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, log)));
            }
        });
        field!(this, next).write({ temporary!(__tmp_1: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(  { noop_coroutine_1 ( ) }   )))) , ) }   } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(8)] pub handle : std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ , }
impl Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn get(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        {
            std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::resume ( LvalueRef::bind(field_ptr!(this , handle) ) , )
        };
        __return .write ( ( (*(  { std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(field_ptr!(this , handle) ) , ) }   ).as_pointer().upgrade().deref()) . value   ).clone() ) ;
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::destroy ( LvalueRef::bind(field_ptr!(this , handle) ) , )
        };
    }
}
impl Default for Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn default() -> Self {
        {
            Task_std_basic_string_char__std_char_traits_char___std_allocator_char___ { handle : <std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Named_promise_type {
    #[offset(0)]
    #[byte_size(32)]
    pub name: Vec<i8>,
}
impl Named_promise_type {
    pub fn constructor_1(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>, mut count: i32) {
        let name = name.const_cast();
        field!(this, name).write({ temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s =  { ( *name.upgrade().deref()  ).clone() } ; __s.append_chars(( *temporary!(__tmp_2 = Rc::new(RefCell::new(i32::format_into( count  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()  ).chars()); __s} } );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>) {
        field!(this, name).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"none")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
            }
        });
    }
    pub fn get_return_object(this: LvalueRef<Self>) -> Named {
        let this = this.as_pointer();
        return Named {
            handle: ({
                std_coroutine_handle_Named_promise_type_::from_promise(LvalueRef::bind(
                    (this).clone(),
                ))
            }),
        };
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_pointer();
        return <std_suspend_never>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> std_suspend_always {
        let this = this.as_pointer();
        return <std_suspend_always>::default();
    }
    pub fn return_void(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<Named_promise_type>) {
        let _a0 = _a0.as_pointer();
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Named {
    #[offset(0)]
    #[byte_size(8)]
    pub handle: std_coroutine_handle_Named_promise_type_,
}
impl Named {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Named {
    fn default() -> Self {
        {
            Named {
                handle: <std_coroutine_handle_Named_promise_type_>::default(),
            }
        }
    }
}
pub fn twice_3(__return: Ptr<Task_int_>, mut x: i32) {
    let __promise = Ptr::alloc({
        let __v: Value<Task_int__promise_type> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            (field_ptr!(__v.as_pointer(), value)).write(x);
            CxxVector::construct(
                field_ptr!(__v.as_pointer(), log),
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    (Rc::new(RefCell::new(Box::<[_]>::from([7])))).decay(),
                    1,
                ))))
                .as_pointer())
                .bind_parameter_object(),),
            );
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = field_ptr!(__v.as_pointer(), log);
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                }
            });
            (field_ptr!(__v.as_pointer(), next)).write({ temporary!(__tmp_3: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(  { noop_coroutine_1 ( ) }   )))) , ) }   } ) ;
        };
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    {
        Task_int__promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &x;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = (__promise).clone();
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_4: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_0: Ptr<std_suspend_always> = temporary!(
                            __tmp_4 = Rc::new(RefCell::new({
                                Task_int__promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_0).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_0 = __awaiter_0.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_5: Value<std_coroutine_handle_Task_int__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_0).clone()),
                                                {
                                                    std_coroutine_handle_Task_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(  { std_coroutine_handle_Task_int__promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_0).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async {
                    {
                        {
                            {
                                Task_int__promise_type::return_value(
                                    LvalueRef::bind((__promise).clone()),
                                    x * 2,
                                )
                            };
                            return ::libcc2rs::Flow::Return(());
                        };
                        ::libcc2rs::Flow::Next
                    }
                })
                .await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Task_int__promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_6: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_1: Ptr<std_suspend_always> = temporary!(
                            __tmp_6 = Rc::new(RefCell::new({
                                Task_int__promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_1).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_1 = __awaiter_1.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_7: Value<std_coroutine_handle_Task_int__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_1).clone()),
                                                {
                                                    std_coroutine_handle_Task_int__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(  { std_coroutine_handle_Task_int__promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_1).clone()))
                        })
                    }
                };
            }
        }
    });
}
pub fn join_4(
    __return: Ptr<Task_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    a: ParameterObject<Vec<i8>>,
    mut b: Ptr<i8>,
) {
    let a = a.as_pointer();
    let a = Ptr::alloc(a.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    let __promise = {
        let __p = Ptr::alloc(
            <Task_std_basic_string_char___promise_type as ZeroInitialization>::zero_init(),
        );
        Task_std_basic_string_char___promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    {
        Task_std_basic_string_char___promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned_a = ::libcc2rs::coroutine::OnDrop::new({
                    let a = a.clone();
                    move || {
                        {
                            let __p = (a).clone();
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                let _ = &b;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = (__promise).clone();
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_8: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_2: Ptr<std_suspend_always> = temporary!(
                            __tmp_8 = Rc::new(RefCell::new({
                                Task_std_basic_string_char___promise_type::initial_suspend(
                                    LvalueRef::bind((__promise).clone()),
                                )
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_2).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_2 = __awaiter_2.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_9: Value<std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_2).clone()),
                                                {
                                                    std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(  { std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_2).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_11: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_10: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_3: Ptr< std_suspend_always >  = temporary!(__tmp_10 = Rc::new(RefCell::new(  { let __object = (__promise ).clone(); temporary!(__tmp_11 = Rc::new(RefCell::new({let mut r =  { ( *a.upgrade().deref()  ).clone() } ; r.pop(); (Ptr::<i8 >::from_string_literal(b"..." ) ).with_c_str(|__s| r.extend_from_slice(__s)); r.push(0); r} ))); Task_std_basic_string_char___promise_type::yield_value ( LvalueRef::bind(__object) , ParameterObject::bind(__tmp_11.as_pointer()) , ) }   ))) ;if !(  { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_3 ).clone()) , ) }   ){ let __await_suspend = { let __awaiter_3 = __awaiter_3.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_12: Value<std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_3 ).clone()) ,   { std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(  { std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame.clone() , ) }   )))) , ) }   , ) }   } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_3 ).clone()) , ) } ) } } ;
{ temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = (__promise ).clone(); temporary!(__tmp_13 = Rc::new(RefCell::new({let mut r =  { ( *a.upgrade().deref()  ).clone() } ; r.pop(); (b ).with_c_str(|__s| r.extend_from_slice(__s)); r.push(0); r} ))); Task_std_basic_string_char___promise_type::return_value ( LvalueRef::bind(__object) , ParameterObject::bind(__tmp_13.as_pointer()) , ) }   } ;
return ::libcc2rs::Flow::Return ( () ) ;
;
} ; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Task_std_basic_string_char___promise_type::unhandled_exception(
                                LvalueRef::bind((__promise).clone()),
                            )
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_14: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_4: Ptr<std_suspend_always> = temporary!(
                            __tmp_14 = Rc::new(RefCell::new({
                                Task_std_basic_string_char___promise_type::final_suspend(
                                    LvalueRef::bind((__promise).clone()),
                                )
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_4).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_4 = __awaiter_4.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_15: Value<std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_4).clone()),
                                                {
                                                    std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(  { std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_4).clone()))
                        })
                    }
                };
            }
        }
    });
}
pub fn named_5(_a0: ParameterObject<Vec<i8>>, mut _a1: i32) -> Named {
    let _a0 = _a0.as_pointer();
    let _a0 = Ptr::alloc(_a0.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    let __promise = {
        let __p = Ptr::alloc(<Named_promise_type as ZeroInitialization>::zero_init());
        Named_promise_type::constructor_1(__p.clone(), LvalueRef::bind((_a0).clone()), _a1);
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object = { Named_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned__a0 = ::libcc2rs::coroutine::OnDrop::new({
                    let _a0 = _a0.clone();
                    move || {
                        {
                            let __p = (_a0).clone();
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                let _ = &_a1;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = (__promise).clone();
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_16: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_5: Ptr<std_suspend_never> = temporary!(
                            __tmp_16 = Rc::new(RefCell::new({
                                Named_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_5).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_5 = __awaiter_5.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_17: Value<std_coroutine_handle_Named_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_5).clone()),
                                                {
                                                    std_coroutine_handle_Named_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(  { std_coroutine_handle_Named_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_5).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async {
                    {
                        {
                            {
                                Named_promise_type::return_void(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            };
                            return ::libcc2rs::Flow::Return(());
                        }
                        ({ Named_promise_type::return_void(LvalueRef::bind((__promise).clone())) });
                        return ::libcc2rs::Flow::Return(());
                        ::libcc2rs::Flow::Next
                    }
                })
                .await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Named_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_18: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_6: Ptr<std_suspend_always> = temporary!(
                            __tmp_18 = Rc::new(RefCell::new({
                                Named_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_6).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_6 = __awaiter_6.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_19: Value<std_coroutine_handle_Named_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_6).clone()),
                                                {
                                                    std_coroutine_handle_Named_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(  { std_coroutine_handle_Named_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_6).clone()))
                        })
                    }
                };
            }
        }
    });
    __object
}
pub fn unnamed_6(mut _a0: f64) -> Named {
    let __promise = {
        let __p = Ptr::alloc(<Named_promise_type as ZeroInitialization>::zero_init());
        Named_promise_type::constructor_2(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object = { Named_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &_a0;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = (__promise).clone();
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_20: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_7: Ptr<std_suspend_never> = temporary!(
                            __tmp_20 = Rc::new(RefCell::new({
                                Named_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_7).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_7 = __awaiter_7.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_21: Value<std_coroutine_handle_Named_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_7).clone()),
                                                {
                                                    std_coroutine_handle_Named_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(  { std_coroutine_handle_Named_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_7).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async {
                    {
                        {
                            {
                                Named_promise_type::return_void(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            };
                            return ::libcc2rs::Flow::Return(());
                        }
                        ({ Named_promise_type::return_void(LvalueRef::bind((__promise).clone())) });
                        return ::libcc2rs::Flow::Return(());
                        ::libcc2rs::Flow::Next
                    }
                })
                .await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Named_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_22: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_8: Ptr<std_suspend_always> = temporary!(
                            __tmp_22 = Rc::new(RefCell::new({
                                Named_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_8).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_8 = __awaiter_8.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_23: Value<std_coroutine_handle_Named_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_8).clone()),
                                                {
                                                    std_coroutine_handle_Named_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(  { std_coroutine_handle_Named_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_8).clone()))
                        })
                    }
                };
            }
        }
    });
    __object
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Counted_promise_type {
    #[offset(0)]
    pub start: i32,
}
impl Counted_promise_type {
    pub fn constructor_1(this: Ptr<Self>, start: LvalueRef<Const<i32>>, _a1: LvalueRef<f64>) {
        let start = start.const_cast();
        let _a1 = _a1.as_pointer();
        field!(this, start).write(start.read());
    }
    pub fn get_return_object(this: LvalueRef<Self>) -> Counted {
        let this = this.as_pointer();
        return Counted {
            start: field!(this, start).read(),
        };
    }
    pub fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_pointer();
        return <std_suspend_never>::default();
    }
    pub fn final_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_pointer();
        return <std_suspend_never>::default();
    }
    pub fn return_void(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Counted {
    #[offset(0)]
    pub start: i32,
}
pub fn counted_7(start: i32, _a1: f64) -> Counted {
    let start: Value<i32> = Rc::new(RefCell::new(start));
    let _a1: Value<f64> = Rc::new(RefCell::new(_a1));
    let __promise = {
        let __p = Ptr::alloc(<Counted_promise_type as ZeroInitialization>::zero_init());
        Counted_promise_type::constructor_1(
            __p.clone(),
            LvalueRef::bind(start.as_pointer()),
            LvalueRef::bind(_a1.as_pointer()),
        );
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    let __object =
        { Counted_promise_type::get_return_object(LvalueRef::bind((__promise).clone())) };
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &start;
                let _ = &_a1;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        __promise.delete();
                    }
                });
                {
                    temporary!(__tmp_24: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_9: Ptr<std_suspend_never> = temporary!(
                            __tmp_24 = Rc::new(RefCell::new({
                                Counted_promise_type::initial_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_9).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_9 = __awaiter_9.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_25: Value<std_coroutine_handle_Counted_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_9).clone()),
                                                {
                                                    std_coroutine_handle_Counted_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(  { std_coroutine_handle_Counted_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_9).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async {
                    {
                        {
                            (*start.borrow_mut()).prefix_inc();
                            {
                                Counted_promise_type::return_void(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            };
                            return ::libcc2rs::Flow::Return(());
                        }
                        ({
                            Counted_promise_type::return_void(LvalueRef::bind((__promise).clone()))
                        });
                        return ::libcc2rs::Flow::Return(());
                        ::libcc2rs::Flow::Next
                    }
                })
                .await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        {
                            Counted_promise_type::unhandled_exception(LvalueRef::bind(
                                (__promise).clone(),
                            ))
                        };
                    })
                    .await;
                }
                {
                    temporary!(__tmp_26: Value<std_suspend_never > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_10: Ptr<std_suspend_never> = temporary!(
                            __tmp_26 = Rc::new(RefCell::new({
                                Counted_promise_type::final_suspend(LvalueRef::bind(
                                    (__promise).clone(),
                                ))
                            }))
                        );
                        if !({
                            std_suspend_never::await_ready(LvalueRef::bind((__awaiter_10).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_10 = __awaiter_10.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_27: Value<std_coroutine_handle_Counted_promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        {
                                            std_suspend_never::await_suspend(
                                                LvalueRef::bind((__awaiter_10).clone()),
                                                {
                                                    std_coroutine_handle_Counted_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(  { std_coroutine_handle_Counted_promise_type_::from_address ( __frame.clone() , ) }   )))) , )
                                                },
                                            )
                                        }
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_never::await_resume(LvalueRef::bind((__awaiter_10).clone()))
                        })
                    }
                };
            }
        }
    });
    __object
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(b"%d\n", { ({ counted_7(5, 1_f64,) }).start });
    object!(t, Task_int_, |t| ({ twice_3(t.clone(), 4,) }));
    printf!(
        b"%d %zu",
        field!(
            ({
                std_coroutine_handle_Task_int__promise_type_::promise(LvalueRef::bind(field_ptr!(
                    t.as_pointer(),
                    handle
                )))
            })
            .as_pointer(),
            value
        )
        .read(),
        ((*({
            std_coroutine_handle_Task_int__promise_type_::promise(LvalueRef::bind(field_ptr!(
                t.as_pointer(),
                handle
            )))
        })
        .as_pointer()
        .upgrade()
        .deref())
        .log)
            .size()
    );
    printf!(b" %d\n", {
        Task_int_::get(LvalueRef::bind(t.as_pointer()))
    });
    object!(
        j,
        Task_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        |j| {
            temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_28 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                join_4(
                    j.clone(),
                    ParameterObject::bind(__tmp_28.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"b"),
                )
            }
        }
    );
    printf!( b"[%s]" ,  field_ref!((  { std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(field_ptr!(j .as_pointer() , handle) ) , ) }   ).as_pointer() , value).decay()   );
    {
        temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b" %s",
            temporary!(__tmp_29, {
                Task_std_basic_string_char__std_char_traits_char___std_allocator_char___::get(
                    LvalueRef::bind(j.as_pointer()),
                    __tmp_29.as_pointer(),
                )
            })
            .decay()
        )
    };
    {
        temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b" %s %zu\n" ,  temporary!(__tmp_30,   { Task_std_basic_string_char__std_char_traits_char___std_allocator_char___::get ( LvalueRef::bind(j .as_pointer() ) , __tmp_30.as_pointer() , ) }   ) .decay()  , ((*(  { std_coroutine_handle_Task_std_basic_string_char__std_char_traits_char___std_allocator_char____promise_type_::promise ( LvalueRef::bind(field_ptr!(j .as_pointer() , handle) ) , ) }   ).as_pointer().upgrade().deref()) . log ).size() )
    };
    let n: Value<Named> = Rc::new(RefCell::new({
        temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_31 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"n")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            named_5(ParameterObject::bind(__tmp_31.as_pointer()), 3)
        }
    }));
    let u: Value<Named> = Rc::new(RefCell::new({ unnamed_6(1_f64) }));
    printf!(
        b"%s %s\n",
        field_ref!(
            ({
                std_coroutine_handle_Named_promise_type_::promise(LvalueRef::bind(field_ptr!(
                    n.as_pointer(),
                    handle
                )))
            })
            .as_pointer(),
            name
        )
        .decay(),
        field_ref!(
            ({
                std_coroutine_handle_Named_promise_type_::promise(LvalueRef::bind(field_ptr!(
                    u.as_pointer(),
                    handle
                )))
            })
            .as_pointer(),
            name
        )
        .decay()
    );
    {
        std_coroutine_handle_Named_promise_type_::destroy(LvalueRef::bind(field_ptr!(
            n.as_pointer(),
            handle
        )))
    };
    {
        std_coroutine_handle_Named_promise_type_::destroy(LvalueRef::bind(field_ptr!(
            u.as_pointer(),
            handle
        )))
    };
    0
}
pub fn current_new_handler_8() -> LvalueRef<FnPtr<fn()>> {
    return LvalueRef::bind(handler_9.with(|v| v.as_pointer()));
}
pub fn get_new_handler_10() -> FnPtr<fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return ({ current_new_handler_8() }).as_pointer().read();
}
thread_local!(
    static handler_9: Value<FnPtr<fn()>> = Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
pub fn throwing_allocator_allocate_11(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
        as usize)
    {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
                std_bad_array_new_length::constructor_1(__p.clone());
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
    if n > (((1_usize << 47) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize) {
        {
            throwing___throw_bad_alloc_12()
        };
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn throwing___throw_bad_alloc_12() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_alloc as ZeroInitialization>::zero_init());
            std_bad_alloc::constructor_1(__p.clone());
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
pub fn throwing_operator_New_13(mut size: usize) -> AnyPtr {
    'loop_: while true {
        let mut p: AnyPtr = if (size >> 47) == 0_usize {
            libcc2rs::c_malloc(if size != 0_usize { size } else { 1_usize })
        } else {
            AnyPtr::default()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: FnPtr<fn()> = { get_new_handler_10() };
        if (handler).is_null() {
            {
                throwing___throw_bad_alloc_12()
            };
        }
        ({ handler.call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn allocator_operator_EqualEqual_14(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn __cpp2rust_init_globals() {
    let _ = __cpp2rust_noop_promise_0.with(|_| ());
}
