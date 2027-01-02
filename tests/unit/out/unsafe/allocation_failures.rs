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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Big {
    pub x: [i64; 4],
}
pub unsafe fn run_1(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_2(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_3(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_4(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_5(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_6(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_7(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_8(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_9(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_10(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_11(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_12(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_13(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_14(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn run_15(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["St12length_error", "St9bad_alloc"], || unsafe {
        f.call();
        libc::printf(c"%s none\n".as_ptr() as *const libc::c_char, name);
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_length_error>("St12length_error") {
                let e: *const std_length_error = __thrown;
                libc::printf(
                    c"%s length %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_logic_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                let e: *const std_bad_alloc = __thrown;
                libc::printf(
                    c"%s alloc %s\n".as_ptr() as *const libc::c_char,
                    name,
                    std_bad_alloc::what_virtual(LvalueRef::bind(&raw const (*e))),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn main() {
    let mut args: Vec<Vec<u8>> = std::env::args()
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();
    argv.push(::std::ptr::null_mut());
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, argv.as_mut_ptr()) as i32)
    }
}
unsafe fn main_0(mut argc: i32, mut _a1: *mut *mut libc::c_char) -> i32 {
    libc::setvbuf(c_stdout(), std::ptr::null_mut(), 2, 0_usize);
    let mut huge: usize =
        ::std::hint::black_box((((1_usize) << (61)) as usize).wrapping_mul(argc as usize));
    let mut n: usize = ::libcc2rs::volatile_load_unsafe(&mut huge);
    run_1(
        c"new".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                let mut p: *mut i32 = Box::leak(
                    (0..checked_array_size_16(*n))
                        .map(|_| 0_i32)
                        .collect::<Box<[i32]>>(),
                )
                .as_mut_ptr();
                libc::printf(
                    c"%p\n".as_ptr() as *const libc::c_char,
                    p as *mut ::libc::c_void,
                );
            }
        ),
    );
    run_2(
        c"opnew".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                let mut p: *mut ::libc::c_void = throwing_operator_New_17(*n);
                libc::printf(c"%p\n".as_ptr() as *const libc::c_char, p);
            }
        ),
    );
    run_3(
        c"nothrow".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                let mut p: *mut i32 = if ((*n).wrapping_div(4_usize)) < (35184372088832_usize) {
                    Box::leak(
                        (0..(*n).wrapping_div(4_usize))
                            .map(|_| 0_i32)
                            .collect::<Box<[i32]>>(),
                    )
                    .as_mut_ptr()
                } else {
                    std::ptr::null_mut()
                };
                libc::printf(
                    c"%d\n".as_ptr() as *const libc::c_char,
                    ((p).is_null()) as i32,
                );
            }
        ),
    );
    run_4(
        c"vector".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                object!(v, CxxVector<i32>, |v| Constructor::construct(v, ()));
                throwing_vector_resize_18(LvalueRef::bind(&mut v), (*n).wrapping_div(2_usize));
            }
        ),
    );
    run_5(
        c"vector2".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                object!(v, CxxVector<i32>, |v| {
                    temporary!(__tmp_0: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_0 = CxxAllocator::zero_init());
                        throwing_vector_construct_19(
                            v,
                            (*n).wrapping_div(2_usize),
                            LvalueRef::bind(&mut __tmp_0),
                        )
                    }
                });
            }
        ),
    );
    run_6(
        c"vector3".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                object!(v, CxxVector<i32>, |v| Constructor::construct(v, ()));
                throwing_vector_reserve_20(LvalueRef::bind(&mut v), (*n).wrapping_div(2_usize));
            }
        ),
    );
    run_7(
        c"vector4".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                object!(v, CxxVector<Big>, |v| Constructor::construct(v, ()));
                throwing_vector_resize_21(LvalueRef::bind(&mut v), *n);
            }
        ),
    );
    run_8(
        c"vector5".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                object!(v, CxxVector<Big>, |v| {
                    temporary!(__tmp_1: CxxAllocator<Big> = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_1 = CxxAllocator::zero_init());
                        throwing_vector_construct_22(v, *n, LvalueRef::bind(&mut __tmp_1))
                    }
                });
            }
        ),
    );
    run_9(
        c"vector6".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                object!(v, CxxVector<Big>, |v| Constructor::construct(v, ()));
                throwing_vector_reserve_23(LvalueRef::bind(&mut v), *n);
            }
        ),
    );
    run_10(
        c"string".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                let mut v: Vec<libc::c_char> = vec![0];
                let _dtor_v = DestroyGuard::new(&raw mut v);
                throwing_basic_string_resize_24(LvalueRef::bind(&mut v), *n);
            }
        ),
    );
    run_11(
        c"string2".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                object!(v, Vec<libc::c_char>, |v| {
                    temporary!(__tmp_2: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_2 = CxxAllocator::zero_init());
                        throwing_basic_string_construct_25(
                            v,
                            *n,
                            'a' as libc::c_char,
                            LvalueRef::bind(&mut __tmp_2),
                        )
                    }
                });
            }
        ),
    );
    run_12(
        c"string3".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                let mut v: Vec<libc::c_char> = vec![0];
                let _dtor_v = DestroyGuard::new(&raw mut v);
                throwing_basic_string_reserve_26(LvalueRef::bind(&mut v), *n);
            }
        ),
    );
    run_13(
        c"alloc".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                let mut a: CxxAllocator<i32> = CxxAllocator::zero_init();
                let _dtor_a = DestroyGuard::new(&raw mut a);
                throwing_allocator_allocate_27(
                    LvalueRef::bind(&mut a),
                    (*n).wrapping_div(2_usize),
                    std::ptr::null(),
                );
            }
        ),
    );
    run_14(
        c"nothrow2".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                let mut p: *mut Big =
                    if ((*n).wrapping_div(((1_usize) << (58)) as usize)) < (4398046511104_usize) {
                        Box::leak(
                            (0..(*n).wrapping_div(((1_usize) << (58)) as usize))
                                .map(|_| <Big>::default())
                                .collect::<Box<[Big]>>(),
                        )
                        .as_mut_ptr()
                    } else {
                        std::ptr::null_mut()
                    };
                libc::printf(
                    c"%d\n".as_ptr() as *const libc::c_char,
                    ((p).is_null()) as i32,
                );
                {
                    let __p = p;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                            __p,
                            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                                / ::std::mem::size_of::<Big>(),
                        )))
                    }
                };
            }
        ),
    );
    run_15(
        c"malloc".as_ptr(),
        lambda!(
            {
                let n: *mut usize = &mut n;
            },
            || {
                let mut p: *mut ::libc::c_void = c_malloc(*n);
                libc::printf(
                    c"%d\n".as_ptr() as *const libc::c_char,
                    ((p).is_null()) as i32,
                );
            }
        ),
    );
    0
}
pub unsafe fn allocator_max_size_28(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_29(_a0: LvalueRef<Const<CxxAllocator<Big>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Big>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Big>() as u64) as usize;
}
pub unsafe fn allocator_construct_30(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_construct_31(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_32(_a0: LvalueRef<CxxAllocator<Big>>, mut object: *mut Big) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Big>;
    {
        let __p: *mut Big = (object as *mut ::libc::c_void).cast();
        (__p).write(<Big>::default());
        __p
    };
}
pub unsafe fn allocator_construct_33(
    _a0: LvalueRef<CxxAllocator<Big>>,
    mut object: *mut Big,
    args: RvalueRef<Big>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Big>;
    let args = args.as_ptr() as *mut Big;
    {
        let __p: *mut Big = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_34(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_35(_a0: LvalueRef<CxxAllocator<Big>>, mut object: *mut Big) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Big>;
}
pub unsafe fn throwing_allocator_allocate_27(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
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
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize)
    {
        throwing___throw_bad_alloc_36();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_37(
    self_: LvalueRef<CxxAllocator<Big>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Big {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Big>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<Big>() as u64)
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
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<Big>() as u64) as usize)
    {
        throwing___throw_bad_alloc_36();
    }
    return <CxxAllocator<Big> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_length_error_38(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_36() {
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
pub unsafe fn throwing___throw_bad_array_new_length_39() {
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
pub unsafe fn checked_array_size_16(mut n: usize) -> usize {
    if (n) > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize)
    {
        throwing___throw_bad_array_new_length_39();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64)) >> (47)) != (0_u64) {
        throwing___throw_bad_alloc_36();
    }
    return n;
}
pub unsafe fn throwing_operator_New_17(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_40();
        if (handler).is_none() {
            throwing___throw_bad_alloc_36();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn basic_string_max_size_41(_a0: LvalueRef<Const<Vec<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const Vec<libc::c_char>;
    return ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as u64)
        .wrapping_sub(1_u64) as usize;
}
pub unsafe fn check_memory_of_string_42(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_36();
    }
}
pub unsafe fn throwing_basic_string_construct_25(
    __return: *mut Vec<libc::c_char>,
    mut n: usize,
    mut c: libc::c_char,
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    if (n)
        >= ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize)
    {
        throwing___throw_length_error_38(c"basic_string::_M_create".as_ptr());
    }
    check_memory_of_string_42(n);
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn throwing_basic_string_resize_24(self_: LvalueRef<Vec<libc::c_char>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    if (n) > (basic_string_max_size_41(LvalueRef::bind(self_)) as usize) {
        throwing___throw_length_error_38(c"basic_string::_M_replace_aux".as_ptr());
    }
    check_memory_of_string_42(n);
    {
        let mut __tmp_3 = { n };
        (*self_).pop();
        (*self_).resize((__tmp_3) as usize, 0);
        (*self_).push(0)
    };
}
pub unsafe fn throwing_basic_string_reserve_26(self_: LvalueRef<Vec<libc::c_char>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    if (n) > (basic_string_max_size_41(LvalueRef::bind(self_)) as usize) {
        throwing___throw_length_error_38(c"basic_string::_M_create".as_ptr());
    }
    check_memory_of_string_42(n);
    {
        let __capacity = (*self_).capacity().max(16) - 1;
        let __size = if (n) > __capacity {
            (n).max(2 * __capacity)
        } else {
            __capacity
        };
        (*self_).reserve_exact(__size + 1 - (*self_).len())
    };
}
pub unsafe fn check_memory_of_vector_43(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize)
    {
        throwing___throw_bad_alloc_36();
    }
}
pub unsafe fn check_memory_of_vector_44(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<Big>() as u64) as usize)
    {
        throwing___throw_bad_alloc_36();
    }
}
pub unsafe fn throwing_vector_reserve_20(self_: LvalueRef<CxxVector<i32>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_38(c"vector::reserve".as_ptr());
    }
    check_memory_of_vector_43(n);
    CxxVector::reserve((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_vector_reserve_23(self_: LvalueRef<CxxVector<Big>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut CxxVector<Big>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_38(c"vector::reserve".as_ptr());
    }
    check_memory_of_vector_44(n);
    CxxVector::reserve((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_vector_construct_19(
    __return: *mut CxxVector<i32>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
            as usize)
    {
        throwing___throw_length_error_38(
            c"cannot create std::vector larger than max_size()".as_ptr(),
        );
    }
    check_memory_of_vector_43(n);
    Constructor::construct(__return, (n,));
    return;
}
pub unsafe fn throwing_vector_construct_22(
    __return: *mut CxxVector<Big>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<Big>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Big>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<Big>() as u64)
            as usize)
    {
        throwing___throw_length_error_38(
            c"cannot create std::vector larger than max_size()".as_ptr(),
        );
    }
    check_memory_of_vector_44(n);
    Constructor::construct(__return, (n,));
    return;
}
pub unsafe fn throwing_vector_resize_18(self_: LvalueRef<CxxVector<i32>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_38(c"vector::_M_default_append".as_ptr());
    }
    check_memory_of_vector_43(n);
    CxxVector::resize((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_vector_resize_21(self_: LvalueRef<CxxVector<Big>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut CxxVector<Big>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_38(c"vector::_M_default_append".as_ptr());
    }
    check_memory_of_vector_44(n);
    CxxVector::resize((self_).bind_lvalue(), n);
}
pub unsafe fn current_new_handler_45() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_46)));
}
pub unsafe fn get_new_handler_40() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_45()).as_ptr() as *mut Option<unsafe fn()>);
}
static mut handler_46: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
impl Constructor<()> for Big {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Big {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
