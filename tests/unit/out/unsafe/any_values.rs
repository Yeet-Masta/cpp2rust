#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_construct {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___any_value {
    pub __vptr: VPtr<std___any_value_VTable>,
}
pub struct std___any_value_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___any_value, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___any_value),
    pub clone: unsafe fn(LvalueRef<Const<std___any_value>>) -> *mut std___any_value,
}
impl std___any_value {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_value>("std___any_value"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
    };
    pub unsafe fn clone_virtual(this: LvalueRef<Const<std___any_value>>) -> *mut std___any_value {
        let __f = (*(this.as_ptr() as *const std___any_value))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
}
impl Polymorphic for std___any_value {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___any_value) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___any_value);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___any_value {
    unsafe fn delete_virtual(__p: *mut std___any_value) {
        let __p = (__p as *mut std___any_value);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_value {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std___any_value>>) {
        let _a0 = (_a0.as_ptr() as *const std___any_value);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
}
impl Destructible for std___any_value {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___any_value);
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl std___any_holder_int_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: RvalueRef<i32>,
    ) {
        let args = (args.as_ptr() as *mut i32);
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        (&raw mut (*this).value).write((*args));
    }
}
impl std___any_holder_int_ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<i32>>,
    ) {
        let args = (args.as_ptr() as *const i32);
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___any_holder_int_ {
    pub __base: std___any_value,
    pub value: i32,
}
impl std___any_holder_int_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_int_>("std___any_holder_int_"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, std___any_holder_int_, __base) as *mut std___any_holder_int_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_int_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return (base_ptr!(__p, __base) as *mut std___any_value).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std___any_holder_int_, __base) as *mut std___any_holder_int_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        clone: |__this| unsafe {
            std___any_holder_int_::clone(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std___any_value),
                    std___any_holder_int_,
                    __base
                ) as *const std___any_holder_int_),
            ))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_int_>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std___any_holder_int_), __base)
                as *const std___any_value),
        ))
    }
}
impl Upcast<std___any_value> for std___any_holder_int_ {
    unsafe fn upcast(__p: *mut std___any_holder_int_) -> *mut std___any_value {
        (base_ptr!(__p, __base) as *mut std___any_value)
    }
}
impl Downcast<std___any_holder_int_> for std___any_value {
    unsafe fn downcast(__p: *mut std___any_value) -> *mut std___any_holder_int_ {
        (derived_ptr!(__p, std___any_holder_int_, __base) as *mut std___any_holder_int_)
    }
}
impl Polymorphic for std___any_holder_int_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___any_holder_int_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___any_value);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___any_holder_int_ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_int_) {
        let __p = (base_ptr!(__p, __base) as *mut std___any_value);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_int_ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = (this.as_ptr() as *const std___any_holder_int_);
        return (base_ptr!(
            {
                let __p: *mut std___any_holder_int_ =
                    Box::leak(Box::new(<std___any_holder_int_>::zero_init()));
                std___any_holder_int_::constructor_1_2(
                    __p,
                    <std___any_construct>::default(),
                    LvalueRef::bind(&(*this).value),
                );
                __p
            },
            __base
        ) as *mut std___any_value);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___any_holder_int_>>) {
        let _a0 = (_a0.as_ptr() as *const std___any_holder_int_);
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_int_>) {
        let _a0 = (_a0.as_ptr() as *mut std___any_holder_int_);
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
impl std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let args = (args.as_ptr() as *mut Vec<libc::c_char>);
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        (&raw mut (*this).value).write(std::mem::replace((&mut (*args)), vec![0]));
    }
}
impl std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let args = (args.as_ptr() as *const Vec<libc::c_char>);
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        (&raw mut (*this).value).write((*args).clone());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub __base: std___any_value,
    pub value: Vec<libc::c_char>,
}
impl std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<
            std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >(
            "std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return __p.cast(); }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return (base_ptr!(__p, __base) as *mut std___any_value).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        clone: |__this| unsafe {
            std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___any_value ), std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *const std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ )), )
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ ), __base) as *const std___any_value )), )
    }
}
impl Upcast<std___any_value>
    for std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn upcast(
        __p: *mut std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut std___any_value {
        (base_ptr!(__p, __base) as *mut std___any_value)
    }
}
impl Downcast<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    for std___any_value
{
    unsafe fn downcast(
        __p: *mut std___any_value,
    ) -> *mut std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        (derived_ptr!(__p, std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base) as *mut std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ )
    }
}
impl Polymorphic
    for std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___any_value);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn delete_virtual(
        __p: *mut std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    ) {
        let __p = (base_ptr!(__p, __base) as *mut std___any_value);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = (this.as_ptr() as *const std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        return (base_ptr!(
            {
                let __p: *mut std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init()));
                std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_2(__p, <std___any_construct >::default() , LvalueRef::bind(& ( * this ) . value )) ;
                __p
            },
            __base
        ) as *mut std___any_value);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        (&raw mut (*this).value).write(((*_a0).value).clone());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<
            std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ );
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        (&raw mut (*this).value).write(std::mem::replace((&mut (*_a0).value), vec![0]));
    }
}
impl std___any_holder_char_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<libc::c_char>>,
    ) {
        let args = (args.as_ptr() as *const libc::c_char);
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_char_::__VTABLE_0));
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___any_holder_char_ {
    pub __base: std___any_value,
    pub value: libc::c_char,
}
impl std___any_holder_char_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_char_>("std___any_holder_char_"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___any_holder_char_, __base)
                as *mut std___any_holder_char_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_char_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return (base_ptr!(__p, __base) as *mut std___any_value).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___any_holder_char_, __base)
                as *mut std___any_holder_char_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        clone: |__this| unsafe {
            std___any_holder_char_::clone(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std___any_value),
                    std___any_holder_char_,
                    __base
                ) as *const std___any_holder_char_),
            ))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_char_>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std___any_holder_char_), __base)
                as *const std___any_value),
        ))
    }
}
impl Upcast<std___any_value> for std___any_holder_char_ {
    unsafe fn upcast(__p: *mut std___any_holder_char_) -> *mut std___any_value {
        (base_ptr!(__p, __base) as *mut std___any_value)
    }
}
impl Downcast<std___any_holder_char_> for std___any_value {
    unsafe fn downcast(__p: *mut std___any_value) -> *mut std___any_holder_char_ {
        (derived_ptr!(__p, std___any_holder_char_, __base) as *mut std___any_holder_char_)
    }
}
impl Polymorphic for std___any_holder_char_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___any_holder_char_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___any_value);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___any_holder_char_ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_char_) {
        let __p = (base_ptr!(__p, __base) as *mut std___any_value);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_char_ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = (this.as_ptr() as *const std___any_holder_char_);
        return (base_ptr!(
            {
                let __p: *mut std___any_holder_char_ =
                    Box::leak(Box::new(<std___any_holder_char_>::zero_init()));
                std___any_holder_char_::constructor_1_1(
                    __p,
                    <std___any_construct>::default(),
                    LvalueRef::bind(&(*this).value),
                );
                __p
            },
            __base
        ) as *mut std___any_value);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___any_holder_char_>>) {
        let _a0 = (_a0.as_ptr() as *const std___any_holder_char_);
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_char_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_char_>) {
        let _a0 = (_a0.as_ptr() as *mut std___any_holder_char_);
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_char_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
impl std___any_holder_double_ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: RvalueRef<f64>,
    ) {
        let args = (args.as_ptr() as *mut f64);
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        (&raw mut (*this).value).write((*args));
    }
}
impl std___any_holder_double_ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<f64>>,
    ) {
        let args = (args.as_ptr() as *const f64);
        std___any_value::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___any_holder_double_ {
    pub __base: std___any_value,
    pub value: f64,
}
impl std___any_holder_double_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_double_>("std___any_holder_double_"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std___any_holder_double_, __base)
                as *mut std___any_holder_double_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_double_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return (base_ptr!(__p, __base) as *mut std___any_value).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___any_holder_double_, __base)
                as *mut std___any_holder_double_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        clone: |__this| unsafe {
            std___any_holder_double_::clone(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std___any_value),
                    std___any_holder_double_,
                    __base
                ) as *const std___any_holder_double_),
            ))
        },
    };
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_double_>>,
    ) -> *mut std___any_value {
        std___any_value::clone_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std___any_holder_double_), __base)
                as *const std___any_value),
        ))
    }
}
impl Upcast<std___any_value> for std___any_holder_double_ {
    unsafe fn upcast(__p: *mut std___any_holder_double_) -> *mut std___any_value {
        (base_ptr!(__p, __base) as *mut std___any_value)
    }
}
impl Downcast<std___any_holder_double_> for std___any_value {
    unsafe fn downcast(__p: *mut std___any_value) -> *mut std___any_holder_double_ {
        (derived_ptr!(__p, std___any_holder_double_, __base) as *mut std___any_holder_double_)
    }
}
impl Polymorphic for std___any_holder_double_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___any_holder_double_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std___any_value);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___any_holder_double_ {
    unsafe fn delete_virtual(__p: *mut std___any_holder_double_) {
        let __p = (base_ptr!(__p, __base) as *mut std___any_value);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_holder_double_ {
    pub unsafe fn clone(this: LvalueRef<Const<Self>>) -> *mut std___any_value {
        let this = (this.as_ptr() as *const std___any_holder_double_);
        return (base_ptr!(
            {
                let __p: *mut std___any_holder_double_ =
                    Box::leak(Box::new(<std___any_holder_double_>::zero_init()));
                std___any_holder_double_::constructor_1_2(
                    __p,
                    <std___any_construct>::default(),
                    LvalueRef::bind(&(*this).value),
                );
                __p
            },
            __base
        ) as *mut std___any_value);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___any_holder_double_>>) {
        let _a0 = (_a0.as_ptr() as *const std___any_holder_double_);
        std___any_value::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___any_holder_double_>) {
        let _a0 = (_a0.as_ptr() as *mut std___any_holder_double_);
        std___any_value::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
impl std_any {
    pub unsafe fn constructor_4_1(this: *mut Self, value: RvalueRef<i32>) {
        let value = (value.as_ptr() as *mut i32);
        (&raw mut (*this).value_).write(
            (base_ptr!(
                {
                    let __p: *mut std___any_holder_int_ =
                        Box::leak(Box::new(<std___any_holder_int_>::zero_init()));
                    std___any_holder_int_::constructor_1_1(
                        __p,
                        <std___any_construct>::default(),
                        RvalueRef::bind(value),
                    );
                    __p
                },
                __base
            ) as *mut std___any_value),
        );
    }
}
impl std_any {
    pub unsafe fn constructor_4_2(this: *mut Self, value: RvalueRef<Vec<libc::c_char>>) {
        let value = (value.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).value_).write((base_ptr!({ let __p: *mut std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___  = Box::leak(Box::new(<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::zero_init())); std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p, <std___any_construct >::default() , RvalueRef::bind(value )) ;
__p } , __base) as *mut std___any_value ) );
    }
}
impl std_any {
    pub unsafe fn constructor_4_3(this: *mut Self, value: RvalueRef<f64>) {
        let value = (value.as_ptr() as *mut f64);
        (&raw mut (*this).value_).write(
            (base_ptr!(
                {
                    let __p: *mut std___any_holder_double_ =
                        Box::leak(Box::new(<std___any_holder_double_>::zero_init()));
                    std___any_holder_double_::constructor_1_1(
                        __p,
                        <std___any_construct>::default(),
                        RvalueRef::bind(value),
                    );
                    __p
                },
                __base
            ) as *mut std___any_value),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_any {
    value_: *mut std___any_value,
}
impl std_any {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_any>>) {
        let other = (other.as_ptr() as *const std_any);
        (&raw mut (*this).value_).write(if ((*other).value_).is_null() {
            std::ptr::null_mut()
        } else {
            std___any_value::clone_virtual(LvalueRef::bind(
                &raw const (*((*other).value_).cast_const()),
            ))
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_any>) {
        let other = (other.as_ptr() as *mut std_any);
        (&raw mut (*this).value_).write((*other).value_);
        (*other).value_ = std::ptr::null_mut();
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_any);
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                let __p = (__p as *mut std___any_value);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        (*this).value_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_any>) {
        let this = (this.as_ptr() as *mut std_any);
        let other = (other.as_ptr() as *mut std_any);
        let mut value: *mut std___any_value = (*this).value_;
        (*this).value_ = (*other).value_;
        (*other).value_ = value;
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_any);
        return !(((*this).value_).is_null());
    }
    pub unsafe fn operator_assign_10_double_void(
        this: LvalueRef<Self>,
        value: RvalueRef<f64>,
    ) -> LvalueRef<std_any> {
        let this = (this.as_ptr() as *mut std_any);
        let value = (value.as_ptr() as *mut f64);
        object!(copy, std_any::constructor_4_3(RvalueRef::bind(value)));
        std_any::swap(LvalueRef::bind(this), LvalueRef::bind(&mut copy));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn __get_16_int(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_any);
        let mut holder: *mut std___any_holder_int_ = {
            let __p = (*this).value_;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = (__p as *mut std___any_value);
                let __f = (*__p).__vptr.get().__cast;
                (__f(__p, ::std::any::TypeId::of::<std___any_holder_int_>())
                    as *mut std___any_holder_int_)
            }
        };
        return if (holder).is_null() {
            std::ptr::null_mut()
        } else {
            (&mut (*holder).value as *mut i32)
        };
    }
    pub unsafe fn __get_16_char(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = (this.as_ptr() as *const std_any);
        let mut holder: *mut std___any_holder_char_ = {
            let __p = (*this).value_;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = (__p as *mut std___any_value);
                let __f = (*__p).__vptr.get().__cast;
                (__f(__p, ::std::any::TypeId::of::<std___any_holder_char_>())
                    as *mut std___any_holder_char_)
            }
        };
        return if (holder).is_null() {
            std::ptr::null_mut()
        } else {
            (&mut (*holder).value as *mut libc::c_char)
        };
    }
    pub unsafe fn __get_16_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
    ) -> *mut Vec<libc::c_char> {
        let this = (this.as_ptr() as *const std_any);
        let mut holder : *mut std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ = { let __p = ( * this ) . value_ ; if __p.is_null() { std::ptr::null_mut() } else { let __p = (__p as *mut std___any_value ); let __f = (*__p).__vptr.get().__cast; (__f(__p, ::std::any::TypeId::of::<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>()) as *mut std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) } } ;
        return if (holder).is_null() {
            std::ptr::null_mut()
        } else {
            (&mut (*holder).value as *mut Vec<libc::c_char>)
        };
    }
    pub unsafe fn __get_16_double(this: LvalueRef<Const<Self>>) -> *mut f64 {
        let this = (this.as_ptr() as *const std_any);
        let mut holder: *mut std___any_holder_double_ = {
            let __p = (*this).value_;
            if __p.is_null() {
                std::ptr::null_mut()
            } else {
                let __p = (__p as *mut std___any_value);
                let __f = (*__p).__vptr.get().__cast;
                (__f(__p, ::std::any::TypeId::of::<std___any_holder_double_>())
                    as *mut std___any_holder_double_)
            }
        };
        return if (holder).is_null() {
            std::ptr::null_mut()
        } else {
            (&mut (*holder).value as *mut f64)
        };
    }
}
impl Destructible for std_any {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_any);
        std_any::reset(LvalueRef::bind(this));
    }
}
impl CopyAssignable for std_any {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_any>>,
    ) -> LvalueRef<std_any> {
        let this = (this.as_ptr() as *mut std_any);
        let other = (other.as_ptr() as *const std_any);
        object!(copy, std_any::constructor_2(LvalueRef::bind(other)));
        std_any::swap(LvalueRef::bind(this), LvalueRef::bind(&mut copy));
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_any {
    unsafe fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_any>) -> LvalueRef<std_any> {
        let this = (this.as_ptr() as *mut std_any);
        let other = (other.as_ptr() as *mut std_any);
        object!(moved, std_any::constructor_3(RvalueRef::bind(other)));
        std_any::swap(LvalueRef::bind(this), LvalueRef::bind(&mut moved));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_any {
    fn default() -> Self {
        unsafe {
            std_any {
                value_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn any_cast_0(mut any: *mut std_any) -> *mut libc::c_char {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_16_char(LvalueRef::bind(&raw const (*(any).cast_const())))
    };
}
pub unsafe fn any_cast_1(mut any: *mut std_any) -> *mut i32 {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_16_int(LvalueRef::bind(&raw const (*(any).cast_const())))
    };
}
pub unsafe fn any_cast_2(mut any: *mut std_any) -> *mut Vec<libc::c_char> {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_16_class_std_basic_string_char_(LvalueRef::bind(
            &raw const (*(any).cast_const()),
        ))
    };
}
pub unsafe fn any_cast_3(mut any: *mut std_any) -> *mut f64 {
    return if (any).is_null() {
        std::ptr::null_mut()
    } else {
        std_any::__get_16_double(LvalueRef::bind(&raw const (*(any).cast_const())))
    };
}
pub unsafe fn any_cast_4(any: LvalueRef<std_any>) -> i32 {
    let any = (any.as_ptr() as *mut std_any);
    let mut value: *mut i32 = any_cast_1((any));
    if (value).is_null() {
        std::process::abort();
    }
    return ((*value) as i32);
}
pub unsafe fn any_cast_5(any: LvalueRef<std_any>) -> LvalueRef<Vec<libc::c_char>> {
    let any = (any.as_ptr() as *mut std_any);
    let mut value: *mut Vec<libc::c_char> = any_cast_2((any));
    if (value).is_null() {
        std::process::abort();
    }
    return LvalueRef::bind(&mut (*value));
}
pub unsafe fn any_cast_6(any: LvalueRef<std_any>) -> LvalueRef<Const<f64>> {
    let any = (any.as_ptr() as *mut std_any);
    let mut value: *mut f64 = any_cast_3((any));
    if (value).is_null() {
        std::process::abort();
    }
    return LvalueRef::bind(&(*value));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(x, (std_any), |x| {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        std_any::constructor_4_1(x, RvalueRef::bind(temporary!(__tmp_0 = 3)))
    });
    object!(y, (std_any), |y| {
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        std_any::constructor_4_2(
            y,
            RvalueRef::bind(temporary!(
                __tmp_1 = std::slice::from_raw_parts(
                    (c"s".as_ptr()),
                    (0..).take_while(|&i| *(c"s".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            )),
        )
    });
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (std_any::has_value(LvalueRef::bind(&raw const x)) as i32),
        (any_cast_4(LvalueRef::bind(&mut x))),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((any_cast_0((&mut x as *mut std_any))).is_null()) as i32),
    );
    object!(z, std_any::constructor_2(LvalueRef::bind(&y)));
    assign!(x = z);
    {
        temporary!(__tmp_2: f64 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_2 = 2.5_f64);
            std_any::operator_assign_10_double_void(
                LvalueRef::bind(&raw mut x),
                RvalueRef::bind(&mut __tmp_2),
            )
        })
    };
    libc::printf(
        c"%s %g\n".as_ptr() as *const libc::c_char,
        ((*((any_cast_5(LvalueRef::bind(&mut y))).as_ptr() as *mut Vec<libc::c_char>)).as_ptr()),
        (*((any_cast_6(LvalueRef::bind(&mut x))).as_ptr() as *const f64)),
    );
    std_any::reset(LvalueRef::bind(&raw mut x));
    std_any::swap(LvalueRef::bind(&raw mut y), LvalueRef::bind(&mut x));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (std_any::has_value(LvalueRef::bind(&raw const x)) as i32),
        (std_any::has_value(LvalueRef::bind(&raw const y)) as i32),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
