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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_alloc {
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_alloc,
                __base
            ) as *const std_bad_alloc))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_alloc,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_ptr() as *mut std_bad_alloc;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_alloc;
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_array_new_length {
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return (base_ptr!(__p, __base) as *mut std_bad_alloc).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_array_new_length::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_array_new_length,
                __base.__base
            )
                as *const std_bad_array_new_length))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_array_new_length>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_array_new_length,
            __base.__base
        ) as *const std_exception))
    }
}
impl std_bad_array_new_length {
    unsafe fn delete_virtual(__p: *mut std_bad_array_new_length) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_ptr() as *mut std_bad_array_new_length;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_array_new_length;
        return c"std::bad_array_new_length".as_ptr();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_bad_alloc::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_array_new_length;
        std_bad_alloc::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_array_new_length;
        std_bad_alloc::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_Mem_ {
    __empty: EmptyObject,
}
impl std_default_delete_Mem_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut Mem) {
        let this = this.as_ptr() as *const std_default_delete_Mem_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<Mem>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_Mem_ptr__std_default_delete_Mem___true_ {
    pub pointer_: *mut Mem,
}
impl std___unique_ptr_data_Mem_ptr__std_default_delete_Mem___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut Mem) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut Mem) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_Mem_ptr__std_default_delete_Mem___true_;
        let mut deleter: std_default_delete_Mem_ = <std_default_delete_Mem_>::default();
        std_default_delete_Mem_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_Mem__std_default_delete_Mem__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Mem) {
        std___unique_ptr_data_Mem_ptr__std_default_delete_Mem___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_Mem__std_default_delete_Mem__ {
    data_: std___unique_ptr_data_Mem_ptr__std_default_delete_Mem___true_,
}
impl std_unique_ptr_Mem__std_default_delete_Mem__ {}
impl Destructible for std_unique_ptr_Mem__std_default_delete_Mem__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_Mem__std_default_delete_Mem__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut Mem = (*this).data_.pointer_;
                std___unique_ptr_data_Mem_ptr__std_default_delete_Mem___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_0(__return: *mut std_unique_ptr_Mem__std_default_delete_Mem__) {
    std_unique_ptr_Mem__std_default_delete_Mem__::constructor_3_1(__return, {
        let __p: *mut Mem = Box::leak(Box::new(<Mem>::zero_init()));
        Mem::constructor_1(__p);
        __p
    });
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_logic_error,
            __base
        ) as *const std_exception))
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = this.as_ptr() as *mut std_logic_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.as_ptr() as *const std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_ptr() as *mut std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_logic_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_logic_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_logic_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_length_error {
    pub __base: std_logic_error,
}
impl std_length_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_length_error>(c"St12length_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_logic_error,
                __base
            ) as *const std_logic_error))
        },
    };
}
impl std_length_error {
    unsafe fn delete_virtual(__p: *mut std_length_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = this.as_ptr() as *mut std_length_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_length_error>>) {
        let _a0 = _a0.as_ptr() as *const std_length_error;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_length_error>) {
        let _a0 = _a0.as_ptr() as *mut std_length_error;
        std_logic_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct X {
    pub i: i32,
}
impl X {
    pub unsafe fn constructor_1(this: *mut Self, mut i: i32) {
        (&raw mut (*this).i).write(i);
        if (i) == (3) {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(3)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<X>>) {
        let o = o.as_ptr() as *const X;
        (&raw mut (*this).i).write(((*o).i) + (10));
        if ((*o).i) == (5) {
            ::libcc2rs::throw_unsafe(
                Box::leak(Box::new(5)) as *mut i32,
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
    }
}
impl Destructible for X {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut X;
        libc::printf(c"~%d ".as_ptr() as *const libc::c_char, (*this).i);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Ag {
    pub a: X,
    pub b: X,
}
impl Ag {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Ag>>) {
        let _a0 = _a0.as_ptr() as *const Ag;
        X::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        X::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Ag>) {
        let _a0 = _a0.as_ptr() as *mut Ag;
        X::constructor_2(&raw mut (*this).a, LvalueRef::bind(&(*_a0).a));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
            }
        });
        X::constructor_2(&raw mut (*this).b, LvalueRef::bind(&(*_a0).b));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).b));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Ag2 {
    pub x: [X; 3],
    pub s: Vec<libc::c_char>,
}
impl Ag2 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Ag2>>) {
        let _a0 = _a0.as_ptr() as *const Ag2;
        for __tmp_0 in 0..3 {
            X::constructor_2(
                &raw mut (*&raw mut (*this).x)[__tmp_0],
                LvalueRef::bind((*_a0).x.as_ptr().offset((__tmp_0) as isize) as *const X),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).x));
            }
        });
        (&raw mut (*this).s).write(((*_a0).s).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Ag2>) {
        let _a0 = _a0.as_ptr() as *mut Ag2;
        for __tmp_1 in 0..3 {
            X::constructor_2(
                &raw mut (*&raw mut (*this).x)[__tmp_1],
                LvalueRef::bind(&(*_a0).x[__tmp_1]),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).x));
            }
        });
        (&raw mut (*this).s).write(std::mem::replace(&mut (*_a0).s, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
}
pub unsafe fn f_2(_a0: ParameterObject<X>, _a1: ParameterObject<X>) {
    let _a0 = _a0.as_ptr() as *mut X;
    let _a1 = _a1.as_ptr() as *mut X;
}
pub unsafe fn g_3(_a0: LvalueRef<Const<X>>, _a1: LvalueRef<Const<X>>) -> i32 {
    let _a0 = _a0.as_ptr() as *const X;
    let _a1 = _a1.as_ptr() as *const X;
    return 0;
}
pub unsafe fn t_4(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_5(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_6(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_7(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_8(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_9(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_10(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_11(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_12(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_13(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_14(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_15(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_16(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_17(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn t_18(mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["i", "St9exception"], || unsafe {
        f.call();
        libc::printf(c"ok\n".as_ptr() as *const libc::c_char);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut i32>("i") {
                let mut i: i32 = *__thrown;
                libc::printf(c"| %d\n".as_ptr() as *const libc::c_char, i);
            } else if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *mut std_exception = __thrown;
                libc::printf(
                    c"| %s\n".as_ptr() as *const libc::c_char,
                    std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Mem {
    pub x: [X; 2],
    pub y: X,
}
impl Mem {
    pub unsafe fn constructor_1(this: *mut Self) {
        {
            let mut _elements = ::libcc2rs::ElementsGuard::new({
                let __first = &raw mut (*&raw mut (*this).x)[0];
                move |__i| {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
                }
            });
            X::constructor_1(&raw mut (*&raw mut (*this).x)[0], 1);
            _elements.constructed();
            X::constructor_1(&raw mut (*&raw mut (*this).x)[1], 2);
            _elements.constructed();
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).x));
            }
        });
        X::constructor_1(&raw mut (*this).y, 3);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).y));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<Mem>>) {
        let _a0 = _a0.as_ptr() as *const Mem;
        for __tmp_2 in 0..2 {
            X::constructor_2(
                &raw mut (*&raw mut (*this).x)[__tmp_2],
                LvalueRef::bind((*_a0).x.as_ptr().offset((__tmp_2) as isize) as *const X),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).x));
            }
        });
        X::constructor_2(&raw mut (*this).y, LvalueRef::bind(&(*_a0).y));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).y));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Mem>) {
        let _a0 = _a0.as_ptr() as *mut Mem;
        for __tmp_3 in 0..2 {
            X::constructor_2(
                &raw mut (*&raw mut (*this).x)[__tmp_3],
                LvalueRef::bind(&(*_a0).x[__tmp_3]),
            );
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).x));
            }
        });
        X::constructor_2(&raw mut (*this).y, LvalueRef::bind(&(*_a0).y));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).y));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Dt {
    pub q: X,
}
impl Dt {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Dt>>) {
        let _a0 = _a0.as_ptr() as *const Dt;
        X::constructor_2(&raw mut (*this).q, LvalueRef::bind(&(*_a0).q));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).q));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        X::constructor_1(&raw mut (*this).q, 8);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).q));
            }
        });
    }
}
impl Destructible for Dt {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Dt;
        let _member = ::libcc2rs::ScopeGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).q));
            }
        });
        object!(l, X::constructor_1(7));
        if ((*this).q.i) == (8) {
            return;
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Dm_I {
    __empty: EmptyObject,
}
impl Destructible for Dm_I {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Dm_I;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(4)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[throwing_destructor]
#[memberwise(move_assign, copy_assign)]
pub struct Dm {
    pub q: X,
    pub i: Dm_I,
    pub r: X,
}
impl Dm {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Dm>>) {
        let _a0 = _a0.as_ptr() as *const Dm;
        X::constructor_2(&raw mut (*this).q, LvalueRef::bind(&(*_a0).q));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).q));
            }
        });
        (&raw mut (*this).i).write((*_a0).i.clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).i));
            }
        });
        X::constructor_2(&raw mut (*this).r, LvalueRef::bind(&(*_a0).r));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).r));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Dm>) {
        let _a0 = _a0.as_ptr() as *mut Dm;
        X::constructor_2(&raw mut (*this).q, LvalueRef::bind(&(*_a0).q));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).q));
            }
        });
        (&raw mut (*this).i).write(unsafe { (*&mut (*_a0).i).clone() });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).i));
            }
        });
        X::constructor_2(&raw mut (*this).r, LvalueRef::bind(&(*_a0).r));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).r));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        X::constructor_1(&raw mut (*this).q, 8);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).q));
            }
        });
        (&raw mut (*this).i).write(<Dm_I>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).i));
            }
        });
        X::constructor_1(&raw mut (*this).r, 9);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).r));
            }
        });
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    t_4(FnPtr::<fn()>::new(|| unsafe {
        let mut a: [X; 3] = ZeroInitialization::zero_init();
        {
            let mut _elements = ::libcc2rs::ElementsGuard::new({
                let __first = &raw mut (*&raw mut a)[0];
                move |__i| {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
                }
            });
            X::constructor_1(&raw mut (*&raw mut a)[0], 1);
            _elements.constructed();
            X::constructor_1(&raw mut (*&raw mut a)[1], 2);
            _elements.constructed();
            X::constructor_1(&raw mut (*&raw mut a)[2], 3);
            _elements.constructed();
        };
        let _dtor_a = DestroyGuard::new(&raw mut a);
    }));
    t_5(FnPtr::<fn()>::new(|| unsafe {
        let mut a: [[X; 2]; 2] = ZeroInitialization::zero_init();
        {
            let mut _elements = ::libcc2rs::ElementsGuard::new({
                let __first = &raw mut (*&raw mut a)[0];
                move |__i| {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
                }
            });
            {
                let mut _elements = ::libcc2rs::ElementsGuard::new({
                    let __first = &raw mut (*&raw mut (*&raw mut a)[0])[0];
                    move |__i| {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
                    }
                });
                X::constructor_1(&raw mut (*&raw mut (*&raw mut a)[0])[0], 1);
                _elements.constructed();
                X::constructor_1(&raw mut (*&raw mut (*&raw mut a)[0])[1], 2);
                _elements.constructed();
            };
            _elements.constructed();
            {
                let mut _elements = ::libcc2rs::ElementsGuard::new({
                    let __first = &raw mut (*&raw mut (*&raw mut a)[1])[0];
                    move |__i| {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
                    }
                });
                X::constructor_1(&raw mut (*&raw mut (*&raw mut a)[1])[0], 4);
                _elements.constructed();
                X::constructor_1(&raw mut (*&raw mut (*&raw mut a)[1])[1], 3);
                _elements.constructed();
            };
            _elements.constructed();
        };
        let _dtor_a = DestroyGuard::new(&raw mut a);
    }));
    t_6(FnPtr::<fn()>::new(|| unsafe {
        object!(a, Ag, |a| {
            X::constructor_1(&raw mut (*a).a, 1);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*a).a;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
            X::constructor_1(&raw mut (*a).b, 3);
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*a).b;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
        });
    }));
    t_7(FnPtr::<fn()>::new(|| unsafe {
        object!(a, Ag2, |a| {
            {
                let mut _elements = ::libcc2rs::ElementsGuard::new({
                    let __first = &raw mut (*&raw mut (*a).x)[0];
                    move |__i| {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
                    }
                });
                X::constructor_1(&raw mut (*&raw mut (*a).x)[0], 1);
                _elements.constructed();
                X::constructor_1(&raw mut (*&raw mut (*a).x)[1], 2);
                _elements.constructed();
                X::constructor_1(&raw mut (*&raw mut (*a).x)[2], 3);
                _elements.constructed();
            };
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*a).x;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
            (&raw mut (*a).s).write(
                std::slice::from_raw_parts(
                    c"x".as_ptr(),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec(),
            );
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*a).s;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
        });
    }));
    t_8(FnPtr::<fn()>::new(|| unsafe {
        object!(a, Ag2, |a| {
            {
                let mut _elements = ::libcc2rs::ElementsGuard::new({
                    let __first = &raw mut (*&raw mut (*a).x)[0];
                    move |__i| {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
                    }
                });
                X::constructor_1(&raw mut (*&raw mut (*a).x)[0], 1);
                _elements.constructed();
                X::constructor_1(&raw mut (*&raw mut (*a).x)[1], 2);
                _elements.constructed();
                X::constructor_1(&raw mut (*&raw mut (*a).x)[2], 4);
                _elements.constructed();
            };
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*a).x;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
            (&raw mut (*a).s).write(
                std::slice::from_raw_parts(
                    c"x".as_ptr(),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec(),
            );
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = &raw mut (*a).s;
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                }
            });
        });
    }));
    t_9(FnPtr::<fn()>::new(|| unsafe {
        {
            temporary!(__tmp_4: X = ZeroInitialization::zero_init());
            temporary!(__tmp_5: X = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_4, X::constructor_1(&raw mut __tmp_4, 1));
                temporary!(__tmp_5, X::constructor_1(&raw mut __tmp_5, 2));
                f_2(
                    ParameterObject::bind(&mut __tmp_4),
                    ParameterObject::bind(&mut __tmp_5),
                )
            }
        };
    }));
    t_10(FnPtr::<fn()>::new(|| unsafe {
        {
            temporary!(__tmp_6: X = ZeroInitialization::zero_init());
            temporary!(__tmp_7: X = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_6, X::constructor_1(&raw mut __tmp_6, 1));
                temporary!(__tmp_7, X::constructor_1(&raw mut __tmp_7, 3));
                g_3(LvalueRef::bind(&mut __tmp_6), LvalueRef::bind(&mut __tmp_7))
            }
        };
    }));
    t_11(FnPtr::<fn()>::new(|| unsafe {
        object!(x, X::constructor_1(5));
        let mut y: [X; 2] = ZeroInitialization::zero_init();
        {
            let mut _elements = ::libcc2rs::ElementsGuard::new({
                let __first = &raw mut (*&raw mut y)[0];
                move |__i| {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
                }
            });
            X::constructor_1(&raw mut (*&raw mut y)[0], 1);
            _elements.constructed();
            X::constructor_2(&raw mut (*&raw mut y)[1], LvalueRef::bind(&x));
            _elements.constructed();
        };
        let _dtor_y = DestroyGuard::new(&raw mut y);
    }));
    t_12(FnPtr::<fn()>::new(|| unsafe {
        object!(m, Mem::constructor_1());
    }));
    t_13(FnPtr::<fn()>::new(|| unsafe {
        object!(d, Dt::constructor_1());
    }));
    t_14(FnPtr::<fn()>::new(|| unsafe {
        object!(d, Dm::constructor_1());
    }));
    t_15(FnPtr::<fn()>::new(|| unsafe {
        let mut p: *mut X = libcc2rs::leak_array(Box::leak(Box::new({
            let mut __v: [X; 3] = ZeroInitialization::zero_init();
            {
                let mut _elements = ::libcc2rs::ElementsGuard::new({
                    let __first = &raw mut (*&raw mut __v)[0];
                    move |__i| {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i)));
                    }
                });
                X::constructor_1(&raw mut (*&raw mut __v)[0], 1);
                _elements.constructed();
                X::constructor_1(&raw mut (*&raw mut __v)[1], 2);
                _elements.constructed();
                X::constructor_1(&raw mut (*&raw mut __v)[2], 3);
                _elements.constructed();
            };
            __v
        })));
        {
            let __p = p;
            if !__p.is_null() {
                let __n = libcc2rs::take_array_length(__p);
                for __i in (0..__n).rev() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
                }
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(__p, __n)))
            }
        };
    }));
    t_16(FnPtr::<fn()>::new(|| unsafe {
        object!(p, std_unique_ptr_Mem__std_default_delete_Mem__, |p| {
            make_unique_0(p)
        });
    }));
    t_17(FnPtr::<fn()>::new(|| unsafe {
        object!(v, CxxVector<X>, |v| Constructor::construct(v, ()));
        throwing_vector_reserve_19(LvalueRef::bind(&mut v), 4_usize);
        &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), (<RvalueRef<i32>>::bind(&mut (1)),));
        &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), (<RvalueRef<i32>>::bind(&mut (2)),));
        &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), (<RvalueRef<i32>>::bind(&mut (3)),));
    }));
    t_18(FnPtr::<fn()>::new(|| unsafe {
        object!(x, X::constructor_1(5));
        let mut l: FnPtr<fn() -> i32> = lambda!(
            {
                #[copy_constructor(X::constructor_2)]
                let x: X = {
                    let mut __v: X = ZeroInitialization::zero_init();
                    X::constructor_2(&raw mut __v, LvalueRef::bind(&x));
                    __v
                };
            },
            || -> i32 {
                return x.i;
            }
        );
        let _dtor_l = DestroyGuard::new(&raw mut l);
        libc::printf(c"%d".as_ptr() as *const libc::c_char, l.call());
    }));
    return 0;
}
pub unsafe fn allocator_max_size_20(_a0: LvalueRef<Const<CxxAllocator<X>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<X>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<X>() as u64) as usize;
}
pub unsafe fn allocator_construct_21(
    _a0: LvalueRef<CxxAllocator<X>>,
    mut object: *mut X,
    args: RvalueRef<X>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<X>;
    let args = args.as_ptr() as *mut X;
    {
        let __p: *mut X = (object as *mut ::libc::c_void).cast();
        X::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<X>>,
    mut object: *mut X,
    args: LvalueRef<Const<X>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<X>;
    let args = args.as_ptr() as *const X;
    {
        let __p: *mut X = (object as *mut ::libc::c_void).cast();
        X::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_destroy_23(_a0: LvalueRef<CxxAllocator<X>>, mut object: *mut X) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<X>;
    <X as Destructible>::destroy(LvalueRef::bind(&raw mut (*object)));
}
pub unsafe fn throwing_allocator_allocate_24(
    self_: LvalueRef<CxxAllocator<X>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut X {
    let self_ = self_.as_ptr() as *mut CxxAllocator<X>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<X>() as u64)
            as usize)
    {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_array_new_length =
                    Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                std_bad_array_new_length::constructor_1(__p);
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_bad_alloc)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
    if (n) > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<X>() as u64) as usize)
    {
        throwing___throw_bad_alloc_25();
    }
    return <CxxAllocator<X> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_length_error_26(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_length_error = Box::leak(Box::new(<std_length_error>::zero_init()));
            std_length_error::constructor_2(__p, what);
            __p
        },
        "std::length_error",
        [
            ("St12length_error", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_alloc_25() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_alloc = Box::leak(Box::new(<std_bad_alloc>::zero_init()));
            std_bad_alloc::constructor_1(__p);
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn check_memory_of_vector_27(mut n: usize) {
    if (n) > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<X>() as u64) as usize)
    {
        throwing___throw_bad_alloc_25();
    }
}
pub unsafe fn throwing_vector_reserve_19(self_: LvalueRef<CxxVector<X>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut CxxVector<X>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_26(c"vector::reserve".as_ptr());
    }
    check_memory_of_vector_27(n);
    CxxVector::reserve((self_).bind_lvalue(), n);
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker> for X {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut i32;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            X::constructor_1(__p, *args);
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for X {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        X::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for X {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        X::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl MoveAssignable for std_unique_ptr_Mem__std_default_delete_Mem__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Mem__std_default_delete_Mem__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
