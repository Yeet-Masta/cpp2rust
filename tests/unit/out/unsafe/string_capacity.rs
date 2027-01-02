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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        if (pos) > ((*this).size_) {
            throwing___throw_out_of_range_2(c"basic_string_view::substr".as_ptr());
        }
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if (n) < (((*this).size_).wrapping_sub(pos)) {
                    n
                } else {
                    ((*this).size_).wrapping_sub(pos)
                },
            );
            __v
        };
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_0 = 0 as libc::c_char);
                char_traits_eq_3(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_0),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_out_of_range {
    pub __base: std_logic_error,
}
impl std_out_of_range {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_out_of_range>(c"St12out_of_range"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range;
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
impl std_out_of_range {
    unsafe fn delete_virtual(__p: *mut std_out_of_range) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    unsafe fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = this.as_ptr() as *mut std_out_of_range;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_out_of_range>>) {
        let _a0 = _a0.as_ptr() as *const std_out_of_range;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = _a0.as_ptr() as *mut std_out_of_range;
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
}
impl Name {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).__base).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_2(this: *mut Self, a: LvalueRef<CxxAllocator<libc::c_char>>) {
        let a = a.as_ptr() as *mut CxxAllocator<libc::c_char>;
        (&raw mut (*this).__base).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_3(this: *mut Self, a: LvalueRef<Const<Vec<libc::c_char>>>) {
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).__base).write((*a).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_4(
        this: *mut Self,
        a_0: LvalueRef<Const<Vec<libc::c_char>>>,
        a_1: RvalueRef<i32>,
    ) {
        let a_0 = a_0.as_ptr() as *const Vec<libc::c_char>;
        let a_1 = a_1.as_ptr() as *mut i32;
        {
            temporary!(__tmp_1: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_1 = CxxAllocator::zero_init());
                basic_string_construct_5(
                    &raw mut (*this).__base,
                    LvalueRef::bind(a_0),
                    (*a_1) as usize,
                    LvalueRef::bind(&mut __tmp_1),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_5(
        this: *mut Self,
        a_0: LvalueRef<Const<Vec<libc::c_char>>>,
        a_1: RvalueRef<i32>,
        a_2: LvalueRef<CxxAllocator<libc::c_char>>,
    ) {
        let a_0 = a_0.as_ptr() as *const Vec<libc::c_char>;
        let a_1 = a_1.as_ptr() as *mut i32;
        let a_2 = a_2.as_ptr() as *mut CxxAllocator<libc::c_char>;
        basic_string_construct_5(
            &raw mut (*this).__base,
            LvalueRef::bind(a_0),
            (*a_1) as usize,
            LvalueRef::bind(a_2),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_6(
        this: *mut Self,
        a_0: LvalueRef<Const<Vec<libc::c_char>>>,
        a_1: RvalueRef<i32>,
        a_2: RvalueRef<i32>,
    ) {
        let a_0 = a_0.as_ptr() as *const Vec<libc::c_char>;
        let a_1 = a_1.as_ptr() as *mut i32;
        let a_2 = a_2.as_ptr() as *mut i32;
        {
            let _pos: usize = (*a_1) as usize;
            let _n: usize = (*a_2) as usize;
            basic_string_construct_6(&raw mut (*this).__base, LvalueRef::bind(a_0), _pos, _n)
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_7(
        this: *mut Self,
        a_0: LvalueRef<Const<Vec<libc::c_char>>>,
        a_1: RvalueRef<i32>,
        a_2: RvalueRef<i32>,
        a_3: LvalueRef<CxxAllocator<libc::c_char>>,
    ) {
        let a_0 = a_0.as_ptr() as *const Vec<libc::c_char>;
        let a_1 = a_1.as_ptr() as *mut i32;
        let a_2 = a_2.as_ptr() as *mut i32;
        let a_3 = a_3.as_ptr() as *mut CxxAllocator<libc::c_char>;
        {
            let _pos: usize = (*a_1) as usize;
            let _n: usize = (*a_2) as usize;
            basic_string_construct_7(
                &raw mut (*this).__base,
                LvalueRef::bind(a_0),
                _pos,
                _n,
                LvalueRef::bind(a_3),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_8(
        this: *mut Self,
        a_0: *const [libc::c_char; 9],
        a_1: RvalueRef<i32>,
    ) {
        let a_1 = a_1.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(
            std::slice::from_raw_parts((*a_0).as_ptr(), (*a_1) as usize)
                .to_vec()
                .iter()
                .copied()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_9(
        this: *mut Self,
        a_0: *const [libc::c_char; 9],
        a_1: RvalueRef<i32>,
        a_2: LvalueRef<CxxAllocator<libc::c_char>>,
    ) {
        let a_1 = a_1.as_ptr() as *mut i32;
        let a_2 = a_2.as_ptr() as *mut CxxAllocator<libc::c_char>;
        (&raw mut (*this).__base).write(
            std::slice::from_raw_parts((*a_0).as_ptr(), (*a_1) as usize)
                .to_vec()
                .iter()
                .copied()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_10(
        this: *mut Self,
        a_0: *const [libc::c_char; 9],
        a_1: LvalueRef<CxxAllocator<libc::c_char>>,
    ) {
        let a_1 = a_1.as_ptr() as *mut CxxAllocator<libc::c_char>;
        (&raw mut (*this).__base).write({
            let mut __tmp_2 = { (*a_0).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_2,
                (0..).take_while(|&i| *(__tmp_2).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_11(
        this: *mut Self,
        a_0: RvalueRef<i32>,
        a_1: RvalueRef<libc::c_char>,
    ) {
        let a_0 = a_0.as_ptr() as *mut i32;
        let a_1 = a_1.as_ptr() as *mut libc::c_char;
        {
            temporary!(__tmp_3: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_3 = CxxAllocator::zero_init());
                throwing_basic_string_construct_8(
                    &raw mut (*this).__base,
                    (*a_0) as usize,
                    *a_1,
                    LvalueRef::bind(&mut __tmp_3),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_12(
        this: *mut Self,
        a_0: RvalueRef<i32>,
        a_1: RvalueRef<libc::c_char>,
        a_2: LvalueRef<CxxAllocator<libc::c_char>>,
    ) {
        let a_0 = a_0.as_ptr() as *mut i32;
        let a_1 = a_1.as_ptr() as *mut libc::c_char;
        let a_2 = a_2.as_ptr() as *mut CxxAllocator<libc::c_char>;
        throwing_basic_string_construct_8(
            &raw mut (*this).__base,
            (*a_0) as usize,
            *a_1,
            LvalueRef::bind(a_2),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_13(
        this: *mut Self,
        a_0: RvalueRef<RandomAccessIterator<libc::c_char>>,
        a_1: RvalueRef<RandomAccessIterator<libc::c_char>>,
    ) {
        let a_0 = a_0.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let a_1 = a_1.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        {
            temporary!(__tmp_4: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_5: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_6: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_4,
                    Constructor::construct(&raw mut __tmp_4, ((a_0).bind_rvalue(),))
                );
                temporary!(
                    __tmp_5,
                    Constructor::construct(&raw mut __tmp_5, ((a_1).bind_rvalue(),))
                );
                temporary!(__tmp_6 = CxxAllocator::zero_init());
                basic_string_construct_9(
                    &raw mut (*this).__base,
                    ParameterObject::bind(&mut __tmp_4),
                    ParameterObject::bind(&mut __tmp_5),
                    LvalueRef::bind(&mut __tmp_6),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_14(
        this: *mut Self,
        a_0: RvalueRef<RandomAccessIterator<libc::c_char>>,
        a_1: RvalueRef<RandomAccessIterator<libc::c_char>>,
        a_2: LvalueRef<CxxAllocator<libc::c_char>>,
    ) {
        let a_0 = a_0.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let a_1 = a_1.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let a_2 = a_2.as_ptr() as *mut CxxAllocator<libc::c_char>;
        {
            temporary!(__tmp_7: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_8: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_7,
                    Constructor::construct(&raw mut __tmp_7, ((a_0).bind_rvalue(),))
                );
                temporary!(
                    __tmp_8,
                    Constructor::construct(&raw mut __tmp_8, ((a_1).bind_rvalue(),))
                );
                basic_string_construct_9(
                    &raw mut (*this).__base,
                    ParameterObject::bind(&mut __tmp_7),
                    ParameterObject::bind(&mut __tmp_8),
                    LvalueRef::bind(a_2),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_15(
        this: *mut Self,
        a: RvalueRef<CxxInitializerList<libc::c_char>>,
    ) {
        let a = a.as_ptr() as *mut CxxInitializerList<libc::c_char>;
        {
            temporary!(__tmp_9: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_10: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_9 = (*a).clone());
                temporary!(__tmp_10 = CxxAllocator::zero_init());
                basic_string_construct_10(
                    &raw mut (*this).__base,
                    ParameterObject::bind(&mut __tmp_9),
                    LvalueRef::bind(&mut __tmp_10),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_16(
        this: *mut Self,
        a_0: RvalueRef<CxxInitializerList<libc::c_char>>,
        a_1: LvalueRef<CxxAllocator<libc::c_char>>,
    ) {
        let a_0 = a_0.as_ptr() as *mut CxxInitializerList<libc::c_char>;
        let a_1 = a_1.as_ptr() as *mut CxxAllocator<libc::c_char>;
        {
            temporary!(__tmp_11: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_11 = (*a_0).clone());
                basic_string_construct_10(
                    &raw mut (*this).__base,
                    ParameterObject::bind(&mut __tmp_11),
                    LvalueRef::bind(a_1),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_17(
        this: *mut Self,
        a_0: LvalueRef<Const<Vec<libc::c_char>>>,
        a_1: LvalueRef<CxxAllocator<libc::c_char>>,
    ) {
        let a_0 = a_0.as_ptr() as *const Vec<libc::c_char>;
        let a_1 = a_1.as_ptr() as *mut CxxAllocator<libc::c_char>;
        (&raw mut (*this).__base).write((*a_0).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_18(
        this: *mut Self,
        a: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) {
        let a = a.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        {
            temporary!(__tmp_12: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_12 = CxxAllocator::zero_init());
                basic_string_construct_11(
                    &raw mut (*this).__base,
                    LvalueRef::bind(a),
                    LvalueRef::bind(&mut __tmp_12),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_19(
        this: *mut Self,
        a_0: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        a_1: LvalueRef<CxxAllocator<libc::c_char>>,
    ) {
        let a_0 = a_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        let a_1 = a_1.as_ptr() as *mut CxxAllocator<libc::c_char>;
        basic_string_construct_11(
            &raw mut (*this).__base,
            LvalueRef::bind(a_0),
            LvalueRef::bind(a_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_20(
        this: *mut Self,
        a_0: *const [libc::c_char; 10],
        a_1: RvalueRef<i32>,
        a_2: RvalueRef<i32>,
    ) {
        let a_1 = a_1.as_ptr() as *mut i32;
        let a_2 = a_2.as_ptr() as *mut i32;
        {
            temporary!(__tmp_13: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _pos: usize = (*a_1) as usize;
                let _n: usize = (*a_2) as usize;
                temporary!(__tmp_13 = CxxAllocator::zero_init());
                basic_string_construct_12(
                    &raw mut (*this).__base,
                    a_0,
                    _pos,
                    _n,
                    LvalueRef::bind(&mut __tmp_13),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl Name {
    pub unsafe fn constructor_1_21(
        this: *mut Self,
        a_0: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        a_1: RvalueRef<i32>,
        a_2: RvalueRef<i32>,
        a_3: LvalueRef<CxxAllocator<libc::c_char>>,
    ) {
        let a_0 = a_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        let a_1 = a_1.as_ptr() as *mut i32;
        let a_2 = a_2.as_ptr() as *mut i32;
        let a_3 = a_3.as_ptr() as *mut CxxAllocator<libc::c_char>;
        {
            let _pos: usize = (*a_1) as usize;
            let _n: usize = (*a_2) as usize;
            basic_string_construct_13(
                &raw mut (*this).__base,
                LvalueRef::bind(a_0),
                _pos,
                _n,
                LvalueRef::bind(a_3),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Name {
    pub __base: Vec<libc::c_char>,
}
impl Name {
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Name>) {
        let _a0 = _a0.as_ptr() as *mut Name;
        (&raw mut (*this).__base).write(std::mem::replace(&mut (*_a0).__base, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
pub unsafe fn show_14() {
    let mut s: Vec<libc::c_char> = vec![0];
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(n, Name::construct_1());
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_15(a: LvalueRef<CxxAllocator<libc::c_char>>) {
    let a = a.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let mut s: Vec<libc::c_char> = vec![0];
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(n, Name::constructor_1_2(LvalueRef::bind(a)));
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_16(a: LvalueRef<Const<Vec<libc::c_char>>>) {
    let a = a.as_ptr() as *const Vec<libc::c_char>;
    let mut s: Vec<libc::c_char> = (*a).clone();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(n, Name::constructor_1_3(LvalueRef::bind(a)));
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_17(a_0: LvalueRef<Const<Vec<libc::c_char>>>, a_1: RvalueRef<i32>) {
    let a_0 = a_0.as_ptr() as *const Vec<libc::c_char>;
    let a_1 = a_1.as_ptr() as *mut i32;
    object!(s, Vec<libc::c_char>, |s| {
        temporary!(__tmp_14: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_14 = CxxAllocator::zero_init());
            basic_string_construct_5(
                s,
                LvalueRef::bind(a_0),
                (*a_1) as usize,
                LvalueRef::bind(&mut __tmp_14),
            )
        }
    });
    object!(
        n,
        Name::constructor_1_4(LvalueRef::bind(a_0), RvalueRef::bind(a_1))
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_18(
    a_0: LvalueRef<Const<Vec<libc::c_char>>>,
    a_1: RvalueRef<i32>,
    a_2: LvalueRef<CxxAllocator<libc::c_char>>,
) {
    let a_0 = a_0.as_ptr() as *const Vec<libc::c_char>;
    let a_1 = a_1.as_ptr() as *mut i32;
    let a_2 = a_2.as_ptr() as *mut CxxAllocator<libc::c_char>;
    object!(s, Vec<libc::c_char>, |s| basic_string_construct_5(
        s,
        LvalueRef::bind(a_0),
        (*a_1) as usize,
        LvalueRef::bind(a_2),
    ));
    object!(
        n,
        Name::constructor_1_5(
            LvalueRef::bind(a_0),
            RvalueRef::bind(a_1),
            LvalueRef::bind(a_2)
        )
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_19(
    a_0: LvalueRef<Const<Vec<libc::c_char>>>,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
) {
    let a_0 = a_0.as_ptr() as *const Vec<libc::c_char>;
    let a_1 = a_1.as_ptr() as *mut i32;
    let a_2 = a_2.as_ptr() as *mut i32;
    object!(s, Vec<libc::c_char>, |s| ({
        let _pos: usize = (*a_1) as usize;
        let _n: usize = (*a_2) as usize;
        basic_string_construct_6(s, LvalueRef::bind(a_0), _pos, _n)
    }));
    object!(
        n,
        Name::constructor_1_6(
            LvalueRef::bind(a_0),
            RvalueRef::bind(a_1),
            RvalueRef::bind(a_2)
        )
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_20(
    a_0: LvalueRef<Const<Vec<libc::c_char>>>,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
    a_3: LvalueRef<CxxAllocator<libc::c_char>>,
) {
    let a_0 = a_0.as_ptr() as *const Vec<libc::c_char>;
    let a_1 = a_1.as_ptr() as *mut i32;
    let a_2 = a_2.as_ptr() as *mut i32;
    let a_3 = a_3.as_ptr() as *mut CxxAllocator<libc::c_char>;
    object!(s, Vec<libc::c_char>, |s| ({
        let _pos: usize = (*a_1) as usize;
        let _n: usize = (*a_2) as usize;
        basic_string_construct_7(s, LvalueRef::bind(a_0), _pos, _n, LvalueRef::bind(a_3))
    }));
    object!(
        n,
        Name::constructor_1_7(
            LvalueRef::bind(a_0),
            RvalueRef::bind(a_1),
            RvalueRef::bind(a_2),
            LvalueRef::bind(a_3)
        )
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_21(a_0: *const [libc::c_char; 9], a_1: RvalueRef<i32>) {
    let a_1 = a_1.as_ptr() as *mut i32;
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts((*a_0).as_ptr(), (*a_1) as usize)
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(n, Name::constructor_1_8(a_0, RvalueRef::bind(a_1)));
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_22(
    a_0: *const [libc::c_char; 9],
    a_1: RvalueRef<i32>,
    a_2: LvalueRef<CxxAllocator<libc::c_char>>,
) {
    let a_1 = a_1.as_ptr() as *mut i32;
    let a_2 = a_2.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts((*a_0).as_ptr(), (*a_1) as usize)
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(
        n,
        Name::constructor_1_9(a_0, RvalueRef::bind(a_1), LvalueRef::bind(a_2))
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_23(a_0: *const [libc::c_char; 9], a_1: LvalueRef<CxxAllocator<libc::c_char>>) {
    let a_1 = a_1.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let mut s: Vec<libc::c_char> = {
        let mut __tmp_15 = { (*a_0).as_ptr() };
        std::slice::from_raw_parts(
            __tmp_15,
            (0..).take_while(|&i| *(__tmp_15).add(i) != 0).count() + 1,
        )
        .to_vec()
    };
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(n, Name::constructor_1_10(a_0, LvalueRef::bind(a_1)));
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_24(a_0: RvalueRef<i32>, a_1: RvalueRef<libc::c_char>) {
    let a_0 = a_0.as_ptr() as *mut i32;
    let a_1 = a_1.as_ptr() as *mut libc::c_char;
    object!(s, Vec<libc::c_char>, |s| {
        temporary!(__tmp_16: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_16 = CxxAllocator::zero_init());
            throwing_basic_string_construct_8(
                s,
                (*a_0) as usize,
                *a_1,
                LvalueRef::bind(&mut __tmp_16),
            )
        }
    });
    object!(
        n,
        Name::constructor_1_11(RvalueRef::bind(a_0), RvalueRef::bind(a_1))
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_25(
    a_0: RvalueRef<i32>,
    a_1: RvalueRef<libc::c_char>,
    a_2: LvalueRef<CxxAllocator<libc::c_char>>,
) {
    let a_0 = a_0.as_ptr() as *mut i32;
    let a_1 = a_1.as_ptr() as *mut libc::c_char;
    let a_2 = a_2.as_ptr() as *mut CxxAllocator<libc::c_char>;
    object!(s, Vec<libc::c_char>, |s| throwing_basic_string_construct_8(
        s,
        (*a_0) as usize,
        *a_1,
        LvalueRef::bind(a_2),
    ));
    object!(
        n,
        Name::constructor_1_12(
            RvalueRef::bind(a_0),
            RvalueRef::bind(a_1),
            LvalueRef::bind(a_2)
        )
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_26(
    a_0: RvalueRef<RandomAccessIterator<libc::c_char>>,
    a_1: RvalueRef<RandomAccessIterator<libc::c_char>>,
) {
    let a_0 = a_0.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let a_1 = a_1.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    object!(s, Vec<libc::c_char>, |s| {
        temporary!(__tmp_17: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_17,
                Constructor::construct(&raw mut __tmp_17, ((a_0).bind_rvalue(),))
            );
            temporary!(
                __tmp_18,
                Constructor::construct(&raw mut __tmp_18, ((a_1).bind_rvalue(),))
            );
            temporary!(__tmp_19 = CxxAllocator::zero_init());
            basic_string_construct_9(
                s,
                ParameterObject::bind(&mut __tmp_17),
                ParameterObject::bind(&mut __tmp_18),
                LvalueRef::bind(&mut __tmp_19),
            )
        }
    });
    object!(
        n,
        Name::constructor_1_13(RvalueRef::bind(a_0), RvalueRef::bind(a_1))
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_27(
    a_0: RvalueRef<RandomAccessIterator<libc::c_char>>,
    a_1: RvalueRef<RandomAccessIterator<libc::c_char>>,
    a_2: LvalueRef<CxxAllocator<libc::c_char>>,
) {
    let a_0 = a_0.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let a_1 = a_1.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let a_2 = a_2.as_ptr() as *mut CxxAllocator<libc::c_char>;
    object!(s, Vec<libc::c_char>, |s| {
        temporary!(__tmp_20: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_20,
                Constructor::construct(&raw mut __tmp_20, ((a_0).bind_rvalue(),))
            );
            temporary!(
                __tmp_21,
                Constructor::construct(&raw mut __tmp_21, ((a_1).bind_rvalue(),))
            );
            basic_string_construct_9(
                s,
                ParameterObject::bind(&mut __tmp_20),
                ParameterObject::bind(&mut __tmp_21),
                LvalueRef::bind(a_2),
            )
        }
    });
    object!(
        n,
        Name::constructor_1_14(
            RvalueRef::bind(a_0),
            RvalueRef::bind(a_1),
            LvalueRef::bind(a_2)
        )
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_28(a: RvalueRef<CxxInitializerList<libc::c_char>>) {
    let a = a.as_ptr() as *mut CxxInitializerList<libc::c_char>;
    object!(s, Vec<libc::c_char>, |s| {
        temporary!(__tmp_22: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_22 = (*a).clone());
            temporary!(__tmp_23 = CxxAllocator::zero_init());
            basic_string_construct_10(
                s,
                ParameterObject::bind(&mut __tmp_22),
                LvalueRef::bind(&mut __tmp_23),
            )
        }
    });
    object!(n, Name::constructor_1_15(RvalueRef::bind(a)));
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_29(
    a_0: RvalueRef<CxxInitializerList<libc::c_char>>,
    a_1: LvalueRef<CxxAllocator<libc::c_char>>,
) {
    let a_0 = a_0.as_ptr() as *mut CxxInitializerList<libc::c_char>;
    let a_1 = a_1.as_ptr() as *mut CxxAllocator<libc::c_char>;
    object!(s, Vec<libc::c_char>, |s| {
        temporary!(__tmp_24: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_24 = (*a_0).clone());
            basic_string_construct_10(
                s,
                ParameterObject::bind(&mut __tmp_24),
                LvalueRef::bind(a_1),
            )
        }
    });
    object!(
        n,
        Name::constructor_1_16(RvalueRef::bind(a_0), LvalueRef::bind(a_1))
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_30(
    a_0: LvalueRef<Const<Vec<libc::c_char>>>,
    a_1: LvalueRef<CxxAllocator<libc::c_char>>,
) {
    let a_0 = a_0.as_ptr() as *const Vec<libc::c_char>;
    let a_1 = a_1.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let mut s: Vec<libc::c_char> = (*a_0).clone();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    object!(
        n,
        Name::constructor_1_17(LvalueRef::bind(a_0), LvalueRef::bind(a_1))
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_31(a: RvalueRef<std_basic_string_view_char__std_char_traits_char__>) {
    let a = a.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    object!(s, Vec<libc::c_char>, |s| {
        temporary!(__tmp_25: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_25 = CxxAllocator::zero_init());
            basic_string_construct_11(s, LvalueRef::bind(a), LvalueRef::bind(&mut __tmp_25))
        }
    });
    object!(n, Name::constructor_1_18(RvalueRef::bind(a)));
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_32(
    a_0: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    a_1: LvalueRef<CxxAllocator<libc::c_char>>,
) {
    let a_0 = a_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let a_1 = a_1.as_ptr() as *mut CxxAllocator<libc::c_char>;
    object!(s, Vec<libc::c_char>, |s| basic_string_construct_11(
        s,
        LvalueRef::bind(a_0),
        LvalueRef::bind(a_1),
    ));
    object!(
        n,
        Name::constructor_1_19(RvalueRef::bind(a_0), LvalueRef::bind(a_1))
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_33(a_0: *const [libc::c_char; 10], a_1: RvalueRef<i32>, a_2: RvalueRef<i32>) {
    let a_1 = a_1.as_ptr() as *mut i32;
    let a_2 = a_2.as_ptr() as *mut i32;
    object!(s, Vec<libc::c_char>, |s| {
        temporary!(__tmp_26: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _pos: usize = (*a_1) as usize;
            let _n: usize = (*a_2) as usize;
            temporary!(__tmp_26 = CxxAllocator::zero_init());
            basic_string_construct_12(s, a_0, _pos, _n, LvalueRef::bind(&mut __tmp_26))
        }
    });
    object!(
        n,
        Name::constructor_1_20(a_0, RvalueRef::bind(a_1), RvalueRef::bind(a_2))
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub unsafe fn show_34(
    a_0: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    a_1: RvalueRef<i32>,
    a_2: RvalueRef<i32>,
    a_3: LvalueRef<CxxAllocator<libc::c_char>>,
) {
    let a_0 = a_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let a_1 = a_1.as_ptr() as *mut i32;
    let a_2 = a_2.as_ptr() as *mut i32;
    let a_3 = a_3.as_ptr() as *mut CxxAllocator<libc::c_char>;
    object!(s, Vec<libc::c_char>, |s| ({
        let _pos: usize = (*a_1) as usize;
        let _n: usize = (*a_2) as usize;
        basic_string_construct_13(s, LvalueRef::bind(a_0), _pos, _n, LvalueRef::bind(a_3))
    }));
    object!(
        n,
        Name::constructor_1_21(
            RvalueRef::bind(a_0),
            RvalueRef::bind(a_1),
            RvalueRef::bind(a_2),
            LvalueRef::bind(a_3)
        )
    );
    libc::printf(
        c"%s|%s\n".as_ptr() as *const libc::c_char,
        (s).as_ptr(),
        (n.__base).as_ptr(),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut alloc: CxxAllocator<libc::c_char> = CxxAllocator::zero_init();
    let _dtor_alloc = DestroyGuard::new(&raw mut alloc);
    let mut l: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"lvalue".as_ptr(),
        (0..)
            .take_while(|&i| *(c"lvalue".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_l = DestroyGuard::new(&raw mut l);
    show_14();
    show_15(LvalueRef::bind(&mut alloc));
    show_16(LvalueRef::bind(&l));
    {
        temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_27 = 2);
            show_17(LvalueRef::bind(&l), RvalueRef::bind(&mut __tmp_27))
        }
    };
    {
        temporary!(__tmp_28: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_28 = 2);
            show_18(
                LvalueRef::bind(&l),
                RvalueRef::bind(&mut __tmp_28),
                LvalueRef::bind(&mut alloc),
            )
        }
    };
    {
        temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_30: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_29 = 2);
            temporary!(__tmp_30 = 3);
            show_19(
                LvalueRef::bind(&l),
                RvalueRef::bind(&mut __tmp_29),
                RvalueRef::bind(&mut __tmp_30),
            )
        }
    };
    {
        temporary!(__tmp_31: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_32: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_31 = 2);
            temporary!(__tmp_32 = 3);
            show_20(
                LvalueRef::bind(&l),
                RvalueRef::bind(&mut __tmp_31),
                RvalueRef::bind(&mut __tmp_32),
                LvalueRef::bind(&mut alloc),
            )
        }
    };
    {
        temporary!(__tmp_33: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_33 = 4);
            show_21(
                &std::mem::transmute(*b"C string\0"),
                RvalueRef::bind(&mut __tmp_33),
            )
        }
    };
    {
        temporary!(__tmp_34: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_34 = 4);
            show_22(
                &std::mem::transmute(*b"C string\0"),
                RvalueRef::bind(&mut __tmp_34),
                LvalueRef::bind(&mut alloc),
            )
        }
    };
    show_23(
        &std::mem::transmute(*b"C string\0"),
        LvalueRef::bind(&mut alloc),
    );
    {
        temporary!(__tmp_35: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_36: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_35 = 5);
            temporary!(__tmp_36 = 'x' as libc::c_char);
            show_24(
                RvalueRef::bind(&mut __tmp_35),
                RvalueRef::bind(&mut __tmp_36),
            )
        }
    };
    {
        temporary!(__tmp_37: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_38: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_37 = 5);
            temporary!(__tmp_38 = 'x' as libc::c_char);
            show_25(
                RvalueRef::bind(&mut __tmp_37),
                RvalueRef::bind(&mut __tmp_38),
                LvalueRef::bind(&mut alloc),
            )
        }
    };
    {
        temporary!(__tmp_39: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_39 = RandomAccessIterator::Vec((l).as_ptr().cast_mut()));
            temporary!(
                __tmp_40 = RandomAccessIterator::Vec((l).as_ptr().add((l).len() - 1).cast_mut())
            );
            show_26(
                RvalueRef::bind(&mut __tmp_39),
                RvalueRef::bind(&mut __tmp_40),
            )
        }
    };
    {
        temporary!(__tmp_41: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_41 = RandomAccessIterator::Vec((l).as_ptr().cast_mut()));
            temporary!(
                __tmp_42 = RandomAccessIterator::Vec((l).as_ptr().add((l).len() - 1).cast_mut())
            );
            show_27(
                RvalueRef::bind(&mut __tmp_41),
                RvalueRef::bind(&mut __tmp_42),
                LvalueRef::bind(&mut alloc),
            )
        }
    };
    {
        temporary!(__tmp_44: [ libc::c_char ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_43: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_43 = CxxInitializerList::new(
                    temporary!(__tmp_44 = ['a' as libc::c_char, 'b' as libc::c_char,])
                        as *const libc::c_char,
                    2
                )
            );
            show_28(RvalueRef::bind(&mut __tmp_43))
        }
    };
    {
        temporary!(__tmp_46: [ libc::c_char ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_45: CxxInitializerList<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_45 = CxxInitializerList::new(
                    temporary!(__tmp_46 = ['a' as libc::c_char, 'b' as libc::c_char,])
                        as *const libc::c_char,
                    2
                )
            );
            show_29(RvalueRef::bind(&mut __tmp_45), LvalueRef::bind(&mut alloc))
        }
    };
    show_30(LvalueRef::bind(&l), LvalueRef::bind(&mut alloc));
    {
        temporary!(__tmp_47: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_47,
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __tmp_47,
                    c"view".as_ptr()
                )
            );
            show_31(RvalueRef::bind(&mut __tmp_47))
        }
    };
    {
        temporary!(__tmp_48: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_48,
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __tmp_48,
                    c"view".as_ptr()
                )
            );
            show_32(RvalueRef::bind(&mut __tmp_48), LvalueRef::bind(&mut alloc))
        }
    };
    {
        temporary!(__tmp_49: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_50: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_49 = 3);
            temporary!(__tmp_50 = 6);
            show_33(
                &std::mem::transmute(*b"substring\0"),
                RvalueRef::bind(&mut __tmp_49),
                RvalueRef::bind(&mut __tmp_50),
            )
        }
    };
    {
        temporary!(__tmp_51: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_52: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_51,
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __tmp_51,
                    c"substring".as_ptr()
                )
            );
            temporary!(__tmp_52 = 3);
            temporary!(__tmp_53 = 6);
            show_34(
                RvalueRef::bind(&mut __tmp_51),
                RvalueRef::bind(&mut __tmp_52),
                RvalueRef::bind(&mut __tmp_53),
                LvalueRef::bind(&mut alloc),
            )
        }
    };
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || unsafe {
        object!(s, Vec<libc::c_char>, |s| {
            temporary!(__tmp_54: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_54 = CxxAllocator::zero_init());
                basic_string_construct_35(
                    s,
                    &std::mem::transmute(*b"abc\0"),
                    5_usize,
                    1_usize,
                    LvalueRef::bind(&mut __tmp_54),
                )
            }
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_out_of_range>("St12out_of_range") {
                libc::puts(c"range".as_ptr());
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let mut r: Vec<libc::c_char> = vec![0];
    let _dtor_r = DestroyGuard::new(&raw mut r);
    throwing_basic_string_reserve_36(LvalueRef::bind(&mut r), 100_usize);
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((r).capacity().max(16) - 1) >= (100_usize)) as i32,
    );
    {
        let mut __s =
            ::std::slice::from_raw_parts(c"abc".as_ptr(), libc::strlen(c"abc".as_ptr())).to_vec();
        __s.push(0);
        (r) = __s;
    };
    (r).shrink_to_fit();
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((r).capacity().max(16) - 1) < (100_usize)) as i32,
    );
    0
}
pub unsafe fn throwing___throw_length_error_37(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_out_of_range_2(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_out_of_range = Box::leak(Box::new(<std_out_of_range>::zero_init()));
            std_out_of_range::constructor_2(__p, what);
            __p
        },
        "std::out_of_range",
        [
            ("St12out_of_range", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_alloc_38() {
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
pub unsafe fn basic_string_construct_5(
    __return: *mut Vec<libc::c_char>,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    if (pos) > ((*other).len() - 1) {
        throwing___throw_out_of_range_2(c"basic_string::basic_string".as_ptr());
    }
    __return.write(
        std::slice::from_raw_parts(
            (*other).as_ptr().offset((pos) as isize),
            (((*other).len() - 1) as u64).wrapping_sub(pos as u64) as usize,
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_construct_6(
    __return: *mut Vec<libc::c_char>,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
) {
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    if (pos) > ((*other).len() - 1) {
        throwing___throw_out_of_range_2(c"basic_string::basic_string".as_ptr());
    }
    __return .write ( { temporary!(__tmp_56: u64 = ZeroInitialization::zero_init());std::slice::from_raw_parts( (  * other   ).as_ptr() . offset ( ( pos ) as isize )  ,    ( { temporary!(__tmp_56 =   n as u64   );   * match ( & mut ((   ((  * other   ).len() - 1) as u64   ) . wrapping_sub (   pos as u64   ) ) as *const u64  ,) { (__tmp_55,) => { {let __a: *const _ =  & mut __tmp_56 ; let __b: *const _ =  __tmp_55  ; if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} } }    } ) as usize    ).to_vec().iter().copied().chain(std::iter::once(0)).collect::<Vec<_>>() } ) ;
    return;
}
pub unsafe fn basic_string_construct_12(
    __return: *mut Vec<libc::c_char>,
    view: *const [libc::c_char; 10],
    mut pos: usize,
    mut n: usize,
    _a3: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a3 = _a3.as_ptr() as *const CxxAllocator<libc::c_char>;
    object!(
        chars,
        std_basic_string_view_char__std_char_traits_char__::constructor_4((*view).as_ptr())
    );
    if (pos)
        > (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
            &raw const chars,
        )))
    {
        throwing___throw_out_of_range_2(c"basic_string::basic_string".as_ptr());
    }
    __return.write({
        temporary!(__tmp_58: u64 = ZeroInitialization::zero_init());
        std::slice::from_raw_parts(
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const chars,
            ))
            .offset((pos) as isize),
            ({
                temporary!(__tmp_58 = n as u64);
                *match (
                    &mut ((std_basic_string_view_char__std_char_traits_char__::size(
                        LvalueRef::bind(&raw const chars),
                    ) as u64)
                        .wrapping_sub(pos as u64)) as *const u64,
                ) {
                    (__tmp_57,) => {
                        let __a: *const _ = &mut __tmp_58;
                        let __b: *const _ = __tmp_57;
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    }
                }
            }) as usize,
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>()
    });
    return;
}
pub unsafe fn basic_string_construct_35(
    __return: *mut Vec<libc::c_char>,
    view: *const [libc::c_char; 4],
    mut pos: usize,
    mut n: usize,
    _a3: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a3 = _a3.as_ptr() as *const CxxAllocator<libc::c_char>;
    object!(
        chars,
        std_basic_string_view_char__std_char_traits_char__::constructor_4((*view).as_ptr())
    );
    if (pos)
        > (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
            &raw const chars,
        )))
    {
        throwing___throw_out_of_range_2(c"basic_string::basic_string".as_ptr());
    }
    __return.write({
        temporary!(__tmp_60: u64 = ZeroInitialization::zero_init());
        std::slice::from_raw_parts(
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const chars,
            ))
            .offset((pos) as isize),
            ({
                temporary!(__tmp_60 = n as u64);
                *match (
                    &mut ((std_basic_string_view_char__std_char_traits_char__::size(
                        LvalueRef::bind(&raw const chars),
                    ) as u64)
                        .wrapping_sub(pos as u64)) as *const u64,
                ) {
                    (__tmp_59,) => {
                        let __a: *const _ = &mut __tmp_60;
                        let __b: *const _ = __tmp_59;
                        if LessThanComparable::is_less(
                            __b.bind_lvalue_const(),
                            __a.bind_lvalue_const(),
                        ) {
                            __b
                        } else {
                            __a
                        }
                    }
                }
            }) as usize,
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>()
    });
    return;
}
pub unsafe fn basic_string_construct_9(
    __return: *mut Vec<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __tmp_61 = {
                    *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *const libc::c_char)
                };
                (string).pop();
                (string).push(__tmp_61);
                (string).push(0)
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_construct_10(
    __return: *mut Vec<libc::c_char>,
    list: ParameterObject<CxxInitializerList<libc::c_char>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let list = list.as_ptr() as *mut CxxInitializerList<libc::c_char>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<libc::c_char>;
    __return.write(
        std::slice::from_raw_parts((*list).begin(), (*list).size())
            .to_vec()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_construct_7(
    __return: *mut Vec<libc::c_char>,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
    _a3: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    let _a3 = _a3.as_ptr() as *const CxxAllocator<libc::c_char>;
    basic_string_construct_6(__return, LvalueRef::bind(other), pos, n);
    return;
}
pub unsafe fn basic_string_max_size_39(_a0: LvalueRef<Const<Vec<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const Vec<libc::c_char>;
    return ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as u64)
        .wrapping_sub(1_u64) as usize;
}
pub unsafe fn basic_string_construct_11(
    __return: *mut Vec<libc::c_char>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<libc::c_char>;
    __return.write(
        std::slice::from_raw_parts(
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            )),
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            )),
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_construct_13(
    __return: *mut Vec<libc::c_char>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    mut pos: usize,
    mut n: usize,
    _a3: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    let _a3 = _a3.as_ptr() as *const CxxAllocator<libc::c_char>;
    {
        temporary!(__tmp_62: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_63: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_62 = std_basic_string_view_char__std_char_traits_char__::substr(
                    LvalueRef::bind(&raw const (*view)),
                    pos,
                    n,
                )
            );
            temporary!(__tmp_63 = CxxAllocator::zero_init());
            basic_string_construct_11(
                __return,
                LvalueRef::bind(&mut __tmp_62),
                LvalueRef::bind(&mut __tmp_63),
            )
        }
    };
    return;
}
pub unsafe fn char_traits_eq_3(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn check_memory_of_string_40(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_38();
    }
}
pub unsafe fn throwing_basic_string_construct_8(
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
        throwing___throw_length_error_37(c"basic_string::_M_create".as_ptr());
    }
    check_memory_of_string_40(n);
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn throwing_basic_string_reserve_36(self_: LvalueRef<Vec<libc::c_char>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    if (n) > (basic_string_max_size_39(LvalueRef::bind(self_)) as usize) {
        throwing___throw_length_error_37(c"basic_string::_M_create".as_ptr());
    }
    check_memory_of_string_40(n);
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
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
