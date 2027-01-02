#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_sentinel_t {
    __empty: EmptyObject,
}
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
#[is_three_way_comparable]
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    base_: *const i32,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char8_t_ptr_ {
    base_: *const u8,
}
impl std_reverse_iterator_const_char8_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char8_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u8;
    type Pointer = *const u8;
    type Reference = LvalueRef<Const<u8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char16_t_ptr_ {
    base_: *const u16,
}
impl std_reverse_iterator_const_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = *const u16;
    type Reference = LvalueRef<Const<u16>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char32_t_ptr_ {
    base_: *const u32,
}
impl std_reverse_iterator_const_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = *const u32;
    type Reference = LvalueRef<Const<u32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    base_: *mut i32,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_char16_t_ptr_ {
    base_: *mut u16,
}
impl std_reverse_iterator_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = *mut u16;
    type Reference = LvalueRef<u16>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_char32_t_ptr_ {
    base_: *mut u32,
}
impl std_reverse_iterator_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = *mut u32;
    type Reference = LvalueRef<u32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_char8_t_ptr_ {
    base_: *mut u8,
}
impl std_reverse_iterator_char8_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char8_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u8;
    type Pointer = *mut u8;
    type Reference = LvalueRef<u8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub static mut num_1: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_3: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1000000000 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__1000000000_ {
    __empty: EmptyObject,
}
pub static mut num_5: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1000000000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_6: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1000000000__1_ {
    __empty: EmptyObject,
}
pub static mut num_7: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((60_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_8: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_60__1_ {
    __empty: EmptyObject,
}
pub static mut num_9: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((3600_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_10: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_3600__1_ {
    __empty: EmptyObject,
}
pub static mut num_11: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((86400_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_12: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_86400__1_ {
    __empty: EmptyObject,
}
pub static mut num_13: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((3600000000000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_14: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_3600000000000__1_ {
    __empty: EmptyObject,
}
pub static mut num_15: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((60000000000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_16: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_60000000000__1_ {
    __empty: EmptyObject,
}
pub static mut __is_ratio_v_17: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_18: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_19: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_20: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_21: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_22: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_23: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_24: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_25: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_26: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_27: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_28: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_29: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_0: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_0 = duration_cast_30 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_1: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_1 = duration_cast_31 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_2: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_2 = duration_cast_32 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1000000000__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
        return (*this).count_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000000000__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1000000000__;
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_3: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_3 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
    pub unsafe fn min() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_4: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_4 = std_chrono_duration_values_long_::min()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_5: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_5 = duration_cast_33 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_6: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_6 = duration_cast_34 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_4_5(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_7: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_7 = duration_cast_35 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        return (*this).count_;
    }
    pub unsafe fn operator_inc_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1__;
        (*this).count_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_8: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_8 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
    pub unsafe fn min() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_9: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_9 = std_chrono_duration_values_long_::min()
                    )),
                );
                __v
            }
        };
    }
    pub unsafe fn max() -> std_chrono_duration_long__std_ratio_1__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_10: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_10 = std_chrono_duration_values_long_::max()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_11: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_60__1__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_11 = duration_cast_36 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_60__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_60__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_3600__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_3600__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
        return (*this).count_;
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i32>>) {
        let count = count.as_ptr() as *const i32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_2(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn constructor_3_3(this: *mut Self, count: LvalueRef<Const<u32>>) {
        let count = count.as_ptr() as *const u32;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_86400__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_86400__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        return (*this).count_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_86400__1__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_86400__1__;
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_86400__1__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_12: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_86400__1__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_86400__1__::constructor_3_2(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_12 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d =  d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__  ; (&raw mut (*this).since_epoch_).write(  * d   ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ; return ( * this ) . since_epoch_ ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d =  d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__  ; (&raw mut (*this).since_epoch_).write(  * d   ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this =  this.as_ptr() as *const std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ; return ( * this ) . since_epoch_ ;
} pub unsafe fn min ( ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { let _noexcept = ::libcc2rs::NoExcept::new(); return { temporary!(__tmp_13: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());{ let mut __v: std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init(); std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_13 = std_chrono_duration_long__std_ratio_1__1000000000__::min ( ) ) )) ;
__v } } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_values_long_ {
    __empty: EmptyObject,
}
impl std_chrono_duration_values_long_ {
    pub unsafe fn zero() -> i64 {
        return 0_i64;
    }
    pub unsafe fn max() -> i64 {
        return <i64>::MAX;
    }
    pub unsafe fn min() -> i64 {
        return -9223372036854775808 as i64;
    }
}
pub unsafe fn duration_cast_37(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_14: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_14 = if (1000000000 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1000000000 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((1000000000 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_30(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_15: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_15 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1000000000 as i64) as i64)
                    } else {
                        if (1000000000 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1000000000 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_36(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_60__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_16: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_60__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_60__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_16 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60 as i64) as i64)
                    } else {
                        if (60 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((60 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_33(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    return {
        temporary!(__tmp_17: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_17 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60 as i64) as i64)
                    } else {
                        if (60 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((60 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_34(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_86400__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_86400__1__;
    return {
        temporary!(__tmp_18: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_18 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((86400 as i64) as i64)
                    } else {
                        if (86400 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_86400__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_86400__1__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((86400 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_35(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_19: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_19 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((3600 as i64) as i64)
                    } else {
                        if (3600 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((3600 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_31(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_20: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_20 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((3600000000000 as i64) as i64)
                    } else {
                        if (3600000000000 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_3600__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((3600000000000 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_32(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    return {
        temporary!(__tmp_21: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_21 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((60000000000 as i64) as i64)
                    } else {
                        if (60000000000 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_60__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((60000000000 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_60__1__ {}
impl std_chrono_duration_long__std_ratio_3600__1__ {}
impl std_chrono_duration_long__std_ratio_3600__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
impl std_chrono_duration_long__std_ratio_86400__1__ {}
pub unsafe fn operator_add_38(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_23: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_24: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_22: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_22 =   ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_23, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_23, LvalueRef::bind(a )) ) ) ) ) , ) ) + ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_24 =   * b   ) ) ) ) , ) )   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_add_39(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_26: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_27: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_25: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_25 =   ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_26 =   * a   ) ) ) ) , ) ) + ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_27, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_27, LvalueRef::bind(b )) ) ) ) ) , ) )   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_40(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_29: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_30: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_28: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_28 =   ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_29 =   * a   ) ) ) ) , ) ) - ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_30, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_30, LvalueRef::bind(b )) ) ) ) ) , ) )   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_41(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_32: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_33: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_31: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_31 =   ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_32 =   * a   ) ) ) ) , ) ) - ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_33, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_3(&raw mut __tmp_33, LvalueRef::bind(b )) ) ) ) ) , ) )   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_42(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_35: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_36: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_34: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_34 = (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_35 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_36 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_eq_43(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__>>,
) -> bool {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_37: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_38: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        (std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
            &(*(temporary!(__tmp_37 = *a))),
        ))) == (std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
            &(*(temporary!(
                __tmp_38,
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_3(
                    &raw mut __tmp_38,
                    LvalueRef::bind(b)
                )
            ))),
        )))
    };
}
pub unsafe fn operator_cmp_44(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_60__1__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_60__1__;
    return {
        temporary!(__tmp_39: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_40: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(__tmp_39 = *a))),
            ))),
            &(std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_40,
                    std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_4(
                        &raw mut __tmp_40,
                        LvalueRef::bind(b)
                    )
                ))),
            ))),
        ))
    };
}pub unsafe fn operator_sub_45 ( t: LvalueRef<Const<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_3600__1__ >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let t =  t.as_ptr() as *const std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_3600__1__;
    return {
        temporary!(__tmp_42: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_41: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_41 =   { temporary!(__tmp_42 = std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); operator_sub_41 ( LvalueRef ::bind ( & mut __tmp_42 ) , LvalueRef ::bind ( d ) , ) }   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_46(
    a: LvalueRef<Const<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    return {
        temporary!(__tmp_43: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_44: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_43 = std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_44 = std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_sub_42(
                LvalueRef::bind(&mut __tmp_43),
                LvalueRef::bind(&mut __tmp_44),
            )
        }
    };
}
pub unsafe fn __read_clock_47(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let mut time: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime(id, &mut time as *mut ::libc::timespec);
    return {
        temporary!(__tmp_45: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_45 = ((time.tv_sec as i64) * (1000000000_i64)) + (time.tv_nsec)
                )),
            );
            __v
        }
    };
}
pub static mut is_steady_48: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_system_clock {
    __empty: EmptyObject,
}
impl std_chrono_system_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_46: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_46 = __read_clock_47 ( libc::CLOCK_REALTIME , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        return {
            temporary!(__tmp_48: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_47: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_47 = {
                        temporary!(__tmp_48 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) );
                        duration_cast_37(LvalueRef::bind(&mut __tmp_48))
                    }
                ))),
            )) as ::libc::time_t
        };
    }    pub unsafe fn from_time_t ( mut t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        return {
            temporary!(__tmp_50: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_49: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_49, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_49, LvalueRef::bind(temporary!(__tmp_50, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_50, LvalueRef::bind(& *(&raw const t ).cast::<i64>() )) ) )) ) )) ;
                __v
            }
        };
    }
}
pub static mut is_steady_49: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_filesystem___file_clock {
    __empty: EmptyObject,
}
impl std_filesystem___file_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_51: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_51 = std_chrono_system_clock::now());
                std_filesystem___file_clock::from_sys_2_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef ::bind ( & mut __tmp_51 ) , )
            }
        };
    }    pub unsafe fn from_sys_2_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let _noexcept = ::libcc2rs::NoExcept::new();
        let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        return {
            temporary!(__tmp_53: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_55: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_54: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_52: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_52 =   { temporary!(__tmp_53 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); temporary!(__tmp_54, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_54, LvalueRef::bind(temporary!(__tmp_55 = 6437664000_i64 ) )) ); operator_sub_40 ( LvalueRef ::bind ( & mut __tmp_53 ) , LvalueRef ::bind ( & mut __tmp_54 ) , ) }   ) )) ;
                __v
            }
        };
    }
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: EmptyObject,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) {
        (&raw mut (*this).data_).write(if (first) == (last) {
            std::ptr::null()
        } else {
            &(*first) as *const libc::c_char
        });
        (&raw mut (*this).size_).write(
            (((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize,
        );
    }
}
pub static mut npos_50: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<libc::c_char>> {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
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
            throwing___throw_out_of_range_51(c"basic_string_view::substr".as_ptr());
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
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_52(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_52(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub unsafe fn find_45(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        'loop_: while (pos) < ((*this).size_) {
            'for_body: {
                if char_traits_eq_53(
                    LvalueRef::bind(&(*(*this).data_.offset((pos) as isize))),
                    LvalueRef::bind(&c),
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_56: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_56 = 0 as libc::c_char);
                char_traits_eq_53(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_56),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
impl Default for std_basic_string_view_char__std_char_traits_char__ {
    fn default() -> Self {
        unsafe {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: std::ptr::null(),
                size_: 0_usize,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    data_: *const i32,
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const i32, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).data_;
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const i32 = &(*(*this).data_.offset((i) as isize));
                        let _b: *const i32 = &(*other.data_.offset((i) as isize));
                        char_traits_lt_55(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const i32 = &(*other.data_.offset((i) as isize));
                        let _b: *const i32 = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_55(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
}
impl Default for std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    fn default() -> Self {
        unsafe {
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
                data_: std::ptr::null(),
                size_: 0_usize,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    data_: *const u16,
    size_: usize,
}
impl std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const u16, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const u16) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char16_t__std_char_traits_char16_t__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =
            this.as_ptr() as *const std_basic_string_view_char16_t__std_char_traits_char16_t__;
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<u16>> {
        let this =
            this.as_ptr() as *const std_basic_string_view_char16_t__std_char_traits_char16_t__;
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char16_t__std_char_traits_char16_t__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            this.as_ptr() as *const std_basic_string_view_char16_t__std_char_traits_char16_t__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const u16 = &(*(*this).data_.offset((i) as isize));
                        let _b: *const u16 = &(*other.data_.offset((i) as isize));
                        char_traits_lt_57(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const u16 = &(*other.data_.offset((i) as isize));
                        let _b: *const u16 = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_57(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
    unsafe fn __length(mut chars: *const u16) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_57: u16 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_57 = 0_u16);
                char_traits_eq_58(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_57),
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    data_: *const u32,
    size_: usize,
}
impl std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const u32, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const u32) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char32_t__std_char_traits_char32_t__::__length(chars));
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =
            this.as_ptr() as *const std_basic_string_view_char32_t__std_char_traits_char32_t__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =
            this.as_ptr() as *const std_basic_string_view_char32_t__std_char_traits_char32_t__;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char32_t__std_char_traits_char32_t__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            this.as_ptr() as *const std_basic_string_view_char32_t__std_char_traits_char32_t__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const u32 = &(*(*this).data_.offset((i) as isize));
                        let _b: *const u32 = &(*other.data_.offset((i) as isize));
                        char_traits_lt_60(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const u32 = &(*other.data_.offset((i) as isize));
                        let _b: *const u32 = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_60(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
    unsafe fn __length(mut chars: *const u32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_58: u32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_58 = 0_u32);
                char_traits_eq_61(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_58),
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char8_t__std_char_traits_char8_t__ {
    data_: *const u8,
    size_: usize,
}
impl std_basic_string_view_char8_t__std_char_traits_char8_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const u8, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const u8 {
        let this = this.as_ptr() as *const std_basic_string_view_char8_t__std_char_traits_char8_t__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const u8 {
        let this = this.as_ptr() as *const std_basic_string_view_char8_t__std_char_traits_char8_t__;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char8_t__std_char_traits_char8_t__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_char8_t__std_char_traits_char8_t__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const u8 = &(*(*this).data_.offset((i) as isize));
                        let _b: *const u8 = &(*other.data_.offset((i) as isize));
                        char_traits_lt_63(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const u8 = &(*other.data_.offset((i) as isize));
                        let _b: *const u8 = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_63(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
}
pub unsafe fn operator_eq_64(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_eq_65(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_cmp_66(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
pub unsafe fn operator_cmp_67(
    mut a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
pub unsafe fn operator_cmp_68(
    mut a: std_basic_string_view_char8_t__std_char_traits_char8_t__,
    mut b: std_basic_string_view_char8_t__std_char_traits_char8_t__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char8_t__std_char_traits_char8_t__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
pub unsafe fn operator_cmp_69(
    mut a: std_basic_string_view_char16_t__std_char_traits_char16_t__,
    mut b: std_basic_string_view_char16_t__std_char_traits_char16_t__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char16_t__std_char_traits_char16_t__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
pub unsafe fn operator_cmp_70(
    mut a: std_basic_string_view_char32_t__std_char_traits_char32_t__,
    mut b: std_basic_string_view_char32_t__std_char_traits_char32_t__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char32_t__std_char_traits_char32_t__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if (order) < (0) {
        libcc2rs::STRONG_ORDERING_LESS
    } else {
        if (order) > (0) {
            libcc2rs::STRONG_ORDERING_GREATER
        } else {
            libcc2rs::STRONG_ORDERING_EQUIVALENT
        }
    };
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_2(
        this: *mut Self,
        mut first: *const u32,
        mut last: *const u32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char32_t_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_14_3(
        this: *mut Self,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let chars =
            chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( chars ) , ) ;
    }
}
pub static mut npos_71: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_cmp_72(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let b = b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    return {
        let _a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_67(_a, _b)
    };
}
pub type anon_73 = usize;
pub const anon_73___local: anon_73 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    data_: *mut i32,
    size_: usize,
    capacity_: usize,
    empty_: i32,
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const i32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        {
            let __object = this;
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        };
    }
    pub unsafe fn to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return {
            let mut __v: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(&raw mut __v, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn begin_24(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn begin_25(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_26(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if ((*this).capacity_) > (anon_73___local as usize) {
            (*this).capacity_
        } else {
            anon_73___local as usize
        };
    }
    pub unsafe fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: i32) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > ((*this).size_) {
            {
                let _n: usize = (n).wrapping_sub((*this).size_);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60 ( LvalueRef::bind(this ) , _n , c , )
            };
        } else {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this),
                n,
            );
        }
    }
    pub unsafe fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_41(
            LvalueRef::bind(this),
            n,
            0_i32,
        );
    }
    pub unsafe fn operator_index_49(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind ( & ( * std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ) ) ;
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut i32 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            };
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const i32
        };
    }
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_59: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_59 = 0_i32);
                char_traits_eq_74(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_59),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut i32, mut from: *const i32, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*to.offset((i) as isize)) = *from.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            &mut (*this).empty_ as *mut i32
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_i32;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            return Box::leak(
                (0..checked_array_size_75((n).wrapping_add(1_usize)))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut i32, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<i32>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if   ( n ) > ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this ) , ) )   { throwing___throw_length_error_76 ( c"basic_string::_M_create" .as_ptr() , ) ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_73___local as usize))
        {
            ( 2_usize ) . wrapping_mul ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this ) , ) )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut capacity : usize = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        {
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut i32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut moved: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                n,
            );
        {
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn __resize_and_overwrite_43_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_bits_basic_string_h_4535_9_(
        this: LvalueRef<Self>,
        mut n: usize,
        mut f: FnPtr<fn(*mut i32, i32) -> i32>,
    ) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_42(
            LvalueRef::bind(this),
            n,
        );
        {
            let __object = this;
            let _n: usize = f.call(
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                    LvalueRef::bind(this),
                ),
                n as i32,
            ) as usize;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(__object),
                _n,
            )
        };
    }
    pub unsafe fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   ( * first ) as i32   , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58(
                LvalueRef::bind(this),
                LvalueRef::bind(&chars),
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
    }
    pub unsafe fn append_61_const_char32_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const u32,
        mut last: *const u32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   ( * first ) as i32   , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58(
                LvalueRef::bind(this),
                LvalueRef::bind(&chars),
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
    }
    pub unsafe fn append_63_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let chars =
            chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        let mut view: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = *chars;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(&raw const view ) , ) ; let _n: usize  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(&raw const view ) , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub static mut npos_77: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_cmp_78(
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
    let b = b.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
    return {
        let _a: std_basic_string_view_char16_t__std_char_traits_char16_t__  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_char16_t__std_char_traits_char16_t__  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_69(_a, _b)
    };
}
pub type anon_79 = usize;
pub const anon_79___local: anon_79 = 7;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    data_: *mut u16,
    size_: usize,
    capacity_: usize,
    empty_: u16,
    allocator_: CxxAllocator<u16>,
}
impl std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u16>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const u16,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u16>;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn to_std_basic_string_view_char16_t__std_char_traits_char16_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char16_t__std_char_traits_char16_t__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return {
            let mut __v: std_basic_string_view_char16_t__std_char_traits_char16_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_3(&raw mut __v, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn begin_25(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return if ((*this).capacity_) > (anon_79___local as usize) {
            (*this).capacity_
        } else {
            anon_79___local as usize
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const u16,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut u16 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__grow ( LvalueRef::bind(this ) , _n , )
            };
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: u16) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const u16
        };
    }
    unsafe fn __copy(mut to: *mut u16, mut from: *const u16, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*to.offset((i) as isize)) = *from.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_u16;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut u16 {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        {
            return Box::leak(
                (0..checked_array_size_80((n).wrapping_add(1_usize)))
                    .map(|_| 0_u16)
                    .collect::<Box<[u16]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut u16, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u16>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        if   ( n ) > ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size ( LvalueRef::bind(this ) , ) )   { throwing___throw_length_error_76 ( c"basic_string::_M_create" .as_ptr() , ) ;
}
        return if (   ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) )   ) && (   ( n ) > (   anon_79___local as usize   )   ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut u16 {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        let mut capacity : usize = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown : *mut u16 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        {
            let _from: *const u16 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut u16 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        let mut moved : *mut u16 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this ) , n , ) ;
        {
            let _from: *const u16 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut u16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
}
impl Destructible
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        {
            let _allocated: *mut u16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: *const i32,
        mut last: *const i32,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_81: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_cmp_82(
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
    let b = b.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
    return {
        let _a: std_basic_string_view_char32_t__std_char_traits_char32_t__  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_char32_t__std_char_traits_char32_t__  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_70(_a, _b)
    };
}
pub type anon_83 = usize;
pub const anon_83___local: anon_83 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    data_: *mut u32,
    size_: usize,
    capacity_: usize,
    empty_: u32,
    allocator_: CxxAllocator<u32>,
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u32);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u32);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const u32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn to_std_basic_string_view_char32_t__std_char_traits_char32_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char32_t__std_char_traits_char32_t__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return {
            let mut __v: std_basic_string_view_char32_t__std_char_traits_char32_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_3(&raw mut __v, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn begin_25(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return if ((*this).capacity_) > (anon_83___local as usize) {
            (*this).capacity_
        } else {
            anon_83___local as usize
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const u32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut u32 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__grow ( LvalueRef::bind(this ) , _n , )
            };
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        let other =  other.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__   ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: u32) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const u32
        };
    }
    unsafe fn __copy(mut to: *mut u32, mut from: *const u32, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*to.offset((i) as isize)) = *from.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_u32;
        }
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut u32 {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        {
            return Box::leak(
                (0..checked_array_size_84((n).wrapping_add(1_usize)))
                    .map(|_| 0_u32)
                    .collect::<Box<[u32]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut u32, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u32>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        if   ( n ) > ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::max_size ( LvalueRef::bind(this ) , ) )   { throwing___throw_length_error_76 ( c"basic_string::_M_create" .as_ptr() , ) ;
}
        return if (   ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) )   ) && (   ( n ) > (   anon_83___local as usize   )   ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut u32 {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        let mut capacity : usize = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown : *mut u32 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        {
            let _from: *const u32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut u32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        let mut moved : *mut u32 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this ) , n , ) ;
        {
            let _from: *const u32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut u32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn append_61_const_wchar_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        object!(chars, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   ( * first ) as u32   , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind (  (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & chars ) , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__   ) ;
    }
}
impl Destructible
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        {
            let _allocated: *mut u32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        first: ParameterObject<RandomAccessIterator<libc::c_char>>,
        last: ParameterObject<RandomAccessIterator<libc::c_char>>,
        allocator: LvalueRef<Const<CxxAllocator<u8>>>,
    ) {
        let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<u8>;
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        {
            temporary!(__tmp_60: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_61: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_60,
                    Constructor::construct(&raw mut __tmp_60, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_61,
                    Constructor::construct(&raw mut __tmp_61, ((last).bind_lvalue_const(),))
                );
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_61_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char____void ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_60) , ParameterObject::bind(& mut __tmp_61) , )
            }
        };
    }
}
pub static mut npos_85: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_cmp_86(
    a: LvalueRef<
        Const<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr()
        as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
    let b = b.as_ptr()
        as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
    return {
        let _a: std_basic_string_view_char8_t__std_char_traits_char8_t__  = std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::to_std_basic_string_view_char8_t__std_char_traits_char8_t__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_char8_t__std_char_traits_char8_t__  = std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::to_std_basic_string_view_char8_t__std_char_traits_char8_t__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_68(_a, _b)
    };
}
pub type anon_87 = usize;
pub const anon_87___local: anon_87 = 15;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    data_: *mut u8,
    size_: usize,
    capacity_: usize,
    empty_: u8,
    allocator_: CxxAllocator<u8>,
}
impl std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u8);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u8>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u8>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u8);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const u8,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u8>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u8>;
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn to_std_basic_string_view_char8_t__std_char_traits_char8_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char8_t__std_char_traits_char8_t__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return {
            let mut __v: std_basic_string_view_char8_t__std_char_traits_char8_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char8_t__std_char_traits_char8_t__::constructor_3(&raw mut __v, std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn begin_25(this: LvalueRef<Const<Self>>) -> *const u8 {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Const<Self>>) -> *const u8 {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u8>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return if ((*this).capacity_) > (anon_87___local as usize) {
            (*this).capacity_
        } else {
            anon_87___local as usize
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const u8,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut u8 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            };
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        let other = other.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const u8  = std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__   ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u8,
    ) -> LvalueRef<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: u8) {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u8 {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const u8
        };
    }
    unsafe fn __copy(mut to: *mut u8, mut from: *const u8, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*to.offset((i) as isize)) = *from.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_u8;
        }
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut u8 {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        {
            return Box::leak(
                (0..checked_array_size_88((n).wrapping_add(1_usize)))
                    .map(|_| 0_u8)
                    .collect::<Box<[u8]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut u8, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u8>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        if   ( n ) > ( std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::max_size ( LvalueRef::bind(this ) , ) )   { throwing___throw_length_error_76 ( c"basic_string::_M_create" .as_ptr() , ) ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_87___local as usize))
        {
            ( 2_usize ) . wrapping_mul ( std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::capacity ( LvalueRef::bind(this ) , ) )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut u8 {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        let mut capacity : usize = std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown: *mut u8 =
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        {
            let _from: *const u8 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut u8 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        let mut moved: *mut u8 =
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__allocate(
                LvalueRef::bind(this),
                n,
            );
        {
            let _from: *const u8 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut u8 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn append_61_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char____void(
        this: LvalueRef<Self>,
        first: ParameterObject<RandomAccessIterator<libc::c_char>>,
        last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    ) -> LvalueRef<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>
    {
        let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        object!(chars, std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_1());
        'loop_: while NotEqualComparable::is_not_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   (   * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *const libc::c_char )   ) as u8   , ) ;
            }
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        }
        return LvalueRef::bind(
            (std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_58(
                LvalueRef::bind(this),
                LvalueRef::bind(&chars),
            ))
            .as_ptr()
                as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__,
        );
    }
}
impl Destructible for std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        {
            let _allocated: *mut u8 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_runtime_error,
            __base
        ) as *const std_exception))
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_ptr() as *mut std_runtime_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_runtime_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_runtime_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_runtime_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std_error_category {
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_error_category, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_error_category),
    pub __destroy: unsafe fn(*mut std_error_category),
    pub name: unsafe fn(LvalueRef<Const<std_error_category>>) -> *const libc::c_char,
    pub message: unsafe fn(LvalueRef<Const<std_error_category>>, *mut Vec<libc::c_char>, i32),
    pub default_error_condition:
        unsafe fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        LvalueRef<Const<std_error_code>>,
        i32,
    ) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .name;
        __f(this)
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .message;
        __f(this, __a0, __a1)
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub unsafe fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_8;
        __f(this, __a0, __a1)
    }
    pub unsafe fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl std_error_category {
    unsafe fn delete_virtual(__p: *mut std_error_category) {
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    unsafe fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_ptr() as *mut std_error_category;
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) == (other);
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(this), &(other)));
    }
}
impl std_error_condition {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_errc) {
        this.write({
            temporary!(__tmp_62: std_error_condition = ZeroInitialization::zero_init());
            *(temporary!(__tmp_62 = make_error_condition_90(e,)))
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_condition {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_condition {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_condition;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_condition;
        std_error_condition::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((generic_category_91()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_condition;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_condition;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_condition;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_condition;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        unsafe {
            std_error_condition {
                value_: 0,
                category_: ((generic_category_91()).as_ptr() as *const std_error_category),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_code {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_code {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_code;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_code;
        std_error_code::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((system_category_92()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_code;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_code;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_code;
        return {
            let _code: i32 = (*this).value_;
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                _code,
            )
        };
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_code;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_code;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_92()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn make_error_code_93(mut e: std_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            e as i32,
            LvalueRef::bind((generic_category_91()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
pub unsafe fn make_error_condition_90(mut e: std_errc) -> std_error_condition {
    return {
        let mut __v: std_error_condition = ZeroInitialization::zero_init();
        std_error_condition::constructor_2(
            &raw mut __v,
            e as i32,
            LvalueRef::bind((generic_category_91()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
pub unsafe fn operator_eq_94(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_condition;
    let b = b.as_ptr() as *const std_error_condition;
    return ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            (std_error_condition::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category;
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_condition::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_condition::value(LvalueRef::bind(&raw const (*b)))));
}
pub unsafe fn operator_eq_95(
    a: LvalueRef<Const<std_error_code>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_code;
    let b = b.as_ptr() as *const std_error_condition;
    return ({
        let __object = &raw const (*((std_error_code::category(LvalueRef::bind(&raw const (*a))))
            .as_ptr() as *const std_error_category));
        let _code: i32 = std_error_code::value(LvalueRef::bind(&raw const (*a)));
        std_error_category::equivalent_8_virtual(
            LvalueRef::bind(__object),
            _code,
            LvalueRef::bind(b),
        )
    }) || ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*b),
        )))
        .as_ptr() as *const std_error_category));
        let _condition: i32 = std_error_condition::value(LvalueRef::bind(&raw const (*b)));
        std_error_category::equivalent_9_virtual(
            LvalueRef::bind(__object),
            LvalueRef::bind(a),
            _condition,
        )
    });
}
impl std_error_category {
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_category;
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(&raw mut __v, code, LvalueRef::bind(&(*this)));
            __v
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let condition = condition.as_ptr() as *const std_error_condition;
        return {
            temporary!(__tmp_63: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_63 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_94(LvalueRef::bind(&mut __tmp_63), LvalueRef::bind(condition))
            }
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let code = code.as_ptr() as *const std_error_code;
        return (std_error_category::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(
                (std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category,
            ),
        )) && ((std_error_code::value(LvalueRef::bind(&raw const (*code)))) == (condition));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_generic_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_generic_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_generic_category,
                __base
            )
                as *const std___cpp2rust_generic_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_generic_category,
                    __base
                ) as *const std___cpp2rust_generic_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_generic_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_generic_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_generic_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_generic_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        return c"generic".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        __return.write({
            let mut __tmp_64 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_64,
                (0..).take_while(|&i| *(__tmp_64).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_system_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_system_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_system_category,
                __base
            )
                as *const std___cpp2rust_system_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_system_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
        )
    }
}
impl std___cpp2rust_system_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_system_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_system_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        return c"system".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        __return.write({
            let mut __tmp_65 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_65,
                (0..).take_while(|&i| *(__tmp_65).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        let mut known: bool = ((code) >= (0))
            && ((code) <= (libc::EHWPOISON))
            && ((code) != (41))
            && ((code) != (58));
        if known {
            return {
                let mut __v: std_error_condition = ZeroInitialization::zero_init();
                std_error_condition::constructor_2(
                    &raw mut __v,
                    code,
                    LvalueRef::bind((generic_category_91()).as_ptr() as *const std_error_category),
                );
                __v
            };
        }
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(
                &raw mut __v,
                code,
                LvalueRef::bind(&(*this).__base),
            );
            __v
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub unsafe fn generic_category_91() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_96);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_96)).__base);
}
pub unsafe fn system_category_92() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_97);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_97)).__base);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_system_error {
    pub __base: std_runtime_error,
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
}
impl std_system_error {
    unsafe fn delete_virtual(__p: *mut std_system_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_ptr() as *mut std_system_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_error_code) {
        {
            temporary!(__tmp_66: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_66,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_66,)
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut code: std_error_code,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        {
            temporary!(__tmp_68: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_67: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_67 = {
                        let mut __s = {
                            let mut __tmp2 = (*what).clone();
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c": ".as_ptr(),
                                (0..).position(|i| *(c": ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        };
                        __s.append_chars(
                            (*temporary!(
                                __tmp_68,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_68,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_69: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_69 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        std_system_error::constructor_1(this, {
            let mut __v: std_error_code = ZeroInitialization::zero_init();
            std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
            __v
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_system_error::constructor_2(
            this,
            {
                let mut __v: std_error_code = ZeroInitialization::zero_init();
                std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                __v
            },
            LvalueRef::bind(what),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        {
            temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_70 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_system_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.as_ptr() as *const std_system_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_ptr() as *mut std_system_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_96: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_96),
                ))
            });
            __static
        }
    });
static mut category_97: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_97),
                ))
            });
            __static
        }
    });
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_13_1(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
        (&raw mut (*this).pointer_).write(((*other).pointer_).cast_const());
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pointer_: *const std_filesystem_filesystem_error___state,
    block_: *mut std___control_block,
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_const_std_filesystem_filesystem_error___state_>>,
    ) {
        let other =
            other.as_ptr() as *const std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_const_std_filesystem_filesystem_error___state_>,
    ) {
        let this =
            this.as_ptr() as *mut std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        let other =
            other.as_ptr() as *mut std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *const std_filesystem_filesystem_error___state {
        let this =
            this.as_ptr() as *const std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        return (*this).pointer_;
    }
}
impl Destructible for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_const_std_filesystem_filesystem_error___state_>>,
    ) -> LvalueRef<std_shared_ptr_const_std_filesystem_filesystem_error___state_> {
        let this =
            this.as_ptr() as *mut std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        let other =
            other.as_ptr() as *const std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        {
            temporary!(__tmp_71: std_shared_ptr_const_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_71, std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_10(&raw mut __tmp_71, LvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut std_filesystem_filesystem_error___state,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std_filesystem_filesystem_error___state_::__new_block_40_struct_std_filesystem_filesystem_error___state ( p , FalseType , ) );
        std_shared_ptr_std_filesystem_filesystem_error___state_::__share_this_44_struct_std_filesystem_filesystem_error___state ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_filesystem_filesystem_error___state_ {
    pointer_: *mut std_filesystem_filesystem_error___state,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn __new_block_40_struct_std_filesystem_filesystem_error___state(
        mut p: *mut std_filesystem_filesystem_error___state,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std_filesystem_filesystem_error___state>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std_filesystem_filesystem_error___state_  = Box::leak(Box::new(<std___pointer_block_std_filesystem_filesystem_error___state_ >::zero_init()));
                    std___pointer_block_std_filesystem_filesystem_error___state_::constructor_1(
                        __p, p,
                    );
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std_filesystem_filesystem_error___state,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
    }
    unsafe fn __share_this_44_struct_std_filesystem_filesystem_error___state(
        this: LvalueRef<Self>,
        mut p: *mut std_filesystem_filesystem_error___state,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
        std_shared_ptr_std_filesystem_filesystem_error___state_::__share_43_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut std_filesystem___cpp2rust_directory,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std_filesystem___cpp2rust_directory_::__new_block_40_class_std_filesystem___cpp2rust_directory ( p , FalseType , ) );
        std_shared_ptr_std_filesystem___cpp2rust_directory_::__share_this_44_class_std_filesystem___cpp2rust_directory ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pointer_: *mut std_filesystem___cpp2rust_directory,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        let other = other.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        {
            temporary!(__tmp_72: std_shared_ptr_std_filesystem___cpp2rust_directory_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_72 = <std_shared_ptr_std_filesystem___cpp2rust_directory_>::default()
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std_filesystem___cpp2rust_directory {
        let this = this.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        return (*this).pointer_;
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_filesystem___cpp2rust_directory {
        let this = this.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        return !(((*this).pointer_).is_null());
    }
    unsafe fn __new_block_40_class_std_filesystem___cpp2rust_directory(
        mut p: *mut std_filesystem___cpp2rust_directory,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std_filesystem___cpp2rust_directory>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std_filesystem___cpp2rust_directory_ =
                        Box::leak(Box::new(
                            <std___pointer_block_std_filesystem___cpp2rust_directory_>::zero_init(),
                        ));
                    std___pointer_block_std_filesystem___cpp2rust_directory_::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_class_std_filesystem___cpp2rust_directory_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std_filesystem___cpp2rust_directory,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
    }
    unsafe fn __share_this_44_class_std_filesystem___cpp2rust_directory(
        this: LvalueRef<Self>,
        mut p: *mut std_filesystem___cpp2rust_directory,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        std_shared_ptr_std_filesystem___cpp2rust_directory_::__share_43_class_std_filesystem___cpp2rust_directory_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        let other = other.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        {
            temporary!(__tmp_73: std_shared_ptr_std_filesystem___cpp2rust_directory_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_73,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_10(
                            &raw mut __tmp_73,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        let other = other.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        {
            temporary!(__tmp_74: std_shared_ptr_std_filesystem___cpp2rust_directory_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_74,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_12(
                            &raw mut __tmp_74,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std_filesystem___cpp2rust_directory_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut std_filesystem___cpp2rust_directory_stack,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::__new_block_40_struct_std_filesystem___cpp2rust_directory_stack ( p , FalseType , ) );
        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::__share_this_44_struct_std_filesystem___cpp2rust_directory_stack ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    pointer_: *mut std_filesystem___cpp2rust_directory_stack,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>>,
    ) {
        let other =
            other.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>,
    ) {
        let other =
            other.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        let other =
            other.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        {
            temporary!(__tmp_75: std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_75 =
                            <std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>::default()
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_filesystem___cpp2rust_directory_stack {
        let this =
            this.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        return (*this).pointer_;
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_filesystem___cpp2rust_directory_stack {
        let this =
            this.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            this.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        return !(((*this).pointer_).is_null());
    }
    unsafe fn __new_block_40_struct_std_filesystem___cpp2rust_directory_stack(
        mut p: *mut std_filesystem___cpp2rust_directory_stack,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std_filesystem___cpp2rust_directory_stack>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std_filesystem___cpp2rust_directory_stack_  = Box::leak(Box::new(<std___pointer_block_std_filesystem___cpp2rust_directory_stack_ >::zero_init()));
                    std___pointer_block_std_filesystem___cpp2rust_directory_stack_::constructor_1(
                        __p, p,
                    );
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_43_struct_std_filesystem___cpp2rust_directory_stack_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std_filesystem___cpp2rust_directory_stack,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
    }
    unsafe fn __share_this_44_struct_std_filesystem___cpp2rust_directory_stack(
        this: LvalueRef<Self>,
        mut p: *mut std_filesystem___cpp2rust_directory_stack,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::__share_43_struct_std_filesystem___cpp2rust_directory_stack_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_> {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        let other =
            other.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        {
            temporary!(__tmp_76: std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_76,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::constructor_10(
                            &raw mut __tmp_76,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_> {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        let other =
            other.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
        {
            temporary!(__tmp_77: std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_77,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::constructor_12(
                            &raw mut __tmp_77,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___control_block {
    pub __vptr: VPtr<std___control_block_VTable>,
    pub uses: i64,
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___control_block, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___control_block),
    pub __destroy: unsafe fn(*mut std___control_block),
    pub dispose: unsafe fn(LvalueRef<std___control_block>),
    pub deleter: unsafe fn(
        LvalueRef<std___control_block>,
        LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .dispose;
        __f(this)
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .deleter;
        __f(this, __a0)
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_ptr() as *mut std___control_block;
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write(1_i64);
        (&raw mut (*this).weak_uses).write(1_i64);
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *mut std___control_block;
        let _a0 = _a0.as_ptr() as *const std_type_info;
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn acquire_used(mut block: *mut std___control_block) -> bool {
        if (block).is_null() {
            return false;
        }
        let mut uses: i64 = ::libcc2rs::atomic_load_unsafe(&mut (*block).uses as *mut i64);
        'loop_: while (uses) != (0_i64) {
            if ::libcc2rs::atomic_compare_exchange_unsafe(
                &mut (*block).uses as *mut i64,
                &mut uses as *mut i64,
                (uses) + (1_i64),
            ) {
                return true;
            }
        }
        return false;
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = __p as *mut std___control_block;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.as_ptr() as *const std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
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
pub struct std___pointer_block_std_filesystem_filesystem_error___state_ {
    pub __base: std___control_block,
    pointer_: *mut std_filesystem_filesystem_error___state,
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem_filesystem_error___state_>(
            c"St15__pointer_blockINSt10filesystem16filesystem_error7__stateEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem_filesystem_error___state_,
                __base
            )
                as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___pointer_block_std_filesystem_filesystem_error___state_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem_filesystem_error___state_,
                __base
            )
                as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem_filesystem_error___state_,
                __base
            )
                as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_filesystem_filesystem_error___state_::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std_filesystem_filesystem_error___state_,
                    __base
                )
                    as *mut std___pointer_block_std_filesystem_filesystem_error___state_,
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std_filesystem_filesystem_error___state_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    unsafe fn delete_virtual(
        __p: *mut std___pointer_block_std_filesystem_filesystem_error___state_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        let __p =
            this.as_ptr() as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut p: *mut std_filesystem_filesystem_error___state,
    ) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem_filesystem_error___state_>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___pointer_block_std_filesystem_filesystem_error___state_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std_filesystem___cpp2rust_directory_ {
    pub __base: std___control_block,
    pointer_: *mut std_filesystem___cpp2rust_directory,
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
            c"St15__pointer_blockINSt10filesystem20__cpp2rust_directoryEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem___cpp2rust_directory_,
                __base
            )
                as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                )
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem___cpp2rust_directory_,
                __base
            )
                as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem___cpp2rust_directory_,
                __base
            )
                as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_filesystem___cpp2rust_directory_::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std_filesystem___cpp2rust_directory_,
                    __base
                ) as *mut std___pointer_block_std_filesystem___cpp2rust_directory_,
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std_filesystem___cpp2rust_directory_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        let __p = this.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std_filesystem___cpp2rust_directory) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem___cpp2rust_directory_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_std_filesystem___cpp2rust_directory_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std_filesystem___cpp2rust_directory_stack_ {
    pub __base: std___control_block,
    pointer_: *mut std_filesystem___cpp2rust_directory_stack,
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_stack_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>(
            c"St15__pointer_blockINSt10filesystem26__cpp2rust_directory_stackEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem___cpp2rust_directory_stack_,
                __base
            )
                as *mut std___pointer_block_std_filesystem___cpp2rust_directory_stack_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___pointer_block_std_filesystem___cpp2rust_directory_stack_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem___cpp2rust_directory_stack_,
                __base
            )
                as *mut std___pointer_block_std_filesystem___cpp2rust_directory_stack_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem___cpp2rust_directory_stack_,
                __base
            )
                as *mut std___pointer_block_std_filesystem___cpp2rust_directory_stack_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_filesystem___cpp2rust_directory_stack_::dispose(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std_filesystem___cpp2rust_directory_stack_,
                    __base
                )
                    as *mut std___pointer_block_std_filesystem___cpp2rust_directory_stack_),
            )
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_stack_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_stack_ {
    unsafe fn delete_virtual(
        __p: *mut std___pointer_block_std_filesystem___cpp2rust_directory_stack_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_stack_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>,
    ) {
        let __p =
            this.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_stack_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_stack_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut p: *mut std_filesystem___cpp2rust_directory_stack,
    ) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_stack_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_stack_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___pointer_block_std_filesystem___cpp2rust_directory_stack_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_stack_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_stack_>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_stack_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_stack_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ {}
pub unsafe fn make_shared_98(
    __return: *mut std_shared_ptr_std_filesystem_filesystem_error___state_,
    args_0: RvalueRef<std_filesystem_path>,
    args_1: RvalueRef<std_filesystem_path>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) {
    let args_0 = args_0.as_ptr() as *mut std_filesystem_path;
    let args_1 = args_1.as_ptr() as *mut std_filesystem_path;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    let mut p: *mut std_filesystem_filesystem_error___state = {
        let __p: *mut std_filesystem_filesystem_error___state = Box::leak(Box::new(
            <std_filesystem_filesystem_error___state>::zero_init(),
        ));
        std_filesystem_filesystem_error___state::constructor_1(
            __p,
            LvalueRef::bind(args_0),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_99(
    __return: *mut std_shared_ptr_std_filesystem_filesystem_error___state_,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: RvalueRef<std_filesystem_path>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) {
    let args_0 = args_0.as_ptr() as *const std_filesystem_path;
    let args_1 = args_1.as_ptr() as *mut std_filesystem_path;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    let mut p: *mut std_filesystem_filesystem_error___state = {
        let __p: *mut std_filesystem_filesystem_error___state = Box::leak(Box::new(
            <std_filesystem_filesystem_error___state>::zero_init(),
        ));
        std_filesystem_filesystem_error___state::constructor_1(
            __p,
            LvalueRef::bind(args_0),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_100(
    __return: *mut std_shared_ptr_std_filesystem_filesystem_error___state_,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: LvalueRef<Const<std_filesystem_path>>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) {
    let args_0 = args_0.as_ptr() as *const std_filesystem_path;
    let args_1 = args_1.as_ptr() as *const std_filesystem_path;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    let mut p: *mut std_filesystem_filesystem_error___state = {
        let __p: *mut std_filesystem_filesystem_error___state = Box::leak(Box::new(
            <std_filesystem_filesystem_error___state>::zero_init(),
        ));
        std_filesystem_filesystem_error___state::constructor_1(
            __p,
            LvalueRef::bind(args_0),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_101(
    __return: *mut std_shared_ptr_std_filesystem___cpp2rust_directory_,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: RvalueRef<bool>,
    args_2: LvalueRef<std_error_code>,
) {
    let args_0 = args_0.as_ptr() as *const std_filesystem_path;
    let args_1 = args_1.as_ptr() as *mut bool;
    let args_2 = args_2.as_ptr() as *mut std_error_code;
    let mut p: *mut std_filesystem___cpp2rust_directory = {
        let __p: *mut std_filesystem___cpp2rust_directory =
            Box::leak(Box::new(<std_filesystem___cpp2rust_directory>::zero_init()));
        std_filesystem___cpp2rust_directory::constructor_1(
            __p,
            LvalueRef::bind(args_0),
            *args_1,
            LvalueRef::bind(args_2),
        );
        __p
    };
    std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_102(
    __return: *mut std_shared_ptr_std_filesystem___cpp2rust_directory_stack_,
) {
    let mut p: *mut std_filesystem___cpp2rust_directory_stack = {
        let __p: *mut std_filesystem___cpp2rust_directory_stack = Box::leak(Box::new(
            <std_filesystem___cpp2rust_directory_stack>::zero_init(),
        ));
        std_filesystem___cpp2rust_directory_stack::constructor_1(__p);
        __p
    };
    std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn operator_eq_103(
    a: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    b: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) -> bool {
    let a = a.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    let b = b.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    return (std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind(
        &raw const (*a),
    ))) == (std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind(
        &raw const (*b),
    )));
}
pub unsafe fn operator_eq_104(
    a: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>>,
    b: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>>,
) -> bool {
    let a = a.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
    let b = b.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
    return (std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::get(LvalueRef::bind(
        &raw const (*a),
    ))) == (std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::get(
        LvalueRef::bind(&raw const (*b)),
    ));
}
pub unsafe fn operator_eq_105(
    p: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    return !(std_shared_ptr_std_filesystem___cpp2rust_directory_::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn operator_eq_106(
    p: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_;
    return !(std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub static mut preferred_separator_107: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { '/' as libc::c_char });
pub type std_filesystem_path_format = u8;
pub const std_filesystem_path_format_native_format: std_filesystem_path_format = 0;
pub const std_filesystem_path_format_generic_format: std_filesystem_path_format = 1;
pub const std_filesystem_path_format_auto_format: std_filesystem_path_format = 2;
pub unsafe fn operator_div_108(
    __return: *mut std_filesystem_path,
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    __return.write((*a).clone());
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    std_filesystem_path::operator_div_assign(
        LvalueRef::bind(&raw mut (*result)),
        LvalueRef::bind(b),
    );
    _returned_result.release();
    return;
}
pub unsafe fn operator_eq_109(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_61(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        == (0);
}
pub unsafe fn operator_cmp_110(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> libcc2rs::StrongOrdering {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(std_filesystem_path::compare_61(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b))),
        &(0),
    ));
}
pub unsafe fn operator_shl_111(
    os: LvalueRef<Stream>,
    p: LvalueRef<Const<std_filesystem_path>>,
) -> LvalueRef<Stream> {
    let os = os.as_ptr() as *mut Stream;
    let p = p.as_ptr() as *const std_filesystem_path;
    return LvalueRef::bind({
        temporary!(__tmp_78: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*os).put_str(&string_bytes(
                &(*temporary!(
                    __tmp_78,
                    std_filesystem_path::__cpp2rust_quoted(
                        LvalueRef::bind(&raw const (*p)),
                        &raw mut __tmp_78,
                    )
                )),
            ));
            &mut (*os)
        })
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct std_filesystem_path {
    pathname_: Vec<libc::c_char>,
}
impl std_filesystem_path {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).pathname_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_filesystem_path>) {
        let other = other.as_ptr() as *mut std_filesystem_path;
        (&raw mut (*this).pathname_).write(std::mem::replace(&mut (*other).pathname_, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
        {
            ((*other).pathname_).clear();
            ((*other).pathname_).push(0)
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        s: RvalueRef<Vec<libc::c_char>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).pathname_).write(std::mem::replace(&mut (*s), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).pathname_).write((*s).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut s: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_79: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_79 = CxxAllocator::zero_init());
                basic_string_construct_112(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&s),
                    LvalueRef::bind(&mut __tmp_79),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        mut s: *const libc::c_char,
        mut _a1: std_filesystem_path_format,
    ) {
        (&raw mut (*this).pathname_).write(
            std::slice::from_raw_parts(s, (0..).take_while(|&i| *(s).add(i) != 0).count() + 1)
                .to_vec(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        mut s: *const i32,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_81: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_80: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_80, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_80, s , LvalueRef::bind(temporary!(__tmp_81 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_80),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_filesystem_path::__cpp2rust_encode(&raw mut (*this).pathname_, LvalueRef::bind(s));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut s: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_83: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_82: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_82, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_14_3(&raw mut __tmp_82, LvalueRef::bind(& s ), LvalueRef::bind(temporary!(__tmp_83 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_82),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        mut s: *const u16,
        mut _a1: std_filesystem_path_format,
    ) {
        std_filesystem_path::constructor_13(
            this,
            {
                let mut __v: std_basic_string_view_char16_t__std_char_traits_char16_t__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_4(
                    &raw mut __v,
                    s,
                );
                __v
            },
            std_filesystem_path_format_auto_format,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s =  s.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        std_filesystem_path::constructor_13(this, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind(&raw const ( * s ) ) , ) , std_filesystem_path_format_auto_format ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_13(
        this: *mut Self,
        mut s: std_basic_string_view_char16_t__std_char_traits_char16_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        (&raw mut (*this).pathname_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
        object!(wide, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        {
            let mut i: usize = 0_usize;
            'loop_: while (i)
                < (std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                    LvalueRef::bind(&raw const s),
                ))
            {
                'for_body: {
                    let mut c : u32 =   ( * ((std_basic_string_view_char16_t__std_char_traits_char16_t__ :: operator_index ( LvalueRef::bind(&raw const s ) , i , ) ).as_ptr() as *const u16 ) ) as u32   ;
                    if ((c) >= (55296_u32))
                        && ((c) < (56320_u32))
                        && (((i).wrapping_add(1_usize))
                            < (std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                                LvalueRef::bind(&raw const s),
                            )))
                    {
                        c = ( ( 65536_u32 ) . wrapping_add (     (   ( c ) . wrapping_sub ( 55296_u32 )   ) << ( 10 )     ) ) . wrapping_add (   (   (   ( * ((std_basic_string_view_char16_t__std_char_traits_char16_t__ :: operator_index ( LvalueRef::bind(&raw const s ) ,   * i .prefix_inc()   , ) ).as_ptr() as *const u16 ) ) as i32   ) - ( 56320 )   ) as u32   ) ;
                    }
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut wide ) ,   c as i32   , ) ;
                }
                i.prefix_inc();
            }
        }
        {
            temporary!(__tmp_84: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (*this).pathname_ = std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_84,
                        std_filesystem_path::__cpp2rust_encode(
                            &raw mut __tmp_84,
                            LvalueRef::bind(&wide),
                        )
                    ))),
                    vec![0],
                );
            }
        };
    }
    pub unsafe fn constructor_14(
        this: *mut Self,
        mut s: *const u32,
        mut _a1: std_filesystem_path_format,
    ) {
        std_filesystem_path::constructor_16(
            this,
            {
                let mut __v: std_basic_string_view_char32_t__std_char_traits_char32_t__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_4(
                    &raw mut __v,
                    s,
                );
                __v
            },
            std_filesystem_path_format_auto_format,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_15(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s =  s.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        std_filesystem_path::constructor_16(this, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind(&raw const ( * s ) ) , ) , std_filesystem_path_format_auto_format ) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_16(
        this: *mut Self,
        mut s: std_basic_string_view_char32_t__std_char_traits_char32_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_86: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_85: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_85, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(&raw mut __tmp_85, std_basic_string_view_char32_t__std_char_traits_char32_t__::begin ( LvalueRef::bind(&raw const s ) , ) , std_basic_string_view_char32_t__std_char_traits_char32_t__::end ( LvalueRef::bind(&raw const s ) , ) , LvalueRef::bind(temporary!(__tmp_86 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_85),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
    }
    pub unsafe fn constructor_17(
        this: *mut Self,
        mut s: std_basic_string_view_char8_t__std_char_traits_char8_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_87: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _first: *const u8 =
                    std_basic_string_view_char8_t__std_char_traits_char8_t__::begin(
                        LvalueRef::bind(&raw const s),
                    );
                let _last: *const u8 =
                    std_basic_string_view_char8_t__std_char_traits_char8_t__::end(LvalueRef::bind(
                        &raw const s,
                    ));
                temporary!(__tmp_87 = CxxAllocator::zero_init());
                basic_string_construct_113(
                    &raw mut (*this).pathname_,
                    _first,
                    _last,
                    LvalueRef::bind(&mut __tmp_87),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
    }
    pub unsafe fn constructor_18(
        this: *mut Self,
        mut s: *const u8,
        mut _a1: std_filesystem_path_format,
    ) {
        (&raw mut (*this).pathname_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
        'loop_: while ((*s) as i32) != (0) {
            'for_body: {
                {
                    let mut __tmp_88 = { (*s) as libc::c_char };
                    ((*this).pathname_).pop();
                    ((*this).pathname_).push(__tmp_88);
                    ((*this).pathname_).push(0)
                };
            }
            s.prefix_inc();
        }
    }
    pub unsafe fn constructor_19(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr()
            as *const std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__;
        {
            temporary!(__tmp_89: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _first: *const u8  = std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::begin_25 ( LvalueRef::bind(&raw const ( * s ) ) , ) ;
                let _last: *const u8  = std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::end_27 ( LvalueRef::bind(&raw const ( * s ) ) , ) ;
                temporary!(__tmp_89 = CxxAllocator::zero_init());
                basic_string_construct_113(
                    &raw mut (*this).pathname_,
                    _first,
                    _last,
                    LvalueRef::bind(&mut __tmp_89),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pathname_));
            }
        });
    }
    pub unsafe fn operator_assign_23(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        {
            (*this).pathname_ = std::mem::replace(&mut (*s), vec![0]);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_24(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        {
            (*this).pathname_ = (*s).clone();
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_25(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let mut __s = ::std::slice::from_raw_parts(s, libc::strlen(s)).to_vec();
            __s.push(0);
            ((*this).pathname_) = __s;
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_26(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_23(
                LvalueRef::bind(&raw mut (*this)),
                RvalueRef::bind(s),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn assign_27(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_24(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(s),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn assign_28(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_25(LvalueRef::bind(&raw mut (*this)), s))
                .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn operator_div_assign(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        if (std_filesystem_path::is_absolute(LvalueRef::bind(&raw const (*p))))
            || (std_filesystem_path::empty(LvalueRef::bind((this).cast_const())))
        {
            return LvalueRef::bind(
                &mut (*((assign!((*this) = *p)).as_ptr() as *mut std_filesystem_path)),
            );
        }
        if std_filesystem_path::has_filename(LvalueRef::bind((this).cast_const())) {
            {
                ((*this).pathname_).pop();
                ((*this).pathname_).push('/' as libc::c_char);
                ((*this).pathname_).push(0)
            };
        }
        {
            ((*this).pathname_).append_chars(((*p).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_div_assign(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(p),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn operator_add_assign_33(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        {
            ((*this).pathname_).append_chars(((*p).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_34(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        {
            ((*this).pathname_).append_chars((*s).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_35(
        this: LvalueRef<Self>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        basic_string_operator_PlusEqual_114(
            LvalueRef::bind(&mut (*this).pathname_),
            LvalueRef::bind(&s),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_36(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let __s = ::std::slice::from_raw_parts(s, libc::strlen(s)).to_vec();
            ((*this).pathname_).append_chars(&__s);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_37(
        this: LvalueRef<Self>,
        mut c: libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let mut __tmp_90 = { c };
            ((*this).pathname_).pop();
            ((*this).pathname_).push(__tmp_90);
            ((*this).pathname_).push(0)
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn concat(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_add_assign_33(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(p),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            ((*this).pathname_).clear();
            ((*this).pathname_).push(0)
        };
    }
    pub unsafe fn make_preferred(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn remove_filename(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let _self_: *mut Vec<libc::c_char> = &mut (*this).pathname_;
            let _pos: usize =
                std_filesystem_path::filename_position(LvalueRef::bind((this).cast_const()));
            throwing_basic_string_erase_115(LvalueRef::bind(_self_), _pos, usize::MAX)
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_filename(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let replacement = replacement.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::remove_filename(LvalueRef::bind(this));
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_div_assign(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(replacement),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn replace_extension(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let replacement = replacement.as_ptr() as *const std_filesystem_path;
        let position: usize =
            std_filesystem_path::extension_position(LvalueRef::bind((this).cast_const()));
        if (position) != (usize::MAX) {
            throwing_basic_string_erase_115(
                LvalueRef::bind(&mut (*this).pathname_),
                position,
                usize::MAX,
            );
        }
        if (!(std_filesystem_path::empty(LvalueRef::bind(&raw const (*replacement)))))
            && (((&(*replacement)).pathname_[0_usize] as i32) != (('.' as libc::c_char) as i32))
        {
            {
                ((*this).pathname_).pop();
                ((*this).pathname_).push('.' as libc::c_char);
                ((*this).pathname_).push(0)
            };
        }
        {
            ((*this).pathname_).append_chars(((*replacement).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_filesystem_path>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_filesystem_path;
        let other = other.as_ptr() as *mut std_filesystem_path;
        {
            let _self_: *mut Vec<libc::c_char> = &mut (*this).pathname_;
            let _other: *mut Vec<libc::c_char> = &mut (*other).pathname_;
            basic_string_swap_116(LvalueRef::bind(_self_), LvalueRef::bind(_other))
        };
    }
    pub unsafe fn native(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = this.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(&(*this).pathname_);
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_filesystem_path;
        return ((*this).pathname_).as_ptr();
    }
    pub unsafe fn to_Veclibcc_char(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn generic_string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write({
            temporary!(__tmp_91: std_filesystem_path = ZeroInitialization::zero_init());
            std::mem::replace(
                &mut (*(temporary!(
                    __tmp_91,
                    std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_91,)
                )))
                .pathname_,
                vec![0],
            )
        });
        return;
    }
    pub unsafe fn wstring(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::__cpp2rust_decode(__return, LvalueRef::bind(&(*this).pathname_));
        return;
    }
    pub unsafe fn generic_wstring(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_92: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::wstring(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_92,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_92,)
                    ))),
                ),
                __return,
            )
        };
        return;
    }
    pub unsafe fn u16string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let result: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = __return as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1(__return) ;
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        {
            temporary!(__tmp_93: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            let __range2 : *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = temporary!(__tmp_93, std_filesystem_path::wstring ( LvalueRef::bind(this ) , &raw mut __tmp_93 , ) ) ;
            let mut __begin2 : *mut i32 = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(&raw mut ( * __range2 ) ) , ) ;
            let mut __end2: *mut i32 =
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind(&raw mut (*__range2)),
                );
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let mut c: i32 = *__begin2;
                let mut code: u32 = c as u32;
                if (code) >= (65536_u32) {
                    code = (code).wrapping_sub(65536_u32);
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind(&raw mut ( * result ) ) ,   ( ( 55296_u32 ) . wrapping_add (     ( code ) >> ( 10 )     ) ) as u16   , ) ;
                    code = (56320_u32).wrapping_add((code) & (1023_u32));
                }
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind(&raw mut ( * result ) ) ,   code as u16   , ) ;
            }
        }
        _returned_result.release();
        return;
    }
    pub unsafe fn generic_u16string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_94: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::u16string(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_94,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_94,)
                    ))),
                ),
                __return,
            )
        };
        return;
    }
    pub unsafe fn u32string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        object!(
            wide,
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            |wide| std_filesystem_path::wstring(LvalueRef::bind(this), wide,)
        );
        {
            temporary!(__tmp_95: CxxAllocator<u32> = ZeroInitialization::zero_init());
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_12_1(__return, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const wide ) , ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const wide ) , ) , LvalueRef::bind(temporary!(__tmp_95 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn generic_u32string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_96: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::u32string(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_96,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_96,)
                    ))),
                ),
                __return,
            )
        };
        return;
    }
    pub unsafe fn u8string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_97: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_98: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_99: CxxAllocator<u8> = ZeroInitialization::zero_init());
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_12_1(__return, ParameterObject::bind(temporary!(__tmp_97 = RandomAccessIterator::Vec((( * this ) . pathname_ ).as_ptr().cast_mut()) )) , ParameterObject::bind(temporary!(__tmp_98 = RandomAccessIterator::Vec((( * this ) . pathname_ ).as_ptr().add((( * this ) . pathname_ ).len() - 1).cast_mut()) )) , LvalueRef::bind(temporary!(__tmp_99 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn generic_u8string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_100: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::u8string(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_100,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_100,)
                    ))),
                ),
                __return,
            )
        };
        return;
    }
    pub unsafe fn compare_62(
        this: LvalueRef<Const<Self>>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        return {
            temporary!(__tmp_101: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_101,
                    std_filesystem_path::constructor_5(
                        &raw mut __tmp_101,
                        LvalueRef::bind(s),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_61(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_101),
                )
            }
        };
    }
    pub unsafe fn compare_63(
        this: LvalueRef<Const<Self>>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_102: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_102,
                    std_filesystem_path::constructor_6(
                        &raw mut __tmp_102,
                        s,
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_61(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_102),
                )
            }
        };
    }
    pub unsafe fn compare_64(this: LvalueRef<Const<Self>>, mut s: *const libc::c_char) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_103: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_103,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_103,
                        s,
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_61(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_103),
                )
            }
        };
    }
    pub unsafe fn root_name(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::constructor_1(__return);
        return;
    }
    pub unsafe fn root_directory(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        if std_filesystem_path::has_root_directory(LvalueRef::bind(this)) {
            std_filesystem_path::constructor_7(
                __return,
                c"/".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_1(__return);
        };
        return;
    }
    pub unsafe fn root_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::root_directory(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn relative_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_104: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(__tmp_104, {
                    let _self_: *const Vec<libc::c_char> = &(*this).pathname_;
                    let _pos: usize = std_filesystem_path::relative_position(LvalueRef::bind(this));
                    throwing_basic_string_substr_117(
                        &raw mut __tmp_104,
                        LvalueRef::bind(_self_),
                        _pos,
                        usize::MAX,
                    )
                })),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn parent_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        if !(std_filesystem_path::has_relative_path(LvalueRef::bind(this))) {
            __return.write((*this).clone());
            return;
        }
        let mut end: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        'loop_: while ((end) > (0_usize))
            && (((&(*this)).pathname_[(end).wrapping_sub(1_usize)] as i32)
                == (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        {
            temporary!(__tmp_105: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if ((end) == (0_usize))
                && (std_filesystem_path::has_root_directory(LvalueRef::bind(this)))
            {
                std_filesystem_path::constructor_7(
                    __return,
                    c"/".as_ptr(),
                    std_filesystem_path_format_auto_format,
                );
            } else {
                std_filesystem_path::constructor_4(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_105,
                        throwing_basic_string_substr_117(
                            &raw mut __tmp_105,
                            LvalueRef::bind(&(*this).pathname_),
                            0_usize,
                            end,
                        )
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub unsafe fn filename(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_106: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(__tmp_106, {
                    let _self_: *const Vec<libc::c_char> = &(*this).pathname_;
                    let _pos: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
                    throwing_basic_string_substr_117(
                        &raw mut __tmp_106,
                        LvalueRef::bind(_self_),
                        _pos,
                        usize::MAX,
                    )
                })),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn stem(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let start: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        let end: usize = std_filesystem_path::extension_position(LvalueRef::bind(this));
        {
            temporary!(__tmp_107: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_107,
                    if (end) == (usize::MAX) {
                        throwing_basic_string_substr_117(
                            &raw mut __tmp_107,
                            LvalueRef::bind(&(*this).pathname_),
                            start,
                            usize::MAX,
                        );
                    } else {
                        {
                            let _pos: usize = start;
                            let _n: usize = (end).wrapping_sub(start);
                            throwing_basic_string_substr_117(
                                &raw mut __tmp_107,
                                LvalueRef::bind(&(*this).pathname_),
                                _pos,
                                _n,
                            )
                        };
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn extension(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let start: usize = std_filesystem_path::extension_position(LvalueRef::bind(this));
        {
            temporary!(__tmp_108: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if (start) == (usize::MAX) {
                std_filesystem_path::constructor_1(__return);
            } else {
                std_filesystem_path::constructor_4(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_108,
                        throwing_basic_string_substr_117(
                            &raw mut __tmp_108,
                            LvalueRef::bind(&(*this).pathname_),
                            start,
                            usize::MAX,
                        )
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return ((*this).pathname_).len() <= 1;
    }
    pub unsafe fn has_root_name(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return false;
    }
    pub unsafe fn has_root_directory(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (!(((*this).pathname_).len() <= 1))
            && (((&(*this)).pathname_[0_usize] as i32) == (('/' as libc::c_char) as i32));
    }
    pub unsafe fn has_root_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return std_filesystem_path::has_root_directory(LvalueRef::bind(this));
    }
    pub unsafe fn has_relative_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (std_filesystem_path::relative_position(LvalueRef::bind(this)))
            != (((*this).pathname_).len() - 1);
    }
    pub unsafe fn has_parent_path(this: LvalueRef<Const<Self>>) -> bool {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_109: std_filesystem_path = ZeroInitialization::zero_init());
            !(std_filesystem_path::empty(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_109,
                    std_filesystem_path::parent_path(LvalueRef::bind(this), &raw mut __tmp_109,)
                ))),
            )))
        };
    }
    pub unsafe fn has_filename(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (std_filesystem_path::filename_position(LvalueRef::bind(this)))
            != (((*this).pathname_).len() - 1);
    }
    pub unsafe fn has_stem(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return std_filesystem_path::has_filename(LvalueRef::bind(this));
    }
    pub unsafe fn has_extension(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (std_filesystem_path::extension_position(LvalueRef::bind(this))) != (usize::MAX);
    }
    pub unsafe fn is_absolute(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return std_filesystem_path::has_root_directory(LvalueRef::bind(this));
    }
    pub unsafe fn is_relative(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return !(std_filesystem_path::has_root_directory(LvalueRef::bind(this)));
    }
    pub unsafe fn lexically_proximate(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let base = base.as_ptr() as *const std_filesystem_path;
        object!(result, std_filesystem_path, |result| {
            std_filesystem_path::lexically_relative(
                LvalueRef::bind(this),
                result,
                LvalueRef::bind(base),
            )
        });
        __return.write(
            (*if std_filesystem_path::empty(LvalueRef::bind(&raw const result)) {
                &(*this) as *const std_filesystem_path
            } else {
                &result as *const std_filesystem_path
            })
            .clone(),
        );
        return;
    }
    pub unsafe fn __cpp2rust_quoted(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let mut result: Vec<libc::c_char> = vec!['\"' as libc::c_char; (1_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).pathname_).len() - 1) {
                'for_body: {
                    if (((&(*this)).pathname_[i] as i32) == (('\"' as libc::c_char) as i32))
                        || (((&(*this)).pathname_[i] as i32) == (('\\' as libc::c_char) as i32))
                    {
                        {
                            (result).pop();
                            (result).push('\\' as libc::c_char);
                            (result).push(0)
                        };
                    }
                    {
                        let mut __tmp_110 = { (&(*this)).pathname_[i] };
                        (result).pop();
                        (result).push(__tmp_110);
                        (result).push(0)
                    };
                }
                i.prefix_inc();
            }
        }
        {
            (result).pop();
            (result).push('\"' as libc::c_char);
            (result).push(0)
        };
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    unsafe fn filename_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_filesystem_path;
        let separator: usize = ((*this).pathname_).rfind_chars(&['/' as libc::c_char], usize::MAX);
        return if (separator) == (usize::MAX) {
            0_usize
        } else {
            (separator).wrapping_add(1_usize)
        };
    }
    unsafe fn extension_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_filesystem_path;
        let start: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        let dot: usize = ((*this).pathname_).rfind_chars(&['.' as libc::c_char], usize::MAX);
        if ((dot) == (usize::MAX))
            || ((dot) <= (start))
            || (((dot) == ((start).wrapping_add(1_usize)))
                && (((&(*this)).pathname_[start] as i32) == (('.' as libc::c_char) as i32))
                && (((dot).wrapping_add(1_usize)) == (((*this).pathname_).len() - 1)))
        {
            return usize::MAX;
        }
        return dot;
    }
    unsafe fn relative_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_filesystem_path;
        let mut position: usize = 0_usize;
        'loop_: while ((position) < (((*this).pathname_).len() - 1))
            && (((&(*this)).pathname_[position] as i32) == (('/' as libc::c_char) as i32))
        {
            position.prefix_inc();
        }
        return position;
    }
    unsafe fn __cpp2rust_encode(
        __return: *mut Vec<libc::c_char>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let s = s.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while   ( i ) < ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const ( * s ) ) , ) )   { 'for_body: { let c : u32 =   ( * ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_49 ( LvalueRef::bind(&raw const ( * s ) ) , i , ) ).as_ptr() as *const i32 ) ) as u32   ;
;
;
if   ( c ) < ( 128_u32 )   { {(result ).pop(); (result ).push(   c as libc::c_char    ); (result ).push(0)} ;
break 'for_body ;
} if   ( c ) < ( 2048_u32 )   { {(result ).pop(); (result ).push(   (   ( 192_u32 ) | (     ( c ) >> ( 6 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} else { if   ( c ) < ( 65536_u32 )   { {(result ).pop(); (result ).push(   (   ( 224_u32 ) | (     ( c ) >> ( 12 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} else { {(result ).pop(); (result ).push(   (   ( 240_u32 ) | (     ( c ) >> ( 18 )     )   ) as libc::c_char    ); (result ).push(0)} ;
{(result ).pop(); (result ).push(   (   ( 128_u32 ) | (     (     ( c ) >> ( 12 )     ) & ( 63_u32 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} {(result ).pop(); (result ).push(   (   ( 128_u32 ) | (     (     ( c ) >> ( 6 )     ) & ( 63_u32 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} {(result ).pop(); (result ).push(   (   ( 128_u32 ) | (     ( c ) & ( 63_u32 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} i .prefix_inc() ;
}
        }
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    unsafe fn generic(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut __begin2: RandomAccessIterator<libc::c_char> =
                RandomAccessIterator::Vec(((*this).pathname_).as_ptr().cast_mut());
            let mut __end2: RandomAccessIterator<libc::c_char> = RandomAccessIterator::Vec(
                ((*this).pathname_)
                    .as_ptr()
                    .add(((*this).pathname_).len() - 1)
                    .cast_mut(),
            );
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let mut c: libc::c_char =
                    *((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                        as *const libc::c_char);
                if ((c as i32) != (('/' as libc::c_char) as i32))
                    || ((result).len() <= 1)
                    || (((*{
                        let __n = (result).len() - 2;
                        &mut (result)[__n]
                    }) as i32)
                        != (('/' as libc::c_char) as i32))
                {
                    {
                        (result).pop();
                        (result).push(c);
                        (result).push(0)
                    };
                }
            }
        }
        std_filesystem_path::constructor_5(
            __return,
            LvalueRef::bind(&result),
            std_filesystem_path_format_auto_format,
        );
        return;
    }
}
impl MoveAssignable for std_filesystem_path {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_filesystem_path>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let other = other.as_ptr() as *mut std_filesystem_path;
        if (this) != (other) {
            {
                (*this).pathname_ = std::mem::replace(&mut (*other).pathname_, vec![0]);
            };
            {
                ((*other).pathname_).clear();
                ((*other).pathname_).push(0)
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_118(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path_iterator;
    let b = b.as_ptr() as *const std_filesystem_path_iterator;
    return (((*a).path_) == ((*b).path_)) && (((*a).position_) == ((*b).position_));
}
pub unsafe fn operator_ne_119(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path_iterator;
    let b = b.as_ptr() as *const std_filesystem_path_iterator;
    return !({
        let _a: *const std_filesystem_path_iterator = a;
        operator_eq_118(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_path_iterator {
    path_: *const std_filesystem_path,
    position_: usize,
    element_: std_filesystem_path,
}
impl std_filesystem_path_iterator {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).path_).write(std::ptr::null());
        (&raw mut (*this).position_).write(0_usize);
        std_filesystem_path::constructor_1(&raw mut (*this).element_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element_));
            }
        });
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut p: *const std_filesystem_path,
        mut position: usize,
    ) {
        (&raw mut (*this).path_).write(p);
        (&raw mut (*this).position_).write(position);
        std_filesystem_path::constructor_1(&raw mut (*this).element_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element_));
            }
        });
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_path_iterator;
        return LvalueRef::bind(&(*this).element_);
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const std_filesystem_path {
        let this = this.as_ptr() as *const std_filesystem_path_iterator;
        return &(*this).element_ as *const std_filesystem_path;
    }
    pub unsafe fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s: *const Vec<libc::c_char> =
            (std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>;
        let size: usize = (*s).len() - 1;
        if (((*this).position_) < (size))
            && (((&(*s))[(*this).position_] as i32) != (('/' as libc::c_char) as i32))
        {
            (*this).position_ = (*s).find_chars(&['/' as libc::c_char], (*this).position_);
            if ((*this).position_) == (usize::MAX) {
                (*this).position_ = (size).wrapping_add(1_usize);
            } else {
                std_filesystem_path_iterator::skip_separators(
                    LvalueRef::bind(this),
                    LvalueRef::bind(s),
                );
            }
        } else if ((*this).position_) < (size) {
            std_filesystem_path_iterator::skip_separators(
                LvalueRef::bind(this),
                LvalueRef::bind(s),
            );
            if ((*this).position_) == (size) {
                (*this).position_ = (size).wrapping_add(1_usize);
            }
        } else {
            (*this).position_ = (size).wrapping_add(1_usize);
        }
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        __return: *mut std_filesystem_path_iterator,
        mut _a0: i32,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let old: *mut std_filesystem_path_iterator = __return as *mut std_filesystem_path_iterator;
        __return.write((*this).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut (*this)));
        _returned_old.release();
        return;
    }
    pub unsafe fn operator_dec_7(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s: *const Vec<libc::c_char> =
            (std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>;
        let mut end: usize = (*this).position_;
        if (end) > ((*s).len() - 1) {
            end = (*s).len() - 1;
            if (((&(*s))[(end).wrapping_sub(1_usize)] as i32) == (('/' as libc::c_char) as i32))
                && (std_filesystem_path::has_relative_path(LvalueRef::bind(
                    &raw const (*(*this).path_),
                )))
            {
                (*this).position_ = end;
                std_filesystem_path_iterator::load(LvalueRef::bind(this));
                return LvalueRef::bind(&mut (*this));
            }
        }
        'loop_: while ((end) > (0_usize))
            && (((&(*s))[(end).wrapping_sub(1_usize)] as i32) == (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        'loop_: while ((end) > (0_usize))
            && (((&(*s))[(end).wrapping_sub(1_usize)] as i32) != (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        (*this).position_ = end;
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_dec_8(
        this: LvalueRef<Self>,
        __return: *mut std_filesystem_path_iterator,
        mut _a0: i32,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let old: *mut std_filesystem_path_iterator = __return as *mut std_filesystem_path_iterator;
        __return.write((*this).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind(&raw mut (*this)));
        _returned_old.release();
        return;
    }
    unsafe fn skip_separators(this: LvalueRef<Self>, s: LvalueRef<Const<Vec<libc::c_char>>>) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        'loop_: while (((*this).position_) < ((*s).len() - 1))
            && (((&(*s))[(*this).position_] as i32) == (('/' as libc::c_char) as i32))
        {
            (*this).position_.prefix_inc();
        }
    }
    unsafe fn load(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s: *const Vec<libc::c_char> =
            (std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>;
        if ((*this).position_) >= ((*s).len() - 1) {
            std_filesystem_path::clear(LvalueRef::bind(&raw mut (*this).element_));
        } else if ((&(*s))[(*this).position_] as i32) == (('/' as libc::c_char) as i32) {
            std_filesystem_path::operator_assign_25(
                LvalueRef::bind(&raw mut (*this).element_),
                c"/".as_ptr(),
            );
        } else {
            let mut end: usize = (*s).find_chars(&['/' as libc::c_char], (*this).position_);
            if (end) == (usize::MAX) {
                end = (*s).len() - 1;
            }
            {
                temporary!(__tmp_111: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_111, {
                        let _pos: usize = (*this).position_;
                        let _n: usize = (end).wrapping_sub((*this).position_);
                        throwing_basic_string_substr_117(
                            &raw mut __tmp_111,
                            LvalueRef::bind(s),
                            _pos,
                            _n,
                        )
                    });
                    std_filesystem_path::operator_assign_23(
                        LvalueRef::bind(&raw mut (*this).element_),
                        RvalueRef::bind(&mut __tmp_111),
                    )
                }
            };
        }
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_filesystem_path_iterator>) {
        let _a0 = _a0.as_ptr() as *mut std_filesystem_path_iterator;
        (&raw mut (*this).path_).write((*_a0).path_);
        (&raw mut (*this).position_).write((*_a0).position_);
        std_filesystem_path::constructor_3(
            &raw mut (*this).element_,
            RvalueRef::bind(&mut (*_a0).element_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).element_));
            }
        });
    }
}
impl IteratorTraits for std_filesystem_path_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = *const std_filesystem_path;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std_filesystem_path {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path_iterator) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path_iterator::constructor_2(
            __return,
            this,
            if std_filesystem_path::empty(LvalueRef::bind(this)) {
                1
            } else {
                0
            } as usize,
        );
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn end(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path_iterator) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path_iterator::constructor_2(
            __return,
            this,
            (((*this).pathname_).len() - 1).wrapping_add(1_usize),
        );
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn compare_61(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        if (std_filesystem_path::has_root_directory(LvalueRef::bind(this)) as i32)
            != (std_filesystem_path::has_root_directory(LvalueRef::bind(&raw const (*p))) as i32)
        {
            return if std_filesystem_path::has_root_directory(LvalueRef::bind(this)) {
                1
            } else {
                -1_i32
            };
        }
        object!(a, std_filesystem_path_iterator, |a| {
            std_filesystem_path::begin(LvalueRef::bind(this), a)
        });
        object!(b, std_filesystem_path_iterator, |b| {
            std_filesystem_path::begin(LvalueRef::bind(&raw const (*p)), b)
        });
        object!(a_end, std_filesystem_path_iterator, |a_end| {
            std_filesystem_path::end(LvalueRef::bind(this), a_end)
        });
        object!(b_end, std_filesystem_path_iterator, |b_end| {
            std_filesystem_path::end(LvalueRef::bind(&raw const (*p)), b_end)
        });
        'loop_: while ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_119(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_119(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) {
            let order: i32 = (*((std_filesystem_path::native(LvalueRef::bind(
                &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                    &raw const a,
                ))),
            )))
            .as_ptr() as *const Vec<libc::c_char>))
                .compare_chars(
                    (*((std_filesystem_path::native(LvalueRef::bind(
                        &raw const (*std_filesystem_path_iterator::operator_arrow(
                            LvalueRef::bind(&raw const b),
                        )),
                    )))
                    .as_ptr() as *const Vec<libc::c_char>))
                        .chars(),
                ) as i32;
            if (order) != (0) {
                return order;
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        return if {
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_119(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        } {
            1
        } else {
            if {
                let _a: *const std_filesystem_path_iterator = &b;
                operator_ne_119(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
            } {
                -1_i32
            } else {
                0
            }
        };
    }
}
impl std_filesystem_path {
    pub unsafe fn lexically_normal(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        if std_filesystem_path::empty(LvalueRef::bind(this)) {
            std_filesystem_path::constructor_1(__return);
            return;
        }
        let absolute: bool = std_filesystem_path::has_root_directory(LvalueRef::bind(this));
        object!(names, CxxVector<Vec<libc::c_char>>, |names| {
            Constructor::construct(names, ())
        });
        let mut is_directory: bool = false;
        {
            object!(it, std_filesystem_path_iterator, |it| {
                std_filesystem_path::begin(LvalueRef::bind(this), it)
            });
            'loop_: while {
                temporary!(__tmp_112: std_filesystem_path_iterator = ZeroInitialization::zero_init());
                {
                    let _a: *const std_filesystem_path_iterator = &it;
                    temporary!(
                        __tmp_112,
                        std_filesystem_path::end(LvalueRef::bind(this), &raw mut __tmp_112,)
                    );
                    operator_ne_119(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_112))
                }
            } {
                'for_body: {
                    let name: *const Vec<libc::c_char> =
                        (std_filesystem_path::native(LvalueRef::bind(
                            &raw const (*std_filesystem_path_iterator::operator_arrow(
                                LvalueRef::bind(&raw const it),
                            )),
                        )))
                        .as_ptr() as *const Vec<libc::c_char>;
                    if (*name) == {
                        std::slice::from_raw_parts(
                            c"/".as_ptr(),
                            (0..).take_while(|&i| *(c"/".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    } {
                        break 'for_body;
                    }
                    if ((*name).len() <= 1)
                        || ((*name) == {
                            std::slice::from_raw_parts(
                                c".".as_ptr(),
                                (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        })
                    {
                        is_directory = true;
                    } else if !((*name) == {
                        std::slice::from_raw_parts(
                            c"..".as_ptr(),
                            (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }) {
                        CxxVector::push_back(
                            (&mut names).bind_lvalue(),
                            (name).bind_lvalue_const(),
                        );
                        is_directory = false;
                    } else if (!((names).empty()))
                        && (!((*(names).back()) == {
                            std::slice::from_raw_parts(
                                c"..".as_ptr(),
                                (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }))
                    {
                        CxxVector::pop_back((&mut names).bind_lvalue());
                        is_directory = true;
                    } else if !(absolute) {
                        CxxVector::push_back(
                            (&mut names).bind_lvalue(),
                            (name).bind_lvalue_const(),
                        );
                        is_directory = false;
                    }
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut it));
            }
        }
        let mut result: Vec<libc::c_char> = {
            let mut __tmp_113 = {
                if absolute {
                    c"/".as_ptr()
                } else {
                    c"".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_113,
                (0..).take_while(|&i| *(__tmp_113).add(i) != 0).count() + 1,
            )
            .to_vec()
        };
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((names).size()) {
                'for_body: {
                    if (i) > (0_usize) {
                        {
                            (result).pop();
                            (result).push('/' as libc::c_char);
                            (result).push(0)
                        };
                    }
                    {
                        (result).append_chars((*(names).element(i)).chars());
                    };
                }
                i.prefix_inc();
            }
        }
        if (is_directory)
            && (!((names).empty()))
            && (!((*(names).back()) == {
                std::slice::from_raw_parts(
                    c"..".as_ptr(),
                    (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }))
        {
            {
                (result).pop();
                (result).push('/' as libc::c_char);
                (result).push(0)
            };
        }
        if (result).len() <= 1 {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_5(
                __return,
                LvalueRef::bind(&result),
                std_filesystem_path_format_auto_format,
            );
        };
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn lexically_relative(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let base = base.as_ptr() as *const std_filesystem_path;
        if (std_filesystem_path::is_absolute(LvalueRef::bind(this)) as i32)
            != (std_filesystem_path::is_absolute(LvalueRef::bind(&raw const (*base))) as i32)
        {
            std_filesystem_path::constructor_1(__return);
            return;
        }
        object!(a, std_filesystem_path_iterator, |a| {
            std_filesystem_path::begin(LvalueRef::bind(this), a)
        });
        object!(b, std_filesystem_path_iterator, |b| {
            std_filesystem_path::begin(LvalueRef::bind(&raw const (*base)), b)
        });
        object!(a_end, std_filesystem_path_iterator, |a_end| {
            std_filesystem_path::end(LvalueRef::bind(this), a_end)
        });
        object!(b_end, std_filesystem_path_iterator, |b_end| {
            std_filesystem_path::end(LvalueRef::bind(&raw const (*base)), b_end)
        });
        'loop_: while ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_119(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_119(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) && ({
            let _a: *const std_filesystem_path =
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const a)))
                    .as_ptr() as *const std_filesystem_path));
            let _b: *const std_filesystem_path =
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const b)))
                    .as_ptr() as *const std_filesystem_path));
            operator_eq_109(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        if ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_eq_118(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_eq_118(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let mut depth: i32 = 0;
        'loop_: while {
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_119(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        } {
            'for_body: {
                if (*((std_filesystem_path::native(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))
                .as_ptr() as *const Vec<libc::c_char>))
                    == {
                        std::slice::from_raw_parts(
                            c"..".as_ptr(),
                            (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                {
                    depth.prefix_dec();
                } else if (!(std_filesystem_path::empty(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))) && (!((*((std_filesystem_path::native(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))
                .as_ptr() as *const Vec<libc::c_char>))
                    == {
                        std::slice::from_raw_parts(
                            c".".as_ptr(),
                            (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }))
                {
                    depth.prefix_inc();
                }
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        if ((depth) == (0))
            && (({
                let _a: *const std_filesystem_path_iterator = &a;
                operator_eq_118(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
            }) || (std_filesystem_path::empty(LvalueRef::bind(
                &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                    &raw const a,
                ))),
            ))))
        {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
        std_filesystem_path::constructor_1(__return);
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        if (depth) >= (0) {
            'loop_: while (depth) > (0) {
                'for_body: {
                    {
                        temporary!(__tmp_114: std_filesystem_path = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_114,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_114,
                                    c"..".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std_filesystem_path::operator_div_assign(
                                LvalueRef::bind(&raw mut (*result)),
                                LvalueRef::bind(&mut __tmp_114),
                            )
                        }
                    };
                }
                depth.prefix_dec();
            }
            'loop_: while {
                let _a: *const std_filesystem_path_iterator = &a;
                operator_ne_119(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
            } {
                'for_body: {
                    std_filesystem_path::operator_div_assign(
                        LvalueRef::bind(&raw mut (*result)),
                        LvalueRef::bind(
                            &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                &raw const a,
                            )))
                            .as_ptr()
                                as *const std_filesystem_path)),
                        ),
                    );
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            }
        }
        _returned_result.release();
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_filesystem_error___state {
    pub path1: std_filesystem_path,
    pub path2: std_filesystem_path,
    pub what: Vec<libc::c_char>,
}
impl std_filesystem_filesystem_error___state {
    pub unsafe fn constructor_1(
        this: *mut Self,
        p1: LvalueRef<Const<std_filesystem_path>>,
        p2: LvalueRef<Const<std_filesystem_path>>,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let p1 = p1.as_ptr() as *const std_filesystem_path;
        let p2 = p2.as_ptr() as *const std_filesystem_path;
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).path1).write((*p1).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path1));
            }
        });
        (&raw mut (*this).path2).write((*p2).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path2));
            }
        });
        (&raw mut (*this).what).write((*text).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).what));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_filesystem_filesystem_error___state>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_filesystem_filesystem_error___state;
        std_filesystem_path::constructor_3(
            &raw mut (*this).path1,
            RvalueRef::bind(&mut (*_a0).path1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path1));
            }
        });
        std_filesystem_path::constructor_3(
            &raw mut (*this).path2,
            RvalueRef::bind(&mut (*_a0).path2),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path2));
            }
        });
        (&raw mut (*this).what).write(std::mem::replace(&mut (*_a0).what, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).what));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std_filesystem_filesystem_error {
    pub __base: std_system_error,
    state_: std_shared_ptr_const_std_filesystem_filesystem_error___state_,
}
impl std_filesystem_filesystem_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_filesystem_filesystem_error>(
            c"NSt10filesystem16filesystem_errorE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std_filesystem_filesystem_error,
                __base.__base.__base
            ) as *mut std_filesystem_filesystem_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_filesystem_filesystem_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return (base_ptr!(__p, __base) as *mut std_system_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base.__base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_filesystem_filesystem_error,
                __base.__base.__base
            ) as *mut std_filesystem_filesystem_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_filesystem_filesystem_error,
                __base.__base.__base
            ) as *mut std_filesystem_filesystem_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_filesystem_filesystem_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_filesystem_filesystem_error,
                __base.__base.__base
            )
                as *const std_filesystem_filesystem_error))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_filesystem_filesystem_error>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_filesystem_filesystem_error,
            __base.__base.__base
        ) as *const std_exception))
    }
}
impl std_filesystem_filesystem_error {
    unsafe fn delete_virtual(__p: *mut std_filesystem_filesystem_error) {
        let __p = base_ptr!(__p, __base.__base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_filesystem_filesystem_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_filesystem_filesystem_error>) {
        let __p = this.as_ptr() as *mut std_filesystem_filesystem_error;
        let __p = base_ptr!(__p, __base.__base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_filesystem_filesystem_error {
    pub unsafe fn constructor_1(
        this: *mut Self,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
        mut ec: std_error_code,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_system_error::constructor_2(&raw mut (*this).__base, ec, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_116: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(__tmp_117: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(__tmp_120: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_118: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_115: std_shared_ptr_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_13_1(
                &raw mut (*this).state_,
                RvalueRef::bind(temporary!(__tmp_115, {
                    temporary!(
                        __tmp_116,
                        std_filesystem_path::constructor_1(&raw mut __tmp_116)
                    );
                    temporary!(
                        __tmp_117,
                        std_filesystem_path::constructor_1(&raw mut __tmp_117)
                    );
                    temporary!(
                        __tmp_118 = match (
                            temporary!(
                                __tmp_120 = std::slice::from_raw_parts(
                                    c"filesystem error: ".as_ptr(),
                                    (0..)
                                        .take_while(
                                            |&i| *(c"filesystem error: ".as_ptr()).add(i) != 0
                                        )
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            ) as *mut Vec<libc::c_char>,
                            {
                                std_runtime_error::what(LvalueRef::bind(
                                    &raw const (*this).__base.__base,
                                ))
                            },
                        ) {
                            (__tmp_119, mut __tmp_121) => {
                                {
                                    let mut __tmp2 = std::mem::replace(&mut (*__tmp_119), vec![0]);
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        __tmp_121,
                                        (0..).position(|i| *(__tmp_121).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                }
                            }
                        }
                    );
                    make_shared_98(
                        &raw mut __tmp_115,
                        RvalueRef::bind(&mut __tmp_116),
                        RvalueRef::bind(&mut __tmp_117),
                        RvalueRef::bind(&mut __tmp_118),
                    )
                })),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        mut ec: std_error_code,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        let p1 = p1.as_ptr() as *const std_filesystem_path;
        std_system_error::constructor_2(&raw mut (*this).__base, ec, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_123: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(__tmp_126: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_124: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_122: std_shared_ptr_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_13_1(
                &raw mut (*this).state_,
                RvalueRef::bind(temporary!(__tmp_122, {
                    let _args_0: *const std_filesystem_path = p1;
                    temporary!(
                        __tmp_123,
                        std_filesystem_path::constructor_1(&raw mut __tmp_123)
                    );
                    temporary!(
                        __tmp_124 = {
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = match (
                                        temporary!(
                                            __tmp_126 = std::slice::from_raw_parts(
                                                c"filesystem error: ".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"filesystem error: "
                                                        .as_ptr())
                                                    .add(i)
                                                        != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()
                                        )
                                            as *mut Vec<libc::c_char>,
                                        {
                                            std_runtime_error::what(LvalueRef::bind(
                                                &raw const (*this).__base.__base,
                                            ))
                                        },
                                    ) {
                                        (__tmp_125, mut __tmp_127) => {
                                            let mut __tmp2 =
                                                std::mem::replace(&mut (*__tmp_125), vec![0]);
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                __tmp_127,
                                                (0..)
                                                    .position(|i| *(__tmp_127).add(i) == 0)
                                                    .unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        }
                                    };
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        c" [".as_ptr(),
                                        (0..).position(|i| *(c" [".as_ptr()).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*((std_filesystem_path::native(LvalueRef::bind(
                                        &raw const (*p1),
                                    )))
                                    .as_ptr()
                                        as *const Vec<libc::c_char>))
                                        .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c"]".as_ptr(),
                                (0..).position(|i| *(c"]".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        }
                    );
                    make_shared_99(
                        &raw mut __tmp_122,
                        LvalueRef::bind(_args_0),
                        RvalueRef::bind(&mut __tmp_123),
                        RvalueRef::bind(&mut __tmp_124),
                    )
                })),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        p2: LvalueRef<Const<std_filesystem_path>>,
        mut ec: std_error_code,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        let p1 = p1.as_ptr() as *const std_filesystem_path;
        let p2 = p2.as_ptr() as *const std_filesystem_path;
        std_system_error::constructor_2(&raw mut (*this).__base, ec, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_131: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_129: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_128: std_shared_ptr_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_13_1(
                &raw mut (*this).state_,
                RvalueRef::bind(temporary!(__tmp_128, {
                    let _args_0: *const std_filesystem_path = p1;
                    let _args_1: *const std_filesystem_path = p2;
                    temporary!(
                        __tmp_129 = {
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __s = {
                                            let mut __tmp2 = match (
                                                temporary!(
                                                    __tmp_131 = std::slice::from_raw_parts(
                                                        c"filesystem error: ".as_ptr(),
                                                        (0..)
                                                            .take_while(|&i| {
                                                                *(c"filesystem error: ".as_ptr())
                                                                    .add(i)
                                                                    != 0
                                                            })
                                                            .count()
                                                            + 1
                                                    )
                                                    .to_vec()
                                                )
                                                    as *mut Vec<libc::c_char>,
                                                {
                                                    std_runtime_error::what(LvalueRef::bind(
                                                        &raw const (*this).__base.__base,
                                                    ))
                                                },
                                            ) {
                                                (__tmp_130, mut __tmp_132) => {
                                                    let mut __tmp2 = std::mem::replace(
                                                        &mut (*__tmp_130),
                                                        vec![0],
                                                    );
                                                    __tmp2.pop();
                                                    __tmp2.extend_from_slice(
                                                        ::std::slice::from_raw_parts(
                                                            __tmp_132,
                                                            (0..)
                                                                .position(|i| {
                                                                    *(__tmp_132).add(i) == 0
                                                                })
                                                                .unwrap(),
                                                        ),
                                                    );
                                                    __tmp2.push(0);
                                                    __tmp2
                                                }
                                            };
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                c" [".as_ptr(),
                                                (0..)
                                                    .position(|i| *(c" [".as_ptr()).add(i) == 0)
                                                    .unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __s.append_chars(
                                            (*((std_filesystem_path::native(LvalueRef::bind(
                                                &raw const (*p1),
                                            )))
                                            .as_ptr()
                                                as *const Vec<libc::c_char>))
                                                .chars(),
                                        );
                                        __s
                                    };
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        c"] [".as_ptr(),
                                        (0..).position(|i| *(c"] [".as_ptr()).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*((std_filesystem_path::native(LvalueRef::bind(
                                        &raw const (*p2),
                                    )))
                                    .as_ptr()
                                        as *const Vec<libc::c_char>))
                                        .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c"]".as_ptr(),
                                (0..).position(|i| *(c"]".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        }
                    );
                    make_shared_100(
                        &raw mut __tmp_128,
                        LvalueRef::bind(_args_0),
                        LvalueRef::bind(_args_1),
                        RvalueRef::bind(&mut __tmp_129),
                    )
                })),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std_filesystem_filesystem_error>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_filesystem_filesystem_error;
        std_system_error::constructor_8(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_10(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
            }
        });
    }
    pub unsafe fn path1(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_filesystem_error;
        return LvalueRef::bind(
            &(*std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .path1,
        );
    }
    pub unsafe fn path2(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_filesystem_error;
        return LvalueRef::bind(
            &(*std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .path2,
        );
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_filesystem_filesystem_error;
        return ((*std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
            LvalueRef::bind(&raw const (*this).state_),
        ))
        .what)
            .as_ptr();
    }
}
impl std_filesystem_path {
    unsafe fn __cpp2rust_decode(
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        let result: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = __return as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return,
        );
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*s).len() - 1) {
            let first: u32 = ((&(*s))[i] as u8) as u32;
            let length: usize = if (first) < (128_u32) {
                1
            } else {
                if (first) < (194_u32) {
                    0
                } else {
                    if (first) < (224_u32) {
                        2
                    } else {
                        if (first) < (240_u32) {
                            3
                        } else {
                            if (first) < (245_u32) { 4 } else { 0 }
                        }
                    }
                }
            } as usize;
            let mut c: u32 = if (length) == (1_usize) {
                first
            } else {
                (first) & ((255_u32) >> ((length).wrapping_add(1_usize)))
            };
            let mut valid: bool =
                ((length) != (0_usize)) && (((i).wrapping_add(length)) <= ((*s).len() - 1));
            {
                let mut j: usize = 1_usize;
                'loop_: while (valid) && ((j) < (length)) {
                    'for_body: {
                        let next: u32 = ((&(*s))[(i).wrapping_add(j)] as u8) as u32;
                        valid = ((next) & (192_u32)) == (128_u32);
                        c = ((c) << (6)) | ((next) & (63_u32));
                    }
                    j.prefix_inc();
                }
            }
            if (!(valid))
                || (((length) == (3_usize))
                    && (((c) < (2048_u32)) || (((c) >= (55296_u32)) && ((c) < (57344_u32)))))
                || (((length) == (4_usize)) && (((c) < (65536_u32)) || ((c) > (1114111_u32))))
            {
                {
                    temporary!(__tmp_133: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_filesystem_filesystem_error =
                                Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                            std_filesystem_filesystem_error::constructor_1(
                                __p,
                                LvalueRef::bind(temporary!(
                                    __tmp_133 = std::slice::from_raw_parts(
                                        c"Cannot convert character sequence".as_ptr(),
                                        (0..)
                                            .take_while(|&i| *(c"Cannot convert character sequence"
                                                .as_ptr())
                                            .add(i)
                                                != 0)
                                            .count()
                                            + 1
                                    )
                                    .to_vec()
                                )),
                                make_error_code_93(std_errc_illegal_byte_sequence),
                            );
                            __p
                        },
                        "filesystem_error",
                        [
                            ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                            }),
                            ("St9exception", |__p| {
                                Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                            }),
                        ],
                    )
                };
            }
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut (*result)),
                c as i32,
            );
            i = (i).wrapping_add(length);
        }
        _returned_result.release();
        return;
    }
}
pub type std_filesystem_file_type = i8;
pub const std_filesystem_file_type_none: std_filesystem_file_type = 0;
pub const std_filesystem_file_type_not_found: std_filesystem_file_type = -1;
pub const std_filesystem_file_type_regular: std_filesystem_file_type = 1;
pub const std_filesystem_file_type_directory: std_filesystem_file_type = 2;
pub const std_filesystem_file_type_symlink: std_filesystem_file_type = 3;
pub const std_filesystem_file_type_block: std_filesystem_file_type = 4;
pub const std_filesystem_file_type_character: std_filesystem_file_type = 5;
pub const std_filesystem_file_type_fifo: std_filesystem_file_type = 6;
pub const std_filesystem_file_type_socket: std_filesystem_file_type = 7;
pub const std_filesystem_file_type_unknown: std_filesystem_file_type = 8;
pub type std_filesystem_perms = u32;
pub const std_filesystem_perms_none: std_filesystem_perms = 0;
pub const std_filesystem_perms_owner_read: std_filesystem_perms = 256;
pub const std_filesystem_perms_owner_write: std_filesystem_perms = 128;
pub const std_filesystem_perms_owner_exec: std_filesystem_perms = 64;
pub const std_filesystem_perms_owner_all: std_filesystem_perms = 448;
pub const std_filesystem_perms_group_read: std_filesystem_perms = 32;
pub const std_filesystem_perms_group_write: std_filesystem_perms = 16;
pub const std_filesystem_perms_group_exec: std_filesystem_perms = 8;
pub const std_filesystem_perms_group_all: std_filesystem_perms = 56;
pub const std_filesystem_perms_others_read: std_filesystem_perms = 4;
pub const std_filesystem_perms_others_write: std_filesystem_perms = 2;
pub const std_filesystem_perms_others_exec: std_filesystem_perms = 1;
pub const std_filesystem_perms_others_all: std_filesystem_perms = 7;
pub const std_filesystem_perms_all: std_filesystem_perms = 511;
pub const std_filesystem_perms_set_uid: std_filesystem_perms = 2048;
pub const std_filesystem_perms_set_gid: std_filesystem_perms = 1024;
pub const std_filesystem_perms_sticky_bit: std_filesystem_perms = 512;
pub const std_filesystem_perms_mask: std_filesystem_perms = 4095;
pub const std_filesystem_perms_unknown: std_filesystem_perms = 65535;
pub unsafe fn operator_bitand_120(
    mut a: std_filesystem_perms,
    mut b: std_filesystem_perms,
) -> std_filesystem_perms {
    return ((a as u32) & (b as u32)) as std_filesystem_perms;
}
pub unsafe fn operator_bitor_121(
    mut a: std_filesystem_perms,
    mut b: std_filesystem_perms,
) -> std_filesystem_perms {
    return ((a as u32) | (b as u32)) as std_filesystem_perms;
}
pub unsafe fn operator_bitnot_122(mut a: std_filesystem_perms) -> std_filesystem_perms {
    return (!(a as u32)) as std_filesystem_perms;
}
pub unsafe fn operator_bitand_assign_123(
    a: LvalueRef<std_filesystem_perms>,
    mut b: std_filesystem_perms,
) -> LvalueRef<std_filesystem_perms> {
    let a = a.as_ptr() as *mut std_filesystem_perms;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std_filesystem_perms = *a;
                    operator_bitand_120(_a, b)
                }
            },
            a as *mut std_filesystem_perms,
        ) {
            (__tmp_135, __tmp_134) => {
                __tmp_134.write(__tmp_135);
                __tmp_134
            }
        },
    );
}
pub unsafe fn operator_bitor_assign_124(
    a: LvalueRef<std_filesystem_perms>,
    mut b: std_filesystem_perms,
) -> LvalueRef<std_filesystem_perms> {
    let a = a.as_ptr() as *mut std_filesystem_perms;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std_filesystem_perms = *a;
                    operator_bitor_121(_a, b)
                }
            },
            a as *mut std_filesystem_perms,
        ) {
            (__tmp_137, __tmp_136) => {
                __tmp_136.write(__tmp_137);
                __tmp_136
            }
        },
    );
}
pub type std_filesystem_perm_options = u32;
pub const std_filesystem_perm_options_replace: std_filesystem_perm_options = 1;
pub const std_filesystem_perm_options_add: std_filesystem_perm_options = 2;
pub const std_filesystem_perm_options_remove: std_filesystem_perm_options = 4;
pub const std_filesystem_perm_options_nofollow: std_filesystem_perm_options = 8;
pub unsafe fn operator_bitand_125(
    mut a: std_filesystem_perm_options,
    mut b: std_filesystem_perm_options,
) -> std_filesystem_perm_options {
    return ((a as u32) & (b as u32)) as std_filesystem_perm_options;
}
pub type std_filesystem_copy_options = u16;
pub const std_filesystem_copy_options_none: std_filesystem_copy_options = 0;
pub const std_filesystem_copy_options_skip_existing: std_filesystem_copy_options = 1;
pub const std_filesystem_copy_options_overwrite_existing: std_filesystem_copy_options = 2;
pub const std_filesystem_copy_options_update_existing: std_filesystem_copy_options = 4;
pub const std_filesystem_copy_options_recursive: std_filesystem_copy_options = 8;
pub const std_filesystem_copy_options_copy_symlinks: std_filesystem_copy_options = 16;
pub const std_filesystem_copy_options_skip_symlinks: std_filesystem_copy_options = 32;
pub const std_filesystem_copy_options_directories_only: std_filesystem_copy_options = 64;
pub const std_filesystem_copy_options_create_symlinks: std_filesystem_copy_options = 128;
pub const std_filesystem_copy_options_create_hard_links: std_filesystem_copy_options = 256;
pub unsafe fn operator_bitand_126(
    mut a: std_filesystem_copy_options,
    mut b: std_filesystem_copy_options,
) -> std_filesystem_copy_options {
    return (((a as u16) as i32) & ((b as u16) as i32)) as std_filesystem_copy_options;
}
pub unsafe fn operator_bitor_127(
    mut a: std_filesystem_copy_options,
    mut b: std_filesystem_copy_options,
) -> std_filesystem_copy_options {
    return (((a as u16) as i32) | ((b as u16) as i32)) as std_filesystem_copy_options;
}
pub type std_filesystem_directory_options = u8;
pub const std_filesystem_directory_options_none: std_filesystem_directory_options = 0;
pub const std_filesystem_directory_options_follow_directory_symlink:
    std_filesystem_directory_options = 1;
pub const std_filesystem_directory_options_skip_permission_denied:
    std_filesystem_directory_options = 2;
pub unsafe fn operator_bitand_128(
    mut a: std_filesystem_directory_options,
    mut b: std_filesystem_directory_options,
) -> std_filesystem_directory_options {
    return (((a as u8) as i32) & ((b as u8) as i32)) as std_filesystem_directory_options;
}
pub unsafe fn operator_eq_129(
    _a0: LvalueRef<Const<std_filesystem_space_info>>,
    _a1: LvalueRef<Const<std_filesystem_space_info>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const std_filesystem_space_info;
    let _a1 = _a1.as_ptr() as *const std_filesystem_space_info;
    return (((*_a0).capacity) == ((*_a1).capacity))
        && ((((*_a0).free) == ((*_a1).free)) && (((*_a0).available) == ((*_a1).available)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_filesystem_space_info {
    pub capacity: u64,
    pub free: u64,
    pub available: u64,
}
pub unsafe fn operator_eq_130(
    a: LvalueRef<Const<std_filesystem_file_status>>,
    b: LvalueRef<Const<std_filesystem_file_status>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_file_status;
    let b = b.as_ptr() as *const std_filesystem_file_status;
    return (((*a).type__) == ((*b).type__)) && (((*a).perms_) == ((*b).perms_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_filesystem_file_status {
    type__: std_filesystem_file_type,
    perms_: std_filesystem_perms,
}
impl std_filesystem_file_status {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut type_: std_filesystem_file_type,
        mut p: std_filesystem_perms,
    ) {
        (&raw mut (*this).type__).write(type_);
        (&raw mut (*this).perms_).write(p);
    }
    pub unsafe fn type_3(this: LvalueRef<Const<Self>>) -> std_filesystem_file_type {
        let this = this.as_ptr() as *const std_filesystem_file_status;
        return (*this).type__;
    }
    pub unsafe fn permissions_4(this: LvalueRef<Const<Self>>) -> std_filesystem_perms {
        let this = this.as_ptr() as *const std_filesystem_file_status;
        return (*this).perms_;
    }
    pub unsafe fn type_5(this: LvalueRef<Self>, mut type_: std_filesystem_file_type) {
        let this = this.as_ptr() as *mut std_filesystem_file_status;
        (*this).type__ = type_;
    }
    pub unsafe fn permissions_6(this: LvalueRef<Self>, mut p: std_filesystem_perms) {
        let this = this.as_ptr() as *mut std_filesystem_file_status;
        (*this).perms_ = p;
    }
}
impl Default for std_filesystem_file_status {
    fn default() -> Self {
        unsafe {
            std_filesystem_file_status {
                type__: std_filesystem_file_type_none,
                perms_: std_filesystem_perms_unknown,
            }
        }
    }
}
pub unsafe fn status_known_131(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        != (std_filesystem_file_type_none);
}
pub unsafe fn exists_132(mut s: std_filesystem_file_status) -> bool {
    return (status_known_131(s))
        && ((std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
            != (std_filesystem_file_type_not_found));
}
pub unsafe fn is_character_file_133(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        == (std_filesystem_file_type_character);
}
pub unsafe fn is_directory_134(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        == (std_filesystem_file_type_directory);
}
pub unsafe fn is_regular_file_135(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        == (std_filesystem_file_type_regular);
}
pub unsafe fn is_symlink_136(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        == (std_filesystem_file_type_symlink);
}
pub unsafe fn is_other_137(mut s: std_filesystem_file_status) -> bool {
    return (exists_132(s))
        && (!(is_regular_file_135(s)))
        && (!(is_directory_134(s)))
        && (!(is_symlink_136(s)));
}
pub unsafe fn __cpp2rust_set_errno_138(ec: LvalueRef<std_error_code>) {
    let ec = ec.as_ptr() as *mut std_error_code;
    std_error_code::assign(
        LvalueRef::bind(&raw mut (*ec)),
        *libcc2rs::cpp2rust_errno_unsafe(),
        LvalueRef::bind((generic_category_91()).as_ptr() as *const std_error_category),
    );
}
pub unsafe fn __cpp2rust_set_139(ec: LvalueRef<std_error_code>, mut e: std_errc) {
    let ec = ec.as_ptr() as *mut std_error_code;
    std_error_code::assign(
        LvalueRef::bind(&raw mut (*ec)),
        e as i32,
        LvalueRef::bind((generic_category_91()).as_ptr() as *const std_error_category),
    );
}
pub unsafe fn __cpp2rust_is_not_found_140(ec: LvalueRef<Const<std_error_code>>) -> bool {
    let ec = ec.as_ptr() as *const std_error_code;
    return ((std_error_code::value(LvalueRef::bind(&raw const (*ec)))) == (libc::ENOENT))
        || ((std_error_code::value(LvalueRef::bind(&raw const (*ec)))) == (libc::ENOTDIR));
}
pub unsafe fn __cpp2rust_type_141(st: LvalueRef<Const<::libc::stat>>) -> std_filesystem_file_type {
    let st = st.as_ptr() as *const ::libc::stat;
    let mode: u32 = (*st).st_mode;
    return if ((mode) & (61440_u32)) == ((32768) as u32) {
        std_filesystem_file_type_regular
    } else {
        if ((mode) & (61440_u32)) == ((16384) as u32) {
            std_filesystem_file_type_directory
        } else {
            if ((mode) & (61440_u32)) == ((8192) as u32) {
                std_filesystem_file_type_character
            } else {
                if ((mode) & (61440_u32)) == ((24576) as u32) {
                    std_filesystem_file_type_block
                } else {
                    if ((mode) & (61440_u32)) == ((4096) as u32) {
                        std_filesystem_file_type_fifo
                    } else {
                        if ((mode) & (61440_u32)) == ((40960) as u32) {
                            std_filesystem_file_type_symlink
                        } else {
                            if ((mode) & (61440_u32)) == ((49152) as u32) {
                                std_filesystem_file_type_socket
                            } else {
                                std_filesystem_file_type_unknown
                            }
                        }
                    }
                }
            }
        }
    };
}
pub unsafe fn __cpp2rust_status_142(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut follow: bool,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (if follow {
        libc::stat(
            std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
            &mut st as *mut ::libc::stat,
        )
    } else {
        libc::lstat(
            std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
            &mut st as *mut ::libc::stat,
        )
    }) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        return {
            let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
            std_filesystem_file_status::constructor_2(
                &raw mut __v,
                if __cpp2rust_is_not_found_140(LvalueRef::bind(ec)) {
                    std_filesystem_file_type_not_found
                } else {
                    if (std_error_code::value(LvalueRef::bind(&raw const (*ec))))
                        == (libc::EOVERFLOW)
                    {
                        std_filesystem_file_type_unknown
                    } else {
                        std_filesystem_file_type_none
                    }
                },
                std_filesystem_perms_unknown,
            );
            __v
        };
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    return {
        let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
        std_filesystem_file_status::constructor_2(
            &raw mut __v,
            __cpp2rust_type_141(LvalueRef::bind(&st)),
            {
                let _a: std_filesystem_perms = (st.st_mode) as std_filesystem_perms;
                operator_bitand_120(_a, std_filesystem_perms_mask)
            },
        );
        __v
    };
}
pub unsafe fn status_143(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    return __cpp2rust_status_142(LvalueRef::bind(p), true, LvalueRef::bind(ec));
}
pub unsafe fn status_144(p: LvalueRef<Const<std_filesystem_path>>) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: std_filesystem_file_status =
        status_143(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const result)))
        == (std_filesystem_file_type_none)
    {
        {
            temporary!(__tmp_138: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_138 = std::slice::from_raw_parts(
                                c"status".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"status".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn symlink_status_145(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    return __cpp2rust_status_142(LvalueRef::bind(p), false, LvalueRef::bind(ec));
}
pub unsafe fn symlink_status_146(
    p: LvalueRef<Const<std_filesystem_path>>,
) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: std_filesystem_file_status =
        symlink_status_145(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const result)))
        == (std_filesystem_file_type_none)
    {
        {
            temporary!(__tmp_139: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_139 = std::slice::from_raw_parts(
                                c"symlink_status".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"symlink_status".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn exists_147(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    return exists_132(status_144(LvalueRef::bind(p)));
}
pub unsafe fn exists_148(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let s: std_filesystem_file_status = status_143(LvalueRef::bind(p), LvalueRef::bind(ec));
    if status_known_131(s) {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
            != (std_filesystem_file_type_not_found);
    }
    return false;
}
pub unsafe fn is_character_file_149(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    return is_character_file_133(status_144(LvalueRef::bind(p)));
}
pub unsafe fn is_directory_150(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    return is_directory_134(status_144(LvalueRef::bind(p)));
}
pub unsafe fn is_directory_151(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    return is_directory_134(status_143(LvalueRef::bind(p), LvalueRef::bind(ec)));
}
pub unsafe fn is_other_152(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    return is_other_137(status_144(LvalueRef::bind(p)));
}
pub unsafe fn is_regular_file_153(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    return is_regular_file_135(status_144(LvalueRef::bind(p)));
}
pub unsafe fn is_symlink_154(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    return is_symlink_136(symlink_status_146(LvalueRef::bind(p)));
}
pub unsafe fn file_size_155(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        &mut st as *mut ::libc::stat,
    )) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        return -1_i32 as u64;
    }
    let type_: std_filesystem_file_type = __cpp2rust_type_141(LvalueRef::bind(&st));
    if (type_) != (std_filesystem_file_type_regular) {
        __cpp2rust_set_139(
            LvalueRef::bind(ec),
            if (type_) == (std_filesystem_file_type_directory) {
                std_errc_is_a_directory
            } else {
                std_errc_not_supported
            },
        );
        return -1_i32 as u64;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    return st.st_size as u64;
}
pub unsafe fn file_size_156(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: u64 = file_size_155(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_140: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_140 =
                                std::slice::from_raw_parts(
                                    c"cannot get file size".as_ptr(),
                                    (0..)
                                        .take_while(
                                            |&i| *(c"cannot get file size".as_ptr()).add(i) != 0
                                        )
                                        .count()
                                        + 1
                                )
                                .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn hard_link_count_157(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        &mut st as *mut ::libc::stat,
    )) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        return -1_i32 as u64;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    return st.st_nlink as u64;
}
pub unsafe fn hard_link_count_158(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: u64 = hard_link_count_157(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_141: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_141 = std::slice::from_raw_parts(
                                c"cannot get link count".as_ptr(),
                                (0..)
                                    .take_while(
                                        |&i| *(c"cannot get link count".as_ptr()).add(i) != 0
                                    )
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}pub unsafe fn last_write_time_159 ( p: LvalueRef<Const<std_filesystem_path >>, ec: LvalueRef<std_error_code >, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        &mut st as *mut ::libc::stat,
    )) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        return std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::min ( ) ;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    let since_epoch: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_142: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_143: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_142,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __tmp_142,
                    LvalueRef::bind(
                        &*(&raw const (*(&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime)
                            .cast::<::libc::timespec>())
                        .tv_sec)
                            .cast::<i64>()
                    )
                )
            );
            temporary!(
                __tmp_143,
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __tmp_143,
                    LvalueRef::bind(
                        &(*(&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime)
                            .cast::<::libc::timespec>())
                        .tv_nsec
                    )
                )
            );
            operator_add_38(
                LvalueRef::bind(&mut __tmp_142),
                LvalueRef::bind(&mut __tmp_143),
            )
        }
    };
    return {
        temporary!(__tmp_146: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_145: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_144: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_144 =   { let _a: *const std_chrono_duration_long__std_ratio_1__1000000000__  = & since_epoch ; temporary!(__tmp_145, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_145, LvalueRef::bind(temporary!(__tmp_146 = 6437664000_i64 ) )) ); operator_sub_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_145 ) , ) }   ) )) ;
            __v
        }
    };
}pub unsafe fn last_write_time_160 ( p: LvalueRef<Const<std_filesystem_path >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result : std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = last_write_time_159 ( LvalueRef ::bind ( p ) , LvalueRef ::bind ( & mut ec ) , ) ;
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_147: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_147 =
                                std::slice::from_raw_parts(
                                    c"cannot get file time".as_ptr(),
                                    (0..)
                                        .take_while(
                                            |&i| *(c"cannot get file time".as_ptr()).add(i) != 0
                                        )
                                        .count()
                                        + 1
                                )
                                .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn last_write_time_161(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut time : std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let ns: i64 = {
        temporary!(__tmp_149: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_151: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_150: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_148: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
            &(*(temporary!(
                __tmp_148 = {
                    temporary!(__tmp_149 = std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const time ) , ) );
                    temporary!(
                        __tmp_150,
                        std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                            &raw mut __tmp_150,
                            LvalueRef::bind(temporary!(__tmp_151 = 6437664000_i64))
                        )
                    );
                    operator_add_39(
                        LvalueRef::bind(&mut __tmp_149),
                        LvalueRef::bind(&mut __tmp_150),
                    )
                }
            ))),
        ))
    };
    let mut seconds: i64 = (ns) / (1000000000_i64);
    let mut rest: i64 = (ns) % (1000000000_i64);
    if (rest) < (0_i64) {
        seconds.prefix_dec();
        rest += 1000000000_i64;
    }
    let mut times: [::libc::timespec; 2] = [std::mem::zeroed(); 2];
    times[(0) as usize].tv_sec = 0 as ::libc::time_t;
    times[(0) as usize].tv_nsec = ((1_i64) << (30)) - (2_i64);
    times[(1) as usize].tv_sec = seconds as ::libc::time_t;
    times[(1) as usize].tv_nsec = rest;
    if (libc::utimensat(
        -100_i32,
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        (times.as_mut_ptr()).cast_const(),
        0,
    )) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
    } else {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    }
}
pub unsafe fn last_write_time_162(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut time : std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    last_write_time_161(LvalueRef::bind(p), time, LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_152: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_152 =
                                std::slice::from_raw_parts(
                                    c"cannot set file time".as_ptr(),
                                    (0..)
                                        .take_while(
                                            |&i| *(c"cannot set file time".as_ptr()).add(i) != 0
                                        )
                                        .count()
                                        + 1
                                )
                                .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
}
pub unsafe fn current_path_163(__return: *mut std_filesystem_path, ec: LvalueRef<std_error_code>) {
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut buffer: *mut libc::c_char = libc::getcwd(std::ptr::null_mut(), 0_usize);
    if (buffer).is_null() {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        std_filesystem_path::constructor_1(__return);
        return;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    std_filesystem_path::constructor_7(
        __return,
        (buffer).cast_const(),
        std_filesystem_path_format_auto_format,
    );
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    c_free(buffer as *mut ::libc::c_void);
    _returned_result.release();
    return;
}
pub unsafe fn current_path_164(__return: *mut std_filesystem_path) {
    let mut ec: std_error_code = <std_error_code>::default();
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    current_path_163(__return, LvalueRef::bind(&mut ec));
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_153: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_1(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_153 = std::slice::from_raw_parts(
                                c"cannot get current path".as_ptr(),
                                (0..)
                                    .take_while(
                                        |&i| *(c"cannot get current path".as_ptr()).add(i) != 0
                                    )
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    _returned_result.release();
    return;
}
pub unsafe fn current_path_165(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    if (libc::chdir(std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))))) != (0) {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
    } else {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    }
}
pub unsafe fn current_path_166(p: LvalueRef<Const<std_filesystem_path>>) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    current_path_165(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_154: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_1(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_154 = std::slice::from_raw_parts(
                                c"cannot set current path".as_ptr(),
                                (0..)
                                    .take_while(
                                        |&i| *(c"cannot set current path".as_ptr()).add(i) != 0
                                    )
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
}
pub unsafe fn absolute_167(
    __return: *mut std_filesystem_path,
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    if std_filesystem_path::empty(LvalueRef::bind(&raw const (*p))) {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_invalid_argument);
        std_filesystem_path::constructor_1(__return);
        return;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    if std_filesystem_path::is_absolute(LvalueRef::bind(&raw const (*p))) {
        __return.write((*p).clone());
        return;
    }
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    current_path_163(__return, LvalueRef::bind(ec));
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    std_filesystem_path::operator_div_assign(
        LvalueRef::bind(&raw mut (*result)),
        LvalueRef::bind(p),
    );
    _returned_result.release();
    return;
}
pub unsafe fn absolute_168(
    __return: *mut std_filesystem_path,
    p: LvalueRef<Const<std_filesystem_path>>,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    absolute_167(__return, LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_155: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_155 = std::slice::from_raw_parts(
                                c"cannot make absolute path".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot make absolute path".as_ptr())
                                        .add(i)
                                        != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    _returned_result.release();
    return;
}
pub unsafe fn canonical_169(
    __return: *mut std_filesystem_path,
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut buffer: *mut libc::c_char = libc::realpath(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        std::ptr::null_mut(),
    );
    if (buffer).is_null() {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        std_filesystem_path::constructor_1(__return);
        return;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    std_filesystem_path::constructor_7(
        __return,
        (buffer).cast_const(),
        std_filesystem_path_format_auto_format,
    );
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    c_free(buffer as *mut ::libc::c_void);
    _returned_result.release();
    return;
}
pub unsafe fn canonical_170(
    __return: *mut std_filesystem_path,
    p: LvalueRef<Const<std_filesystem_path>>,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    canonical_169(__return, LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_156: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_156 = std::slice::from_raw_parts(
                                c"cannot make canonical path".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot make canonical path".as_ptr())
                                        .add(i)
                                        != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    _returned_result.release();
    return;
}
pub unsafe fn weakly_canonical_171(
    __return: *mut std_filesystem_path,
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: std_filesystem_file_status = status_143(LvalueRef::bind(p), LvalueRef::bind(ec));
    if exists_132(st) {
        canonical_169(__return, LvalueRef::bind(p), LvalueRef::bind(ec));
        return;
    }
    if status_known_131(st) {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    } else {
        std_filesystem_path::constructor_1(__return);
        return;
    }
    object!(result, std_filesystem_path::constructor_1());
    object!(it, std_filesystem_path_iterator, |it| {
        std_filesystem_path::begin(LvalueRef::bind(&raw const (*p)), it)
    });
    object!(end, std_filesystem_path_iterator, |end| {
        std_filesystem_path::end(LvalueRef::bind(&raw const (*p)), end)
    });
    'loop_: while {
        let _a: *const std_filesystem_path_iterator = &it;
        operator_ne_119(LvalueRef::bind(_a), LvalueRef::bind(&end))
    } {
        object!(longer, std_filesystem_path, |longer| ({
            let _a: *const std_filesystem_path = &result;
            operator_div_108(
                longer,
                LvalueRef::bind(_a),
                LvalueRef::bind(
                    &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                        &raw const it,
                    )))
                    .as_ptr() as *const std_filesystem_path)),
                ),
            )
        }));
        st = status_143(LvalueRef::bind(&longer), LvalueRef::bind(ec));
        if !(exists_132(st)) {
            if status_known_131(st) {
                std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
            }
            break;
        }
        assign!(result = longer);
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut it));
    }
    if (!(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec)))))
        && (!(std_filesystem_path::empty(LvalueRef::bind(&raw const result))))
    {
        {
            temporary!(__tmp_157: std_filesystem_path = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_157,
                    canonical_169(
                        &raw mut __tmp_157,
                        LvalueRef::bind(&result),
                        LvalueRef::bind(ec),
                    )
                );
                assign!(result = RvalueRef(__tmp_157))
            }
        };
    }
    if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
        std_filesystem_path::constructor_1(__return);
        return;
    }
    'loop_: while {
        let _a: *const std_filesystem_path_iterator = &it;
        operator_ne_119(LvalueRef::bind(_a), LvalueRef::bind(&end))
    } {
        std_filesystem_path::operator_div_assign(
            LvalueRef::bind(&raw mut result),
            LvalueRef::bind(
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const it)))
                    .as_ptr() as *const std_filesystem_path)),
            ),
        );
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut it));
    }
    std_filesystem_path::lexically_normal(LvalueRef::bind(&raw const result), __return);
    return;
}
pub unsafe fn weakly_canonical_172(
    __return: *mut std_filesystem_path,
    p: LvalueRef<Const<std_filesystem_path>>,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    weakly_canonical_171(__return, LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_158: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_158 = std::slice::from_raw_parts(
                                c"cannot make canonical path".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot make canonical path".as_ptr())
                                        .add(i)
                                        != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    _returned_result.release();
    return;
}
pub unsafe fn relative_173(
    __return: *mut std_filesystem_path,
    p: LvalueRef<Const<std_filesystem_path>>,
    base: LvalueRef<Const<std_filesystem_path>>,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let base = base.as_ptr() as *const std_filesystem_path;
    {
        temporary!(__tmp_159: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_160: std_filesystem_path = ZeroInitialization::zero_init());
        {
            let __object = &(*(temporary!(
                __tmp_159,
                weakly_canonical_172(&raw mut __tmp_159, LvalueRef::bind(p),)
            )));
            temporary!(
                __tmp_160,
                weakly_canonical_172(&raw mut __tmp_160, LvalueRef::bind(base),)
            );
            std_filesystem_path::lexically_relative(
                LvalueRef::bind(__object),
                __return,
                LvalueRef::bind(&mut __tmp_160),
            )
        }
    };
    return;
}
pub unsafe fn proximate_174(
    __return: *mut std_filesystem_path,
    p: LvalueRef<Const<std_filesystem_path>>,
    base: LvalueRef<Const<std_filesystem_path>>,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let base = base.as_ptr() as *const std_filesystem_path;
    {
        temporary!(__tmp_161: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_162: std_filesystem_path = ZeroInitialization::zero_init());
        {
            let __object = &(*(temporary!(
                __tmp_161,
                weakly_canonical_172(&raw mut __tmp_161, LvalueRef::bind(p),)
            )));
            temporary!(
                __tmp_162,
                weakly_canonical_172(&raw mut __tmp_162, LvalueRef::bind(base),)
            );
            std_filesystem_path::lexically_proximate(
                LvalueRef::bind(__object),
                __return,
                LvalueRef::bind(&mut __tmp_162),
            )
        }
    };
    return;
}
pub unsafe fn equivalent_175(
    p1: LvalueRef<Const<std_filesystem_path>>,
    p2: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p1 = p1.as_ptr() as *const std_filesystem_path;
    let p2 = p2.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st1: ::libc::stat = std::mem::zeroed();
    let mut st2: ::libc::stat = std::mem::zeroed();
    let found1: bool = (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p1))),
        &mut st1 as *mut ::libc::stat,
    )) == (0);
    if !(found1) {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        if !(__cpp2rust_is_not_found_140(LvalueRef::bind(ec))) {
            return false;
        }
    }
    let found2: bool = (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p2))),
        &mut st2 as *mut ::libc::stat,
    )) == (0);
    if !(found2) {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        if !(__cpp2rust_is_not_found_140(LvalueRef::bind(ec))) {
            return false;
        }
    }
    if (!(found1)) || (!(found2)) {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_no_such_file_or_directory);
        return false;
    }
    if (is_other_137({
        let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
        std_filesystem_file_status::constructor_2(
            &raw mut __v,
            __cpp2rust_type_141(LvalueRef::bind(&st1)),
            std_filesystem_perms_unknown,
        );
        __v
    })) && (is_other_137({
        let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
        std_filesystem_file_status::constructor_2(
            &raw mut __v,
            __cpp2rust_type_141(LvalueRef::bind(&st2)),
            std_filesystem_perms_unknown,
        );
        __v
    })) {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_not_supported);
        return false;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    return ((st1.st_dev) == (st2.st_dev)) && ((st1.st_ino) == (st2.st_ino));
}
pub unsafe fn equivalent_176(
    p1: LvalueRef<Const<std_filesystem_path>>,
    p2: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let p1 = p1.as_ptr() as *const std_filesystem_path;
    let p2 = p2.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: bool = equivalent_175(
        LvalueRef::bind(p1),
        LvalueRef::bind(p2),
        LvalueRef::bind(&mut ec),
    );
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_163: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_3(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_163 = std::slice::from_raw_parts(
                                c"cannot check file equivalence".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot check file equivalence".as_ptr())
                                        .add(i)
                                        != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p1),
                        LvalueRef::bind(p2),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn read_symlink_177(
    __return: *mut std_filesystem_path,
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut buffer: [libc::c_char; 4096] = [0 as libc::c_char; 4096];
    let size: isize = libc::readlink(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        buffer.as_mut_ptr(),
        ::std::mem::size_of::<[libc::c_char; 4096]>(),
    );
    if (size) < (0_isize) {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        std_filesystem_path::constructor_1(__return);
        return;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    {
        temporary!(__tmp_164: Vec<libc::c_char> = ZeroInitialization::zero_init());
        std_filesystem_path::constructor_4(
            __return,
            RvalueRef::bind(temporary!(
                __tmp_164 =
                    std::slice::from_raw_parts((buffer.as_mut_ptr()).cast_const(), size as usize)
                        .to_vec()
                        .iter()
                        .copied()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
            )),
            std_filesystem_path_format_auto_format,
        )
    };
    return;
}
pub unsafe fn read_symlink_178(
    __return: *mut std_filesystem_path,
    p: LvalueRef<Const<std_filesystem_path>>,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    read_symlink_177(__return, LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_165: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_165 = std::slice::from_raw_parts(
                                c"read_symlink".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"read_symlink".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    _returned_result.release();
    return;
}
pub unsafe fn create_symlink_179(
    to: LvalueRef<Const<std_filesystem_path>>,
    new_symlink: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let to = to.as_ptr() as *const std_filesystem_path;
    let new_symlink = new_symlink.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    if (libc::symlink(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*to))),
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*new_symlink))),
    )) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
    } else {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    }
}
pub unsafe fn create_symlink_180(
    to: LvalueRef<Const<std_filesystem_path>>,
    new_symlink: LvalueRef<Const<std_filesystem_path>>,
) {
    let to = to.as_ptr() as *const std_filesystem_path;
    let new_symlink = new_symlink.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    create_symlink_179(
        LvalueRef::bind(to),
        LvalueRef::bind(new_symlink),
        LvalueRef::bind(&mut ec),
    );
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_166: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_3(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_166 = std::slice::from_raw_parts(
                                c"cannot create symlink".as_ptr(),
                                (0..)
                                    .take_while(
                                        |&i| *(c"cannot create symlink".as_ptr()).add(i) != 0
                                    )
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(to),
                        LvalueRef::bind(new_symlink),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
}
pub unsafe fn create_directory_symlink_181(
    to: LvalueRef<Const<std_filesystem_path>>,
    new_symlink: LvalueRef<Const<std_filesystem_path>>,
) {
    let to = to.as_ptr() as *const std_filesystem_path;
    let new_symlink = new_symlink.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    create_symlink_179(
        LvalueRef::bind(to),
        LvalueRef::bind(new_symlink),
        LvalueRef::bind(&mut ec),
    );
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_167: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_3(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_167 = std::slice::from_raw_parts(
                                c"cannot create directory symlink".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot create directory symlink".as_ptr())
                                        .add(i)
                                        != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(to),
                        LvalueRef::bind(new_symlink),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
}
pub unsafe fn create_hard_link_182(
    to: LvalueRef<Const<std_filesystem_path>>,
    new_hard_link: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let to = to.as_ptr() as *const std_filesystem_path;
    let new_hard_link = new_hard_link.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    if (libc::link(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*to))),
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*new_hard_link))),
    )) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
    } else {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    }
}
pub unsafe fn create_hard_link_183(
    to: LvalueRef<Const<std_filesystem_path>>,
    new_hard_link: LvalueRef<Const<std_filesystem_path>>,
) {
    let to = to.as_ptr() as *const std_filesystem_path;
    let new_hard_link = new_hard_link.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    create_hard_link_182(
        LvalueRef::bind(to),
        LvalueRef::bind(new_hard_link),
        LvalueRef::bind(&mut ec),
    );
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_168: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_3(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_168 = std::slice::from_raw_parts(
                                c"cannot create hard link".as_ptr(),
                                (0..)
                                    .take_while(
                                        |&i| *(c"cannot create hard link".as_ptr()).add(i) != 0
                                    )
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(to),
                        LvalueRef::bind(new_hard_link),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
}
pub unsafe fn copy_symlink_184(
    existing: LvalueRef<Const<std_filesystem_path>>,
    new_symlink: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let existing = existing.as_ptr() as *const std_filesystem_path;
    let new_symlink = new_symlink.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    object!(target, std_filesystem_path, |target| read_symlink_177(
        target,
        LvalueRef::bind(existing),
        LvalueRef::bind(ec),
    ));
    if !(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec)))) {
        create_symlink_179(
            LvalueRef::bind(&target),
            LvalueRef::bind(new_symlink),
            LvalueRef::bind(ec),
        );
    }
}
pub unsafe fn copy_symlink_185(
    existing: LvalueRef<Const<std_filesystem_path>>,
    new_symlink: LvalueRef<Const<std_filesystem_path>>,
) {
    let existing = existing.as_ptr() as *const std_filesystem_path;
    let new_symlink = new_symlink.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    copy_symlink_184(
        LvalueRef::bind(existing),
        LvalueRef::bind(new_symlink),
        LvalueRef::bind(&mut ec),
    );
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_169: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_3(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_169 = std::slice::from_raw_parts(
                                c"cannot copy symlink".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot copy symlink".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(existing),
                        LvalueRef::bind(new_symlink),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
}
pub unsafe fn __cpp2rust_create_directory_186(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut mode: u32,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    if (libc::mkdir(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        mode,
    )) == (0)
    {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        return true;
    }
    let mut failure: std_error_code = <std_error_code>::default();
    __cpp2rust_set_errno_138(LvalueRef::bind(&mut failure));
    if ((std_error_code::value(LvalueRef::bind(&raw const failure))) != (libc::EEXIST))
        || (!(is_directory_151(LvalueRef::bind(p), LvalueRef::bind(ec))))
    {
        (*ec) = failure;
    }
    return false;
}
pub unsafe fn create_directory_187(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    return __cpp2rust_create_directory_186(LvalueRef::bind(p), 511_u32, LvalueRef::bind(ec));
}
pub unsafe fn create_directory_188(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: bool = create_directory_187(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_170: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_170 = std::slice::from_raw_parts(
                                c"cannot create directory".as_ptr(),
                                (0..)
                                    .take_while(
                                        |&i| *(c"cannot create directory".as_ptr()).add(i) != 0
                                    )
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn create_directory_189(
    p: LvalueRef<Const<std_filesystem_path>>,
    attributes: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let attributes = attributes.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*attributes))),
        &mut st as *mut ::libc::stat,
    )) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        return false;
    }
    if !(((st.st_mode) & (61440_u32)) == ((16384) as u32)) {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_not_a_directory);
        return false;
    }
    return __cpp2rust_create_directory_186(LvalueRef::bind(p), st.st_mode, LvalueRef::bind(ec));
}
pub unsafe fn create_directories_190(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    if std_filesystem_path::empty(LvalueRef::bind(&raw const (*p))) {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_invalid_argument);
        return false;
    }
    let mut st: std_filesystem_file_status = status_143(LvalueRef::bind(p), LvalueRef::bind(ec));
    if is_directory_134(st) {
        return false;
    }
    if !(status_known_131(st)) {
        return false;
    }
    if exists_132(st) {
        if !(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec)))) {
            __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_not_a_directory);
        }
        return false;
    }
    object!(missing, CxxVector<std_filesystem_path>, |missing| {
        Constructor::construct(missing, ())
    });
    let mut parent: std_filesystem_path = (*p).clone();
    let _dtor_parent = DestroyGuard::new(&raw mut parent);
    if (std_filesystem_path::has_relative_path(LvalueRef::bind(&raw const parent)))
        && (!(std_filesystem_path::has_filename(LvalueRef::bind(&raw const parent))))
    {
        {
            temporary!(__tmp_171: std_filesystem_path = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_171,
                    std_filesystem_path::parent_path(
                        LvalueRef::bind(&raw const parent),
                        &raw mut __tmp_171,
                    )
                );
                assign!(parent = RvalueRef(__tmp_171))
            }
        };
    }
    let mut __do_while = true;
    'loop_: while __do_while || (!(exists_132(st))) {
        __do_while = false;
        let mut name: Vec<libc::c_char> = {
            temporary!(__tmp_172: std_filesystem_path = ZeroInitialization::zero_init());
            (*((std_filesystem_path::native(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_172,
                    std_filesystem_path::filename(
                        LvalueRef::bind(&raw const parent),
                        &raw mut __tmp_172,
                    )
                ))),
            )))
            .as_ptr() as *const Vec<libc::c_char>))
                .clone()
        };
        let _dtor_name = DestroyGuard::new(&raw mut name);
        if (!((name) == {
            std::slice::from_raw_parts(
                c".".as_ptr(),
                (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        })) && (!((name) == {
            std::slice::from_raw_parts(
                c"..".as_ptr(),
                (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec()
        })) {
            CxxVector::push_back(
                (&mut missing).bind_lvalue(),
                (&mut parent).bind_lvalue_const(),
            );
        }
        {
            temporary!(__tmp_173: std_filesystem_path = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_173,
                    std_filesystem_path::parent_path(
                        LvalueRef::bind(&raw const parent),
                        &raw mut __tmp_173,
                    )
                );
                assign!(parent = RvalueRef(__tmp_173))
            }
        };
        if std_filesystem_path::empty(LvalueRef::bind(&raw const parent)) {
            break;
        }
        st = status_143(LvalueRef::bind(&parent), LvalueRef::bind(ec));
        if exists_132(st) {
            if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
                return false;
            }
            if !(is_directory_134(st)) {
                __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_not_a_directory);
                return false;
            }
        }
        if !(status_known_131(st)) {
            return false;
        }
    }
    let mut created: bool = false;
    'loop_: while !((missing).empty()) {
        created =
            create_directory_187(LvalueRef::bind(&mut *(missing).back()), LvalueRef::bind(ec));
        if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
            return false;
        }
        CxxVector::pop_back((&mut missing).bind_lvalue());
    }
    return created;
}
pub unsafe fn create_directories_191(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: bool = create_directories_190(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_174: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_174 = std::slice::from_raw_parts(
                                c"cannot create directories".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot create directories".as_ptr())
                                        .add(i)
                                        != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn remove_192(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    if (libc::remove(std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))))) == (0) {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        return true;
    }
    __cpp2rust_set_errno_138(LvalueRef::bind(ec));
    if (std_error_code::value(LvalueRef::bind(&raw const (*ec)))) == (libc::ENOENT) {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    }
    return false;
}
pub unsafe fn remove_193(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: bool = remove_192(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_175: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_175 = std::slice::from_raw_parts(
                                c"cannot remove".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot remove".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn rename_194(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let from = from.as_ptr() as *const std_filesystem_path;
    let to = to.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    if (libc::rename(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*from))),
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*to))),
    )) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
    } else {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    }
}
pub unsafe fn rename_195(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
) {
    let from = from.as_ptr() as *const std_filesystem_path;
    let to = to.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    rename_194(
        LvalueRef::bind(from),
        LvalueRef::bind(to),
        LvalueRef::bind(&mut ec),
    );
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_176: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_3(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_176 = std::slice::from_raw_parts(
                                c"cannot rename".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot rename".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(from),
                        LvalueRef::bind(to),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
}
pub unsafe fn resize_file_196(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut size: u64,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    if (size) > ((9223372036854775807_i64) as u64) {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_invalid_argument);
    } else if (libc::truncate(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        size as ::libc::off_t,
    )) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
    } else {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    }
}
pub unsafe fn resize_file_197(p: LvalueRef<Const<std_filesystem_path>>, mut size: u64) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    resize_file_196(LvalueRef::bind(p), size, LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_177: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_177 = std::slice::from_raw_parts(
                                c"cannot resize file".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot resize file".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
}
pub unsafe fn permissions_198(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut prms: std_filesystem_perms,
    mut options: std_filesystem_perm_options,
    ec: LvalueRef<std_error_code>,
) {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let replace: bool = ({
        let _a: std_filesystem_perm_options = options;
        operator_bitand_125(_a, std_filesystem_perm_options_replace)
    }) != (0_u32);
    let add: bool = ({
        let _a: std_filesystem_perm_options = options;
        operator_bitand_125(_a, std_filesystem_perm_options_add)
    }) != (0_u32);
    let remove: bool = ({
        let _a: std_filesystem_perm_options = options;
        operator_bitand_125(_a, std_filesystem_perm_options_remove)
    }) != (0_u32);
    let nofollow: bool = ({
        let _a: std_filesystem_perm_options = options;
        operator_bitand_125(_a, std_filesystem_perm_options_nofollow)
    }) != (0_u32);
    if (((replace as i32) + (add as i32)) + (remove as i32)) != (1) {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_invalid_argument);
        return;
    }
    ({
        let _a: *mut std_filesystem_perms = &mut prms;
        operator_bitand_assign_123(LvalueRef::bind(_a), std_filesystem_perms_mask)
    });
    if (add) || (remove) || (nofollow) {
        let st: std_filesystem_file_status = if nofollow {
            symlink_status_145(LvalueRef::bind(p), LvalueRef::bind(ec))
        } else {
            status_143(LvalueRef::bind(p), LvalueRef::bind(ec))
        };
        if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
            return;
        }
        if (nofollow) && (is_symlink_136(st)) {
            __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_operation_not_supported);
            return;
        }
        if add {
            {
                let _a: *mut std_filesystem_perms = &mut prms;
                operator_bitor_assign_124(
                    LvalueRef::bind(_a),
                    std_filesystem_file_status::permissions_4(LvalueRef::bind(&raw const st)),
                )
            };
        } else if remove {
            prms = {
                let _a: std_filesystem_perms =
                    std_filesystem_file_status::permissions_4(LvalueRef::bind(&raw const st));
                operator_bitand_120(_a, {
                    let _a: std_filesystem_perms = prms;
                    operator_bitnot_122(_a)
                })
            };
        }
    }
    if (libc::chmod(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        prms as u32,
    )) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
    } else {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    }
}
pub unsafe fn permissions_199(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut prms: std_filesystem_perms,
    mut options: std_filesystem_perm_options,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    permissions_198(LvalueRef::bind(p), prms, options, LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_178: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_178 = std::slice::from_raw_parts(
                                c"cannot set permissions".as_ptr(),
                                (0..)
                                    .take_while(
                                        |&i| *(c"cannot set permissions".as_ptr()).add(i) != 0
                                    )
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
}
pub unsafe fn space_200(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_space_info {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut info: std_filesystem_space_info = <std_filesystem_space_info>::default();
    info.capacity = -1_i32 as u64;
    info.free = -1_i32 as u64;
    info.available = -1_i32 as u64;
    let mut st: ::libc::statvfs = std::mem::zeroed();
    if (libc::statvfs(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        &mut st as *mut ::libc::statvfs,
    )) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        return info;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    let size: u64 = if (st.f_frsize) != (0_u64) {
        st.f_frsize
    } else {
        st.f_bsize
    };
    info.capacity = (st.f_blocks).wrapping_mul(size);
    info.free = (st.f_bfree).wrapping_mul(size);
    info.available = (st.f_bavail).wrapping_mul(size);
    return info;
}
pub unsafe fn space_201(p: LvalueRef<Const<std_filesystem_path>>) -> std_filesystem_space_info {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: std_filesystem_space_info = space_200(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_179: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_179 = std::slice::from_raw_parts(
                                c"cannot get free space".as_ptr(),
                                (0..)
                                    .take_while(
                                        |&i| *(c"cannot get free space".as_ptr()).add(i) != 0
                                    )
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn __cpp2rust_temp_directory_path_202(
    __return: *mut std_filesystem_path,
    ec: LvalueRef<std_error_code>,
) {
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut directory: *const libc::c_char = (libc::getenv(c"TMPDIR".as_ptr())).cast_const();
    if (directory).is_null() {
        directory = (libc::getenv(c"TMP".as_ptr())).cast_const();
    }
    if (directory).is_null() {
        directory = (libc::getenv(c"TEMP".as_ptr())).cast_const();
    }
    if (directory).is_null() {
        directory = (libc::getenv(c"TEMPDIR".as_ptr())).cast_const();
    }
    let result: *const std_filesystem_path = __return as *const std_filesystem_path;
    std_filesystem_path::constructor_7(
        __return,
        if !((directory).is_null()) {
            directory
        } else {
            c"/tmp".as_ptr()
        },
        std_filesystem_path_format_auto_format,
    );
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    let st: std_filesystem_file_status = status_143(LvalueRef::bind(result), LvalueRef::bind(ec));
    if (!(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))))) && (!(is_directory_134(st)))
    {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_not_a_directory);
    }
    _returned_result.release();
    return;
}
pub unsafe fn temp_directory_path_203(__return: *mut std_filesystem_path) {
    let mut ec: std_error_code = <std_error_code>::default();
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    __cpp2rust_temp_directory_path_202(__return, LvalueRef::bind(&mut ec));
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_180: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_180 = std::slice::from_raw_parts(
                                c"temp_directory_path".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"temp_directory_path".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(result),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    _returned_result.release();
    return;
}
pub unsafe fn operator_shl_204(
    os: LvalueRef<Stream>,
    entry: LvalueRef<Const<std_filesystem_directory_entry>>,
) -> LvalueRef<Stream> {
    let os = os.as_ptr() as *mut Stream;
    let entry = entry.as_ptr() as *const std_filesystem_directory_entry;
    return LvalueRef::bind(
        &mut (*(({
            let _os: *mut Stream = os;
            operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(&(*entry).path_))
        })
        .as_ptr() as *mut Stream)),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_directory_entry {
    path_: std_filesystem_path,
    type__: std_filesystem_file_type,
}
impl std_filesystem_directory_entry {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_filesystem_path::constructor_1(&raw mut (*this).path_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path_));
            }
        });
        (&raw mut (*this).type__).write(std_filesystem_file_type_none);
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_filesystem_directory_entry>) {
        let other = other.as_ptr() as *mut std_filesystem_directory_entry;
        std_filesystem_path::constructor_3(
            &raw mut (*this).path_,
            RvalueRef::bind(&mut (*other).path_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path_));
            }
        });
        (&raw mut (*this).type__).write((*other).type__);
    }
    pub unsafe fn constructor_4(this: *mut Self, p: LvalueRef<Const<std_filesystem_path>>) {
        let p = p.as_ptr() as *const std_filesystem_path;
        (&raw mut (*this).path_).write((*p).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path_));
            }
        });
        (&raw mut (*this).type__).write(std_filesystem_file_type_none);
        std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        (&raw mut (*this).path_).write((*p).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path_));
            }
        });
        (&raw mut (*this).type__).write(std_filesystem_file_type_none);
        std_filesystem_directory_entry::refresh_14(LvalueRef::bind(this), LvalueRef::bind(ec));
        if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
            std_filesystem_path::clear(LvalueRef::bind(&raw mut (*this).path_));
        }
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut type_: std_filesystem_file_type,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        (&raw mut (*this).path_).write((*p).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path_));
            }
        });
        (&raw mut (*this).type__).write(type_);
    }
    pub unsafe fn assign_9(this: LvalueRef<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let p = p.as_ptr() as *const std_filesystem_path;
        assign!((*this).path_ = *p);
        std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this));
    }
    pub unsafe fn assign_10(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        assign!((*this).path_ = *p);
        std_filesystem_directory_entry::refresh_14(LvalueRef::bind(this), LvalueRef::bind(ec));
    }
    pub unsafe fn replace_filename_11(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let p = p.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::replace_filename(
            LvalueRef::bind(&raw mut (*this).path_),
            LvalueRef::bind(p),
        );
        std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this));
    }
    pub unsafe fn replace_filename_12(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        std_filesystem_path::replace_filename(
            LvalueRef::bind(&raw mut (*this).path_),
            LvalueRef::bind(p),
        );
        std_filesystem_directory_entry::refresh_14(LvalueRef::bind(this), LvalueRef::bind(ec));
    }
    pub unsafe fn refresh_13(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        {
            temporary!(__tmp_181: std_filesystem_file_status = ZeroInitialization::zero_init());
            (*this).type__ = std_filesystem_file_status::type_3(LvalueRef::bind(
                &(*(temporary!(__tmp_181 = symlink_status_146(LvalueRef::bind(&(*this).path_),)))),
            ))
        };
    }
    pub unsafe fn refresh_14(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        {
            temporary!(__tmp_182: std_filesystem_file_status = ZeroInitialization::zero_init());
            (*this).type__ = std_filesystem_file_status::type_3(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_182 =
                        symlink_status_145(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec),)
                ))),
            ))
        };
    }
    pub unsafe fn path(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return LvalueRef::bind(&(*this).path_);
    }
    pub unsafe fn to_pconststd_filesystem_path(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return LvalueRef::bind(&(*this).path_);
    }
    pub unsafe fn exists_17(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return exists_132(std_filesystem_directory_entry::known_status_50(
            LvalueRef::bind(this),
        ));
    }
    pub unsafe fn exists_18(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return exists_132(std_filesystem_directory_entry::known_status_51(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        ));
    }
    pub unsafe fn is_block_file_19(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_48(LvalueRef::bind(this)))
            == (std_filesystem_file_type_block);
    }
    pub unsafe fn is_block_file_20(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_49(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_block);
    }
    pub unsafe fn is_character_file_21(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_48(LvalueRef::bind(this)))
            == (std_filesystem_file_type_character);
    }
    pub unsafe fn is_character_file_22(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_49(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_character);
    }
    pub unsafe fn is_directory_23(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_48(LvalueRef::bind(this)))
            == (std_filesystem_file_type_directory);
    }
    pub unsafe fn is_directory_24(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_49(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_directory);
    }
    pub unsafe fn is_fifo_25(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_48(LvalueRef::bind(this)))
            == (std_filesystem_file_type_fifo);
    }
    pub unsafe fn is_fifo_26(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_49(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_fifo);
    }
    pub unsafe fn is_other_27(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return is_other_137(std_filesystem_directory_entry::known_status_50(
            LvalueRef::bind(this),
        ));
    }
    pub unsafe fn is_other_28(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return is_other_137(std_filesystem_directory_entry::known_status_51(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        ));
    }
    pub unsafe fn is_regular_file_29(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_48(LvalueRef::bind(this)))
            == (std_filesystem_file_type_regular);
    }
    pub unsafe fn is_regular_file_30(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_49(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_regular);
    }
    pub unsafe fn is_socket_31(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_48(LvalueRef::bind(this)))
            == (std_filesystem_file_type_socket);
    }
    pub unsafe fn is_socket_32(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_49(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_socket);
    }
    pub unsafe fn is_symlink_33(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return {
            temporary!(__tmp_183: std_filesystem_file_status = ZeroInitialization::zero_init());
            (if ((*this).type__) != (std_filesystem_file_type_none) {
                (*this).type__
            } else {
                std_filesystem_file_status::type_3(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_183 = std_filesystem_directory_entry::symlink_status_43(
                            LvalueRef::bind(this),
                        )
                    ))),
                ))
            }) == (std_filesystem_file_type_symlink)
        };
    }
    pub unsafe fn is_symlink_34(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        return {
            temporary!(__tmp_184: std_filesystem_file_status = ZeroInitialization::zero_init());
            (if ((*this).type__) != (std_filesystem_file_type_none) {
                (*this).type__
            } else {
                std_filesystem_file_status::type_3(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_184 = std_filesystem_directory_entry::symlink_status_44(
                            LvalueRef::bind(this),
                            LvalueRef::bind(ec),
                        )
                    ))),
                ))
            }) == (std_filesystem_file_type_symlink)
        };
    }
    pub unsafe fn file_size_35(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return file_size_156(LvalueRef::bind(&(*this).path_));
    }
    pub unsafe fn file_size_36(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> u64 {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return file_size_155(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }
    pub unsafe fn hard_link_count_37(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return hard_link_count_158(LvalueRef::bind(&(*this).path_));
    }
    pub unsafe fn hard_link_count_38(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> u64 {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return hard_link_count_157(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }    pub unsafe fn last_write_time_39 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return last_write_time_160(LvalueRef::bind(&(*this).path_));
    }    pub unsafe fn last_write_time_40 ( this: LvalueRef<Const<Self>> , ec: LvalueRef<std_error_code >, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return last_write_time_159(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }
    pub unsafe fn status_41(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return status_144(LvalueRef::bind(&(*this).path_));
    }
    pub unsafe fn status_42(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return status_143(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }
    pub unsafe fn symlink_status_43(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return symlink_status_146(LvalueRef::bind(&(*this).path_));
    }
    pub unsafe fn symlink_status_44(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return symlink_status_145(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_eq_109(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_cmp_110(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    unsafe fn has_type(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (((*this).type__) != (std_filesystem_file_type_none))
            && (((*this).type__) != (std_filesystem_file_type_symlink));
    }
    unsafe fn type_48(this: LvalueRef<Const<Self>>) -> std_filesystem_file_type {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return {
            temporary!(__tmp_185: std_filesystem_file_status = ZeroInitialization::zero_init());
            if std_filesystem_directory_entry::has_type(LvalueRef::bind(this)) {
                (*this).type__
            } else {
                std_filesystem_file_status::type_3(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_185 =
                            std_filesystem_directory_entry::status_41(LvalueRef::bind(this),)
                    ))),
                ))
            }
        };
    }
    unsafe fn type_49(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_type {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        if std_filesystem_directory_entry::has_type(LvalueRef::bind(this)) {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
            return (*this).type__;
        }
        return {
            temporary!(__tmp_186: std_filesystem_file_status = ZeroInitialization::zero_init());
            std_filesystem_file_status::type_3(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_186 = std_filesystem_directory_entry::status_42(
                        LvalueRef::bind(this),
                        LvalueRef::bind(ec),
                    )
                ))),
            ))
        };
    }
    unsafe fn known_status_50(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
            std_filesystem_file_status::constructor_2(
                &raw mut __v,
                std_filesystem_directory_entry::type_48(LvalueRef::bind(this)),
                std_filesystem_perms_unknown,
            );
            __v
        };
    }
    unsafe fn known_status_51(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return {
            let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
            std_filesystem_file_status::constructor_2(
                &raw mut __v,
                std_filesystem_directory_entry::type_49(LvalueRef::bind(this), LvalueRef::bind(ec)),
                std_filesystem_perms_unknown,
            );
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_filesystem___cpp2rust_directory {
    pub entry: std_filesystem_directory_entry,
    path_: std_filesystem_path,
    directory_: *mut ::libc::DIR,
}
impl std_filesystem___cpp2rust_directory {
    pub unsafe fn constructor_1(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut skip_permission_denied: bool,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        std_filesystem_directory_entry::constructor_1(&raw mut (*this).entry);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entry));
            }
        });
        (&raw mut (*this).path_).write((*p).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path_));
            }
        });
        (&raw mut (*this).directory_).write(libc::opendir(std_filesystem_path::c_str(
            LvalueRef::bind(&raw const (*p)),
        )));
        if !(((*this).directory_).is_null()) {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
            return;
        }
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        if (skip_permission_denied)
            && ((std_error_code::value(LvalueRef::bind(&raw const (*ec)))) == (libc::EACCES))
        {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        }
    }
    pub unsafe fn is_open(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem___cpp2rust_directory;
        return !(((*this).directory_).is_null());
    }
    pub unsafe fn advance(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *mut std_filesystem___cpp2rust_directory;
        let ec = ec.as_ptr() as *mut std_error_code;
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        'loop_: while true {
            (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
            let mut next: *const ::libc::dirent = (libc::readdir((*this).directory_)).cast_const();
            if (next).is_null() {
                if (*libcc2rs::cpp2rust_errno_unsafe()) != (0) {
                    __cpp2rust_set_errno_138(LvalueRef::bind(ec));
                }
                return false;
            }
            let mut name: Vec<libc::c_char> = {
                let mut __tmp_187 = { (*next).d_name.as_ptr() };
                std::slice::from_raw_parts(
                    __tmp_187,
                    (0..).take_while(|&i| *(__tmp_187).add(i) != 0).count() + 1,
                )
                .to_vec()
            };
            let _dtor_name = DestroyGuard::new(&raw mut name);
            if (!((name) == {
                std::slice::from_raw_parts(
                    c".".as_ptr(),
                    (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })) && (!((name) == {
                std::slice::from_raw_parts(
                    c"..".as_ptr(),
                    (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })) {
                {
                    temporary!(__tmp_190: std_filesystem_path = ZeroInitialization::zero_init());
                    temporary!(__tmp_189: std_filesystem_path = ZeroInitialization::zero_init());
                    temporary!(__tmp_188: std_filesystem_directory_entry = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_188,
                            std_filesystem_directory_entry::constructor_6(
                                &raw mut __tmp_188,
                                LvalueRef::bind(temporary!(__tmp_189, {
                                    let _a: *const std_filesystem_path = &(*this).path_;
                                    temporary!(
                                        __tmp_190,
                                        std_filesystem_path::constructor_5(
                                            &raw mut __tmp_190,
                                            LvalueRef::bind(&name),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    operator_div_108(
                                        &raw mut __tmp_189,
                                        LvalueRef::bind(_a),
                                        LvalueRef::bind(&mut __tmp_190),
                                    )
                                })),
                                std_filesystem___cpp2rust_directory::type_((*next).d_type,)
                            )
                        );
                        assign!((*this).entry = RvalueRef(__tmp_188))
                    }
                };
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn type_(mut t: u8) -> std_filesystem_file_type {
        'switch: {
            match { t as i32 } {
                __v if __v == ((8_u32) as i32) => {
                    return std_filesystem_file_type_regular;
                }
                __v if __v == ((4_u32) as i32) => {
                    return std_filesystem_file_type_directory;
                }
                __v if __v == ((10_u32) as i32) => {
                    return std_filesystem_file_type_symlink;
                }
                __v if __v == ((6_u32) as i32) => {
                    return std_filesystem_file_type_block;
                }
                __v if __v == ((2_u32) as i32) => {
                    return std_filesystem_file_type_character;
                }
                __v if __v == ((1_u32) as i32) => {
                    return std_filesystem_file_type_fifo;
                }
                __v if __v == ((12_u32) as i32) => {
                    return std_filesystem_file_type_socket;
                }
                _ => {
                    return std_filesystem_file_type_none;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
}
impl Destructible for std_filesystem___cpp2rust_directory {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_filesystem___cpp2rust_directory;
        if !(((*this).directory_).is_null()) {
            libc::closedir((*this).directory_);
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entry));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem___cpp2rust_directory_entry_proxy {
    entry_: std_filesystem_directory_entry,
}
impl std_filesystem___cpp2rust_directory_entry_proxy {
    pub unsafe fn constructor_1(
        this: *mut Self,
        entry: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) {
        let entry = entry.as_ptr() as *const std_filesystem_directory_entry;
        (&raw mut (*this).entry_).write((*entry).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entry_));
            }
        });
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_directory_entry>> {
        let this = this.as_ptr() as *const std_filesystem___cpp2rust_directory_entry_proxy;
        return LvalueRef::bind(&(*this).entry_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_filesystem___cpp2rust_directory_entry_proxy>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_filesystem___cpp2rust_directory_entry_proxy;
        std_filesystem_directory_entry::constructor_3(
            &raw mut (*this).entry_,
            RvalueRef::bind(&mut (*_a0).entry_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entry_));
            }
        });
    }
}
pub unsafe fn operator_eq_205(
    a: LvalueRef<Const<std_filesystem_directory_iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_directory_iterator;
    return {
        let _p: *const std_shared_ptr_std_filesystem___cpp2rust_directory_ = &(*a).directory_;
        operator_eq_105(LvalueRef::bind(_p), std::ptr::null_mut())
    };
}
pub unsafe fn operator_eq_206(
    a: LvalueRef<Const<std_filesystem_directory_iterator>>,
    b: LvalueRef<Const<std_filesystem_directory_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_directory_iterator;
    let b = b.as_ptr() as *const std_filesystem_directory_iterator;
    return {
        let _a: *const std_shared_ptr_std_filesystem___cpp2rust_directory_ = &(*a).directory_;
        let _b: *const std_shared_ptr_std_filesystem___cpp2rust_directory_ = &(*b).directory_;
        operator_eq_103(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
pub unsafe fn operator_ne_207(
    a: LvalueRef<Const<std_filesystem_directory_iterator>>,
    b: LvalueRef<Const<std_filesystem_directory_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_directory_iterator;
    let b = b.as_ptr() as *const std_filesystem_directory_iterator;
    return !({
        let _a: *const std_shared_ptr_std_filesystem___cpp2rust_directory_ = &(*a).directory_;
        let _b: *const std_shared_ptr_std_filesystem___cpp2rust_directory_ = &(*b).directory_;
        operator_eq_103(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_directory_iterator {
    directory_: std_shared_ptr_std_filesystem___cpp2rust_directory_,
}
impl std_filesystem_directory_iterator {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, p: LvalueRef<Const<std_filesystem_path>>) {
        let p = p.as_ptr() as *const std_filesystem_path;
        (&raw mut (*this).directory_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).directory_));
            }
        });
        std_filesystem_directory_iterator::open_12(
            LvalueRef::bind(this),
            LvalueRef::bind(p),
            std_filesystem_directory_options_none,
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        (&raw mut (*this).directory_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).directory_));
            }
        });
        std_filesystem_directory_iterator::open_12(
            LvalueRef::bind(this),
            LvalueRef::bind(p),
            options,
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        (&raw mut (*this).directory_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).directory_));
            }
        });
        std_filesystem_directory_iterator::open_11(
            LvalueRef::bind(this),
            LvalueRef::bind(p),
            std_filesystem_directory_options_none,
            LvalueRef::bind(ec),
        );
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        (&raw mut (*this).directory_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).directory_));
            }
        });
        std_filesystem_directory_iterator::open_11(
            LvalueRef::bind(this),
            LvalueRef::bind(p),
            options,
            LvalueRef::bind(ec),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_directory_entry>> {
        let this = this.as_ptr() as *const std_filesystem_directory_iterator;
        return LvalueRef::bind(
            &(*std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                LvalueRef::bind(&raw const (*this).directory_),
            ))
            .entry,
        );
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *const std_filesystem_directory_entry {
        let this = this.as_ptr() as *const std_filesystem_directory_iterator;
        return (&raw mut (*std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
            LvalueRef::bind(&raw const (*this).directory_),
        ))
        .entry as *mut std_filesystem_directory_entry)
            .cast_const();
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_filesystem_directory_iterator> {
        let this = this.as_ptr() as *mut std_filesystem_directory_iterator;
        let mut ec: std_error_code = <std_error_code>::default();
        if !(std_shared_ptr_std_filesystem___cpp2rust_directory_::to_bool(LvalueRef::bind(
            &raw const (*this).directory_,
        ))) {
            __cpp2rust_set_139(LvalueRef::bind(&mut ec), std_errc_invalid_argument);
            {
                temporary!(__tmp_191: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_filesystem_filesystem_error =
                            Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                        std_filesystem_filesystem_error::constructor_1(__p, LvalueRef::bind(temporary!(__tmp_191 = std::slice::from_raw_parts( c"cannot advance non-dereferenceable directory iterator" .as_ptr()  , (0..).take_while(|&i| *(c"cannot advance non-dereferenceable directory iterator" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ) ), ec ) ;
                        __p
                    },
                    "filesystem_error",
                    [
                        ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
        std_filesystem_directory_iterator::increment(
            LvalueRef::bind(this),
            LvalueRef::bind(&mut ec),
        );
        if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
            {
                temporary!(__tmp_192: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_filesystem_filesystem_error =
                            Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                        std_filesystem_filesystem_error::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_192 = std::slice::from_raw_parts(
                                    c"directory iterator cannot advance".as_ptr(),
                                    (0..)
                                        .take_while(|&i| *(c"directory iterator cannot advance"
                                            .as_ptr())
                                        .add(i)
                                            != 0)
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            )),
                            ec,
                        );
                        __p
                    },
                    "filesystem_error",
                    [
                        ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn increment(
        this: LvalueRef<Self>,
        ec: LvalueRef<std_error_code>,
    ) -> LvalueRef<std_filesystem_directory_iterator> {
        let this = this.as_ptr() as *mut std_filesystem_directory_iterator;
        let ec = ec.as_ptr() as *mut std_error_code;
        if !(std_shared_ptr_std_filesystem___cpp2rust_directory_::to_bool(LvalueRef::bind(
            &raw const (*this).directory_,
        ))) {
            __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_invalid_argument);
        } else if !(std_filesystem___cpp2rust_directory::advance(
            LvalueRef::bind(
                &raw mut (*std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                    LvalueRef::bind(&raw const (*this).directory_),
                )),
            ),
            LvalueRef::bind(ec),
        )) {
            std_shared_ptr_std_filesystem___cpp2rust_directory_::reset(LvalueRef::bind(
                &raw mut (*this).directory_,
            ));
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_10(
        this: LvalueRef<Self>,
        __return: *mut std_filesystem___cpp2rust_directory_entry_proxy,
        mut _a0: i32,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_directory_iterator;
        let old: *mut std_filesystem___cpp2rust_directory_entry_proxy =
            __return as *mut std_filesystem___cpp2rust_directory_entry_proxy;
        std_filesystem___cpp2rust_directory_entry_proxy::constructor_1(
            __return,
            LvalueRef::bind(
                &(*((std_filesystem_directory_iterator::operator_deref(LvalueRef::bind(
                    &raw const (*this),
                )))
                .as_ptr() as *const std_filesystem_directory_entry)),
            ),
        );
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_filesystem_directory_iterator::operator_inc_8(LvalueRef::bind(&raw mut (*this)));
        _returned_old.release();
        return;
    }
    unsafe fn open_11(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_directory_iterator;
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        object!(
            directory,
            std_shared_ptr_std_filesystem___cpp2rust_directory_,
            |directory| {
                temporary!(__tmp_193: bool = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_193 = ({
                            let _a: std_filesystem_directory_options = options;
                            operator_bitand_128(
                                _a,
                                std_filesystem_directory_options_skip_permission_denied,
                            )
                        }) != (std_filesystem_directory_options_none)
                    );
                    make_shared_101(
                        directory,
                        LvalueRef::bind(p),
                        RvalueRef::bind(&mut __tmp_193),
                        LvalueRef::bind(ec),
                    )
                }
            }
        );
        if (std_filesystem___cpp2rust_directory::is_open(LvalueRef::bind(
            &raw const (*(std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                LvalueRef::bind(&raw const directory),
            ))
            .cast_const()),
        ))) && (std_filesystem___cpp2rust_directory::advance(
            LvalueRef::bind(
                &raw mut (*std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                    LvalueRef::bind(&raw const directory),
                )),
            ),
            LvalueRef::bind(ec),
        )) {
            assign!((*this).directory_ = directory);
        }
    }
    unsafe fn open_12(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_directory_iterator;
        let p = p.as_ptr() as *const std_filesystem_path;
        let mut ec: std_error_code = <std_error_code>::default();
        std_filesystem_directory_iterator::open_11(
            LvalueRef::bind(this),
            LvalueRef::bind(p),
            options,
            LvalueRef::bind(&mut ec),
        );
        if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
            {
                temporary!(__tmp_194: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_filesystem_filesystem_error =
                            Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                        std_filesystem_filesystem_error::constructor_2(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_194 = std::slice::from_raw_parts(
                                    c"directory iterator cannot open directory".as_ptr(),
                                    (0..)
                                        .take_while(|&i| {
                                            *(c"directory iterator cannot open directory".as_ptr())
                                                .add(i)
                                                != 0
                                        })
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            )),
                            LvalueRef::bind(p),
                            ec,
                        );
                        __p
                    },
                    "filesystem_error",
                    [
                        ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: LvalueRef<Const<std_filesystem_directory_iterator>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_filesystem_directory_iterator;
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_10(
            &raw mut (*this).directory_,
            LvalueRef::bind(&(*_a0).directory_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).directory_));
            }
        });
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        _a0: RvalueRef<std_filesystem_directory_iterator>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_filesystem_directory_iterator;
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_12(
            &raw mut (*this).directory_,
            RvalueRef::bind(&mut (*_a0).directory_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).directory_));
            }
        });
    }
}
impl IteratorTraits for std_filesystem_directory_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_directory_entry;
    type Pointer = *const std_filesystem_directory_entry;
    type Reference = LvalueRef<Const<std_filesystem_directory_entry>>;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_filesystem_directory_iterator {
    fn default() -> Self {
        unsafe {
            std_filesystem_directory_iterator {
                directory_: <std_shared_ptr_std_filesystem___cpp2rust_directory_>::default(),
            }
        }
    }
}
pub unsafe fn begin_208(
    __return: *mut std_filesystem_directory_iterator,
    it: ParameterObject<std_filesystem_directory_iterator>,
) {
    let it = it.as_ptr() as *mut std_filesystem_directory_iterator;
    std_filesystem_directory_iterator::constructor_8(__return, RvalueRef::bind(it));
    return;
}
pub unsafe fn end_209(
    __return: *mut std_filesystem_directory_iterator,
    _a0: ParameterObject<std_filesystem_directory_iterator>,
) {
    let _a0 = _a0.as_ptr() as *mut std_filesystem_directory_iterator;
    __return.write(<std_filesystem_directory_iterator>::default());
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem___cpp2rust_directory_stack {
    pub directories: CxxVector<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    pub options: std_filesystem_directory_options,
    pub pending: bool,
}
impl std_filesystem___cpp2rust_directory_stack {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_filesystem___cpp2rust_directory_stack>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_filesystem___cpp2rust_directory_stack;
        Constructor::construct(
            &raw mut (*this).directories,
            ((&(*_a0).directories).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).directories));
            }
        });
        (&raw mut (*this).options).write((*_a0).options);
        (&raw mut (*this).pending).write((*_a0).pending);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_filesystem___cpp2rust_directory_stack>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_filesystem___cpp2rust_directory_stack;
        Constructor::construct(
            &raw mut (*this).directories,
            ((&mut (*_a0).directories).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).directories));
            }
        });
        (&raw mut (*this).options).write((*_a0).options);
        (&raw mut (*this).pending).write((*_a0).pending);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).directories, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).directories));
            }
        });
        (&raw mut (*this).options).write(std_filesystem_directory_options_none);
        (&raw mut (*this).pending).write(true);
    }
}
pub unsafe fn operator_eq_210(
    a: LvalueRef<Const<std_filesystem_recursive_directory_iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_recursive_directory_iterator;
    return {
        let _p: *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ = &(*a).stack_;
        operator_eq_106(LvalueRef::bind(_p), std::ptr::null_mut())
    };
}
pub unsafe fn operator_eq_211(
    a: LvalueRef<Const<std_filesystem_recursive_directory_iterator>>,
    b: LvalueRef<Const<std_filesystem_recursive_directory_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_recursive_directory_iterator;
    let b = b.as_ptr() as *const std_filesystem_recursive_directory_iterator;
    return {
        let _a: *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ = &(*a).stack_;
        let _b: *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ = &(*b).stack_;
        operator_eq_104(LvalueRef::bind(_a), LvalueRef::bind(_b))
    };
}
pub unsafe fn operator_ne_212(
    a: LvalueRef<Const<std_filesystem_recursive_directory_iterator>>,
    b: LvalueRef<Const<std_filesystem_recursive_directory_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_recursive_directory_iterator;
    let b = b.as_ptr() as *const std_filesystem_recursive_directory_iterator;
    return !({
        let _a: *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ = &(*a).stack_;
        let _b: *const std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ = &(*b).stack_;
        operator_eq_104(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_recursive_directory_iterator {
    stack_: std_shared_ptr_std_filesystem___cpp2rust_directory_stack_,
}
impl std_filesystem_recursive_directory_iterator {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, p: LvalueRef<Const<std_filesystem_path>>) {
        let p = p.as_ptr() as *const std_filesystem_path;
        (&raw mut (*this).stack_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stack_));
            }
        });
        std_filesystem_recursive_directory_iterator::open_21(
            LvalueRef::bind(this),
            LvalueRef::bind(p),
            std_filesystem_directory_options_none,
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        (&raw mut (*this).stack_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stack_));
            }
        });
        std_filesystem_recursive_directory_iterator::open_21(
            LvalueRef::bind(this),
            LvalueRef::bind(p),
            options,
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        (&raw mut (*this).stack_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stack_));
            }
        });
        std_filesystem_recursive_directory_iterator::open_20(
            LvalueRef::bind(this),
            LvalueRef::bind(p),
            options,
            LvalueRef::bind(ec),
        );
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        (&raw mut (*this).stack_)
            .write(<std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stack_));
            }
        });
        std_filesystem_recursive_directory_iterator::open_20(
            LvalueRef::bind(this),
            LvalueRef::bind(p),
            std_filesystem_directory_options_none,
            LvalueRef::bind(ec),
        );
    }
    pub unsafe fn options(this: LvalueRef<Const<Self>>) -> std_filesystem_directory_options {
        let this = this.as_ptr() as *const std_filesystem_recursive_directory_iterator;
        return (*std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
            LvalueRef::bind(&raw const (*this).stack_),
        ))
        .options;
    }
    pub unsafe fn depth(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_recursive_directory_iterator;
        return ((((*std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
            LvalueRef::bind(&raw const (*this).stack_),
        ))
        .directories)
            .size()) as i32)
            - (1);
    }
    pub unsafe fn recursion_pending(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_recursive_directory_iterator;
        return (*std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
            LvalueRef::bind(&raw const (*this).stack_),
        ))
        .pending;
    }
    pub unsafe fn disable_recursion_pending(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_recursive_directory_iterator;
        (*std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
            LvalueRef::bind(&raw const (*this).stack_),
        ))
        .pending = false;
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_directory_entry>> {
        let this = this.as_ptr() as *const std_filesystem_recursive_directory_iterator;
        return LvalueRef ::bind ( & ( * std_shared_ptr_std_filesystem___cpp2rust_directory_ :: operator_arrow ( LvalueRef::bind(&raw const (*(( * std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . stack_ ) , ) ) . directories ).back()) ) , ) ) . entry ) ;
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *const std_filesystem_directory_entry {
        let this = this.as_ptr() as *const std_filesystem_recursive_directory_iterator;
        return (   &raw mut ( * std_shared_ptr_std_filesystem___cpp2rust_directory_ :: operator_arrow ( LvalueRef::bind(&raw const (*(( * std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . stack_ ) , ) ) . directories ).back()) ) , ) ) . entry as *mut std_filesystem_directory_entry   ) .cast_const() ;
    }
    pub unsafe fn operator_inc_12(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_filesystem_recursive_directory_iterator> {
        let this = this.as_ptr() as *mut std_filesystem_recursive_directory_iterator;
        let mut ec: std_error_code = <std_error_code>::default();
        std_filesystem_recursive_directory_iterator::increment(
            LvalueRef::bind(this),
            LvalueRef::bind(&mut ec),
        );
        if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
            {
                temporary!(__tmp_195: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_filesystem_filesystem_error =
                            Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                        std_filesystem_filesystem_error::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_195 = std::slice::from_raw_parts(
                                    c"cannot increment recursive directory iterator".as_ptr(),
                                    (0..)
                                        .take_while(|&i| {
                                            *(c"cannot increment recursive directory iterator"
                                                .as_ptr())
                                            .add(i)
                                                != 0
                                        })
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            )),
                            ec,
                        );
                        __p
                    },
                    "filesystem_error",
                    [
                        ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn increment(
        this: LvalueRef<Self>,
        ec: LvalueRef<std_error_code>,
    ) -> LvalueRef<std_filesystem_recursive_directory_iterator> {
        let this = this.as_ptr() as *mut std_filesystem_recursive_directory_iterator;
        let ec = ec.as_ptr() as *mut std_error_code;
        if !(std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::to_bool(LvalueRef::bind(
            &raw const (*this).stack_,
        ))) {
            __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_invalid_argument);
            return LvalueRef::bind(&mut (*this));
        }
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        let pending: bool =
            (*std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                LvalueRef::bind(&raw const (*this).stack_),
            ))
            .pending;
        (*std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
            LvalueRef::bind(&raw const (*this).stack_),
        ))
        .pending = true;
        if (pending)
            && (std_filesystem_recursive_directory_iterator::should_recurse(
                LvalueRef::bind((this).cast_const()),
                LvalueRef::bind(ec),
            ))
        {
            object!(
                directory,
                std_shared_ptr_std_filesystem___cpp2rust_directory_,
                |directory| {
                    temporary!(__tmp_196: bool = ZeroInitialization::zero_init());
                    {
                        let _args_0: *const std_filesystem_path  =  (std_filesystem_directory_entry::path ( LvalueRef::bind(&raw const (   * ((std_filesystem_recursive_directory_iterator :: operator_deref ( LvalueRef::bind(&raw const ( * this ) ) , ) ).as_ptr() as *const std_filesystem_directory_entry )   ) ) , ) ).as_ptr() as *const std_filesystem_path   ;
                        temporary!(__tmp_196 = std_filesystem_recursive_directory_iterator::skips_permission_denied ( LvalueRef::bind(( this ) .cast_const() ) , ) );
                        make_shared_101(
                            directory,
                            LvalueRef::bind(_args_0),
                            RvalueRef::bind(&mut __tmp_196),
                            LvalueRef::bind(ec),
                        )
                    }
                }
            );
            if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
                std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::reset(LvalueRef::bind(
                    &raw mut (*this).stack_,
                ));
                return LvalueRef::bind(&mut (*this));
            }
            if std_filesystem___cpp2rust_directory::is_open(LvalueRef::bind(
                &raw const (*(std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                    LvalueRef::bind(&raw const directory),
                ))
                .cast_const()),
            )) {
                CxxVector::push_back((& mut ( * std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . stack_ ) , ) ) . directories ).bind_lvalue(), (& mut directory ).bind_lvalue_const()) ;
            }
        }
        if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::reset(LvalueRef::bind(
                &raw mut (*this).stack_,
            ));
            return LvalueRef::bind(&mut (*this));
        }
        std_filesystem_recursive_directory_iterator::advance(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_14(
        this: LvalueRef<Self>,
        __return: *mut std_filesystem___cpp2rust_directory_entry_proxy,
        mut _a0: i32,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_recursive_directory_iterator;
        let old: *mut std_filesystem___cpp2rust_directory_entry_proxy =
            __return as *mut std_filesystem___cpp2rust_directory_entry_proxy;
        std_filesystem___cpp2rust_directory_entry_proxy::constructor_1(
            __return,
            LvalueRef::bind(
                &(*((std_filesystem_recursive_directory_iterator::operator_deref(LvalueRef::bind(
                    &raw const (*this),
                )))
                .as_ptr() as *const std_filesystem_directory_entry)),
            ),
        );
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_filesystem_recursive_directory_iterator::operator_inc_12(LvalueRef::bind(
            &raw mut (*this),
        ));
        _returned_old.release();
        return;
    }
    pub unsafe fn pop_15(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) {
        let this = this.as_ptr() as *mut std_filesystem_recursive_directory_iterator;
        let ec = ec.as_ptr() as *mut std_error_code;
        if !(std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::to_bool(LvalueRef::bind(
            &raw const (*this).stack_,
        ))) {
            __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_invalid_argument);
            return;
        }
        CxxVector::pop_back(
            (&mut (*std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                LvalueRef::bind(&raw const (*this).stack_),
            ))
            .directories)
                .bind_lvalue(),
        );
        if ((*std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
            LvalueRef::bind(&raw const (*this).stack_),
        ))
        .directories)
            .empty()
        {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::reset(LvalueRef::bind(
                &raw mut (*this).stack_,
            ));
        } else {
            std_filesystem_recursive_directory_iterator::advance(
                LvalueRef::bind(this),
                LvalueRef::bind(ec),
            );
        }
    }
    pub unsafe fn pop_16(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_recursive_directory_iterator;
        let dereferenceable: bool =
            std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::to_bool(LvalueRef::bind(
                &raw const (*this).stack_,
            ));
        let mut ec: std_error_code = <std_error_code>::default();
        std_filesystem_recursive_directory_iterator::pop_15(
            LvalueRef::bind(this),
            LvalueRef::bind(&mut ec),
        );
        if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
            {
                temporary!(__tmp_197: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_filesystem_filesystem_error =
                            Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                        std_filesystem_filesystem_error::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_197 = {
                                    let mut __tmp_198 = {
                                        if dereferenceable {
                                            c"recursive directory iterator cannot pop".as_ptr()
                                        } else {
                                            c"non-dereferenceable recursive directory iterator cannot pop" .as_ptr()
                                        }
                                    };
                                    std::slice::from_raw_parts(
                                        __tmp_198,
                                        (0..).take_while(|&i| *(__tmp_198).add(i) != 0).count() + 1,
                                    )
                                    .to_vec()
                                }
                            )),
                            ec,
                        );
                        __p
                    },
                    "filesystem_error",
                    [
                        ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
    }
    unsafe fn skips_permission_denied(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_recursive_directory_iterator;
        return ({
            let _a: std_filesystem_directory_options =
                (*std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                    LvalueRef::bind(&raw const (*this).stack_),
                ))
                .options;
            operator_bitand_128(_a, std_filesystem_directory_options_skip_permission_denied)
        }) != (std_filesystem_directory_options_none);
    }
    unsafe fn should_recurse(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_recursive_directory_iterator;
        let ec = ec.as_ptr() as *mut std_error_code;
        let entry: *const std_filesystem_directory_entry =
            &(*((std_filesystem_recursive_directory_iterator::operator_deref(LvalueRef::bind(
                &raw const (*this),
            )))
            .as_ptr() as *const std_filesystem_directory_entry));
        if !(std_filesystem_directory_entry::is_symlink_34(
            LvalueRef::bind(&raw const (*entry)),
            LvalueRef::bind(ec),
        )) {
            return (!(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec)))))
                && (std_filesystem_directory_entry::is_directory_24(
                    LvalueRef::bind(&raw const (*entry)),
                    LvalueRef::bind(ec),
                ));
        }
        if ({
            let _a: std_filesystem_directory_options =
                (*std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                    LvalueRef::bind(&raw const (*this).stack_),
                ))
                .options;
            operator_bitand_128(
                _a,
                std_filesystem_directory_options_follow_directory_symlink,
            )
        }) == (std_filesystem_directory_options_none)
        {
            return false;
        }
        let result: bool = std_filesystem_directory_entry::is_directory_24(
            LvalueRef::bind(&raw const (*entry)),
            LvalueRef::bind(ec),
        );
        if __cpp2rust_is_not_found_140(LvalueRef::bind(ec)) {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        }
        return result;
    }
    unsafe fn advance(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) {
        let this = this.as_ptr() as *mut std_filesystem_recursive_directory_iterator;
        let ec = ec.as_ptr() as *mut std_error_code;
        'loop_: while ! ( std_filesystem___cpp2rust_directory::advance ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std_filesystem___cpp2rust_directory_ :: operator_arrow ( LvalueRef::bind(&raw const (*(( * std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . stack_ ) , ) ) . directories ).back()) ) , ) ) ) , LvalueRef ::bind ( ec ) , ) ) { if std_error_code::to_bool ( LvalueRef::bind(&raw const ( * ec ) ) , ) { std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::reset ( LvalueRef::bind(&raw mut ( * this ) . stack_ ) , ) ;
;
return ;
;
} CxxVector::pop_back((& mut ( * std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . stack_ ) , ) ) . directories ).bind_lvalue()) ;
if (( * std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . stack_ ) , ) ) . directories ).empty() { std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::reset ( LvalueRef::bind(&raw mut ( * this ) . stack_ ) , ) ;
;
return ;
;
} }
    }
    unsafe fn open_20(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_recursive_directory_iterator;
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        object!(
            directory,
            std_shared_ptr_std_filesystem___cpp2rust_directory_,
            |directory| {
                temporary!(__tmp_199: bool = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_199 = ({
                            let _a: std_filesystem_directory_options = options;
                            operator_bitand_128(
                                _a,
                                std_filesystem_directory_options_skip_permission_denied,
                            )
                        }) != (std_filesystem_directory_options_none)
                    );
                    make_shared_101(
                        directory,
                        LvalueRef::bind(p),
                        RvalueRef::bind(&mut __tmp_199),
                        LvalueRef::bind(ec),
                    )
                }
            }
        );
        if (std_filesystem___cpp2rust_directory::is_open(LvalueRef::bind(
            &raw const (*(std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                LvalueRef::bind(&raw const directory),
            ))
            .cast_const()),
        ))) && (std_filesystem___cpp2rust_directory::advance(
            LvalueRef::bind(
                &raw mut (*std_shared_ptr_std_filesystem___cpp2rust_directory_::operator_arrow(
                    LvalueRef::bind(&raw const directory),
                )),
            ),
            LvalueRef::bind(ec),
        )) {
            {
                temporary!(__tmp_200: std_shared_ptr_std_filesystem___cpp2rust_directory_stack_ = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_200, make_shared_102(&raw mut __tmp_200,));
                    assign!((*this).stack_ = RvalueRef(__tmp_200))
                }
            };
            CxxVector::push_back(
                (&mut (*std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                    LvalueRef::bind(&raw const (*this).stack_),
                ))
                .directories)
                    .bind_lvalue(),
                (&mut directory).bind_lvalue_const(),
            );
            (*std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::operator_arrow(
                LvalueRef::bind(&raw const (*this).stack_),
            ))
            .options = options;
        }
    }
    unsafe fn open_21(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut options: std_filesystem_directory_options,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_recursive_directory_iterator;
        let p = p.as_ptr() as *const std_filesystem_path;
        let mut ec: std_error_code = <std_error_code>::default();
        std_filesystem_recursive_directory_iterator::open_20(
            LvalueRef::bind(this),
            LvalueRef::bind(p),
            options,
            LvalueRef::bind(&mut ec),
        );
        if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
            {
                temporary!(__tmp_201: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_filesystem_filesystem_error =
                            Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                        std_filesystem_filesystem_error::constructor_2(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_201 = std::slice::from_raw_parts(
                                    c"recursive directory iterator cannot open directory".as_ptr(),
                                    (0..)
                                        .take_while(|&i| {
                                            *(c"recursive directory iterator cannot open directory"
                                                .as_ptr())
                                            .add(i)
                                                != 0
                                        })
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            )),
                            LvalueRef::bind(p),
                            ec,
                        );
                        __p
                    },
                    "filesystem_error",
                    [
                        ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: LvalueRef<Const<std_filesystem_recursive_directory_iterator>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_filesystem_recursive_directory_iterator;
        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::constructor_10(
            &raw mut (*this).stack_,
            LvalueRef::bind(&(*_a0).stack_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stack_));
            }
        });
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        _a0: RvalueRef<std_filesystem_recursive_directory_iterator>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_filesystem_recursive_directory_iterator;
        std_shared_ptr_std_filesystem___cpp2rust_directory_stack_::constructor_12(
            &raw mut (*this).stack_,
            RvalueRef::bind(&mut (*_a0).stack_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stack_));
            }
        });
    }
}
impl IteratorTraits for std_filesystem_recursive_directory_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_directory_entry;
    type Pointer = *const std_filesystem_directory_entry;
    type Reference = LvalueRef<Const<std_filesystem_directory_entry>>;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_filesystem_recursive_directory_iterator {
    fn default() -> Self {
        unsafe {
            std_filesystem_recursive_directory_iterator {
                stack_: <std_shared_ptr_std_filesystem___cpp2rust_directory_stack_>::default(),
            }
        }
    }
}
pub unsafe fn is_empty_213(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let st: std_filesystem_file_status = status_143(LvalueRef::bind(p), LvalueRef::bind(ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
        return false;
    }
    let result: bool = {
        temporary!(__tmp_202: std_filesystem_directory_iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_203: std_filesystem_directory_iterator = ZeroInitialization::zero_init());
        if is_directory_134(st) {
            {
                temporary!(
                    __tmp_202,
                    std_filesystem_directory_iterator::constructor_4(
                        &raw mut __tmp_202,
                        LvalueRef::bind(p),
                        LvalueRef::bind(ec)
                    )
                );
                temporary!(__tmp_203 = <std_filesystem_directory_iterator>::default());
                operator_eq_206(
                    LvalueRef::bind(&mut __tmp_202),
                    LvalueRef::bind(&mut __tmp_203),
                )
            }
        } else {
            (file_size_155(LvalueRef::bind(p), LvalueRef::bind(ec))) == (0_u64)
        }
    };
    return (!(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))))) && (result);
}
pub unsafe fn is_empty_214(p: LvalueRef<Const<std_filesystem_path>>) -> bool {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: bool = is_empty_213(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_204: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_204 = std::slice::from_raw_parts(
                                c"cannot check if file is empty".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot check if file is empty".as_ptr())
                                        .add(i)
                                        != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn remove_all_215(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let st: std_filesystem_file_status =
        symlink_status_145(LvalueRef::bind(p), LvalueRef::bind(ec));
    if !(exists_132(st)) {
        if status_known_131(st) {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
            return 0_u64;
        }
        return -1_i32 as u64;
    }
    let mut count: u64 = 0_u64;
    if is_directory_134(st) {
        object!(entries, CxxVector<std_filesystem_path>, |entries| {
            Constructor::construct(entries, ())
        });
        object!(
            it,
            std_filesystem_directory_iterator::constructor_4(
                LvalueRef::bind(p),
                LvalueRef::bind(ec)
            )
        );
        'loop_: while {
            temporary!(__tmp_205: std_filesystem_directory_iterator = ZeroInitialization::zero_init());
            (!(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec)))))
                && ({
                    let _a: *const std_filesystem_directory_iterator = &it;
                    temporary!(__tmp_205 = <std_filesystem_directory_iterator>::default());
                    operator_ne_207(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_205))
                })
        } {
            CxxVector::push_back(
                (&mut entries).bind_lvalue(),
                ((std_filesystem_directory_entry::path(LvalueRef::bind(
                    &raw const (*std_filesystem_directory_iterator::operator_arrow(
                        LvalueRef::bind(&raw const it),
                    )),
                )))
                .as_ptr() as *const std_filesystem_path)
                    .bind_lvalue_const(),
            );
            std_filesystem_directory_iterator::increment(
                LvalueRef::bind(&raw mut it),
                LvalueRef::bind(ec),
            );
        }
        if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
            return -1_i32 as u64;
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((entries).size()) {
                'for_body: {
                    count = (count).wrapping_add(remove_all_215(
                        LvalueRef::bind(&(*(entries).element(i))),
                        LvalueRef::bind(ec),
                    ));
                    if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
                        return -1_i32 as u64;
                    }
                }
                i.prefix_inc();
            }
        }
    }
    if remove_192(LvalueRef::bind(p), LvalueRef::bind(ec)) {
        count.prefix_inc();
    }
    return if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
        -1_i32 as u64
    } else {
        count
    };
}
pub unsafe fn remove_all_216(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: u64 = remove_all_215(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_206: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_206 = std::slice::from_raw_parts(
                                c"cannot remove all".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot remove all".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn __cpp2rust_copy_contents_217(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    mut mode: u32,
    mut overwrite: bool,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let from = from.as_ptr() as *const std_filesystem_path;
    let to = to.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let in_: i32 = libc::open(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*from))) as *const i8,
        ((::libc::O_RDONLY) | (::libc::O_CLOEXEC)) as i32,
    );
    if (in_) == (-1_i32) {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        return false;
    }
    let out: i32 = libc::open(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*to))) as *const i8,
        ((((::libc::O_WRONLY) | (::libc::O_CREAT)) | (::libc::O_CLOEXEC))
            | (if overwrite {
                ::libc::O_TRUNC
            } else {
                ::libc::O_EXCL
            })) as i32,
        128,
    );
    if (out) == (-1_i32) {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        libc::close(in_);
        return false;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    if (libc::fchmod(out, mode)) != (0) {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
    }
    let mut buffer: [libc::c_char; 4096] = [0 as libc::c_char; 4096];
    'loop_: while !(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec)))) {
        let size: isize = libc::read(
            in_,
            buffer.as_mut_ptr() as *mut ::libc::c_void,
            ::std::mem::size_of::<[libc::c_char; 4096]>(),
        );
        if (size) == (0_isize) {
            break;
        }
        if (size) < (0_isize) {
            __cpp2rust_set_errno_138(LvalueRef::bind(ec));
            break;
        }
        let mut written: isize = 0_isize;
        'loop_: while (written) < (size) {
            let n: isize = libc::write(
                out,
                buffer.as_mut_ptr().offset((written) as isize) as *const ::libc::c_void,
                ((size) - (written)) as usize,
            );
            if (n) < (0_isize) {
                __cpp2rust_set_errno_138(LvalueRef::bind(ec));
                break;
            }
            written += n;
        }
    }
    libc::close(in_);
    if ((libc::close(out)) != (0))
        && (!(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec)))))
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
    }
    return !(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))));
}
pub unsafe fn __cpp2rust_has_218(
    mut options: std_filesystem_copy_options,
    mut option: std_filesystem_copy_options,
) -> bool {
    return ({
        let _a: std_filesystem_copy_options = options;
        operator_bitand_126(_a, option)
    }) != (std_filesystem_copy_options_none);
}
pub unsafe fn copy_file_219(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    mut options: std_filesystem_copy_options,
    ec: LvalueRef<std_error_code>,
) -> bool {
    let from = from.as_ptr() as *const std_filesystem_path;
    let to = to.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let skip: bool = __cpp2rust_has_218(options, std_filesystem_copy_options_skip_existing);
    let overwrite: bool =
        __cpp2rust_has_218(options, std_filesystem_copy_options_overwrite_existing);
    let update: bool = __cpp2rust_has_218(options, std_filesystem_copy_options_update_existing);
    if (((skip as i32) + (overwrite as i32)) + (update as i32)) > (1) {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_invalid_argument);
        return false;
    }
    let mut to_stat: ::libc::stat = std::mem::zeroed();
    let to_exists: bool = (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*to))),
        &mut to_stat as *mut ::libc::stat,
    )) == (0);
    if !(to_exists) {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        if !(__cpp2rust_is_not_found_140(LvalueRef::bind(ec))) {
            return false;
        }
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    } else if skip {
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        return false;
    }
    let mut from_stat: ::libc::stat = std::mem::zeroed();
    if (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*from))),
        &mut from_stat as *mut ::libc::stat,
    )) != (0)
    {
        __cpp2rust_set_errno_138(LvalueRef::bind(ec));
        return false;
    }
    if !(((from_stat.st_mode) & (61440_u32)) == ((32768) as u32)) {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_invalid_argument);
        return false;
    }
    if to_exists {
        if !(((to_stat.st_mode) & (61440_u32)) == ((32768) as u32)) {
            __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_invalid_argument);
            return false;
        }
        if (((to_stat.st_dev) == (from_stat.st_dev)) && ((to_stat.st_ino) == (from_stat.st_ino)))
            || ((!(overwrite)) && (!(update)))
        {
            __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_file_exists);
            return false;
        }
        if (update)
            && ((((*(&raw mut (*(&mut from_stat as *mut ::libc::stat)).st_mtime)
                .cast::<::libc::timespec>())
            .tv_sec)
                < ((*(&raw mut (*(&mut to_stat as *mut ::libc::stat)).st_mtime)
                    .cast::<::libc::timespec>())
                .tv_sec))
                || ((((*(&raw mut (*(&mut from_stat as *mut ::libc::stat)).st_mtime)
                    .cast::<::libc::timespec>())
                .tv_sec)
                    == ((*(&raw mut (*(&mut to_stat as *mut ::libc::stat)).st_mtime)
                        .cast::<::libc::timespec>())
                    .tv_sec))
                    && (((*(&raw mut (*(&mut from_stat as *mut ::libc::stat)).st_mtime)
                        .cast::<::libc::timespec>())
                    .tv_nsec)
                        <= ((*(&raw mut (*(&mut to_stat as *mut ::libc::stat)).st_mtime)
                            .cast::<::libc::timespec>())
                        .tv_nsec))))
        {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
            return false;
        }
    }
    return __cpp2rust_copy_contents_217(
        LvalueRef::bind(from),
        LvalueRef::bind(to),
        from_stat.st_mode,
        (overwrite) || (update),
        LvalueRef::bind(ec),
    );
}
pub unsafe fn copy_file_220(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    mut options: std_filesystem_copy_options,
) -> bool {
    let from = from.as_ptr() as *const std_filesystem_path;
    let to = to.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: bool = copy_file_219(
        LvalueRef::bind(from),
        LvalueRef::bind(to),
        options,
        LvalueRef::bind(&mut ec),
    );
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_207: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_3(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_207 = std::slice::from_raw_parts(
                                c"cannot copy file".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot copy file".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(from),
                        LvalueRef::bind(to),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn __cpp2rust_copy_221(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    mut options: std_filesystem_copy_options,
    mut nested: bool,
    ec: LvalueRef<std_error_code>,
) {
    let from = from.as_ptr() as *const std_filesystem_path;
    let to = to.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let skip_symlinks: bool =
        __cpp2rust_has_218(options, std_filesystem_copy_options_skip_symlinks);
    let create_symlinks: bool =
        __cpp2rust_has_218(options, std_filesystem_copy_options_create_symlinks);
    let copy_symlinks: bool =
        __cpp2rust_has_218(options, std_filesystem_copy_options_copy_symlinks);
    let use_lstat: bool = (create_symlinks) || (skip_symlinks);
    let f: std_filesystem_file_status = if (use_lstat) || (copy_symlinks) {
        symlink_status_145(LvalueRef::bind(from), LvalueRef::bind(ec))
    } else {
        status_143(LvalueRef::bind(from), LvalueRef::bind(ec))
    };
    if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
        return;
    }
    let t: std_filesystem_file_status = if use_lstat {
        symlink_status_145(LvalueRef::bind(to), LvalueRef::bind(ec))
    } else {
        status_143(LvalueRef::bind(to), LvalueRef::bind(ec))
    };
    if !(status_known_131(t)) {
        return;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    if (exists_132(t))
        && (equivalent_175(
            LvalueRef::bind(from),
            LvalueRef::bind(to),
            LvalueRef::bind(ec),
        ))
        && (!(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec)))))
    {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_file_exists);
        return;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    if (is_other_137(f)) || (is_other_137(t)) {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_invalid_argument);
        return;
    }
    if (is_directory_134(f)) && (is_regular_file_135(t)) {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_is_a_directory);
        return;
    }
    if is_symlink_136(f) {
        if skip_symlinks {
            return;
        }
        if (!(exists_132(t))) && (copy_symlinks) {
            copy_symlink_184(
                LvalueRef::bind(from),
                LvalueRef::bind(to),
                LvalueRef::bind(ec),
            );
        } else {
            __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_invalid_argument);
        }
    } else if is_regular_file_135(f) {
        if __cpp2rust_has_218(options, std_filesystem_copy_options_directories_only) {
            return;
        }
        if create_symlinks {
            create_symlink_179(
                LvalueRef::bind(from),
                LvalueRef::bind(to),
                LvalueRef::bind(ec),
            );
        } else if __cpp2rust_has_218(options, std_filesystem_copy_options_create_hard_links) {
            create_hard_link_182(
                LvalueRef::bind(from),
                LvalueRef::bind(to),
                LvalueRef::bind(ec),
            );
        } else if is_directory_134(t) {
            {
                temporary!(__tmp_209: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_208: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    let _from: *const std_filesystem_path = from;
                    temporary!(__tmp_208, {
                        let _a: *const std_filesystem_path = to;
                        temporary!(
                            __tmp_209,
                            std_filesystem_path::filename(
                                LvalueRef::bind(&raw const (*from)),
                                &raw mut __tmp_209,
                            )
                        );
                        operator_div_108(
                            &raw mut __tmp_208,
                            LvalueRef::bind(_a),
                            LvalueRef::bind(&mut __tmp_209),
                        )
                    });
                    copy_file_219(
                        LvalueRef::bind(_from),
                        LvalueRef::bind(&mut __tmp_208),
                        options,
                        LvalueRef::bind(ec),
                    )
                }
            };
        } else {
            copy_file_219(
                LvalueRef::bind(from),
                LvalueRef::bind(to),
                options,
                LvalueRef::bind(ec),
            );
        }
    } else if (is_directory_134(f)) && (create_symlinks) {
        __cpp2rust_set_139(LvalueRef::bind(ec), std_errc_is_a_directory);
    } else if (is_directory_134(f))
        && ((__cpp2rust_has_218(options, std_filesystem_copy_options_recursive))
            || (((options) == (std_filesystem_copy_options_none)) && (!(nested))))
    {
        if (!(exists_132(t)))
            && (!(create_directory_189(
                LvalueRef::bind(to),
                LvalueRef::bind(from),
                LvalueRef::bind(ec),
            )))
        {
            return;
        }
        object!(
            it,
            std_filesystem_directory_iterator::constructor_4(
                LvalueRef::bind(from),
                LvalueRef::bind(ec)
            )
        );
        'loop_: while {
            temporary!(__tmp_210: std_filesystem_directory_iterator = ZeroInitialization::zero_init());
            (!(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec)))))
                && ({
                    let _a: *const std_filesystem_directory_iterator = &it;
                    temporary!(__tmp_210 = <std_filesystem_directory_iterator>::default());
                    operator_ne_207(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_210))
                })
        } {
            {
                temporary!(__tmp_212: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_211: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    let _from: *const std_filesystem_path =
                        (std_filesystem_directory_entry::path(LvalueRef::bind(
                            &raw const (*std_filesystem_directory_iterator::operator_arrow(
                                LvalueRef::bind(&raw const it),
                            )),
                        )))
                        .as_ptr() as *const std_filesystem_path;
                    temporary!(__tmp_211, {
                        let _a: *const std_filesystem_path = to;
                        temporary!(__tmp_212, std_filesystem_path::filename ( LvalueRef::bind(&raw const ( * ((std_filesystem_directory_entry::path ( LvalueRef::bind(&raw const ( * std_filesystem_directory_iterator :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ) , ) ).as_ptr() as *const std_filesystem_path ) ) ) , &raw mut __tmp_212 , ) );
                        operator_div_108(
                            &raw mut __tmp_211,
                            LvalueRef::bind(_a),
                            LvalueRef::bind(&mut __tmp_212),
                        )
                    });
                    __cpp2rust_copy_221(
                        LvalueRef::bind(_from),
                        LvalueRef::bind(&mut __tmp_211),
                        options,
                        true,
                        LvalueRef::bind(ec),
                    )
                }
            };
            if !(std_error_code::to_bool(LvalueRef::bind(&raw const (*ec)))) {
                std_filesystem_directory_iterator::increment(
                    LvalueRef::bind(&raw mut it),
                    LvalueRef::bind(ec),
                );
            }
        }
    }
}
pub unsafe fn copy_222(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    mut options: std_filesystem_copy_options,
    ec: LvalueRef<std_error_code>,
) {
    let from = from.as_ptr() as *const std_filesystem_path;
    let to = to.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    __cpp2rust_copy_221(
        LvalueRef::bind(from),
        LvalueRef::bind(to),
        options,
        false,
        LvalueRef::bind(ec),
    );
}
pub unsafe fn copy_223(
    from: LvalueRef<Const<std_filesystem_path>>,
    to: LvalueRef<Const<std_filesystem_path>>,
    mut options: std_filesystem_copy_options,
) {
    let from = from.as_ptr() as *const std_filesystem_path;
    let to = to.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    copy_222(
        LvalueRef::bind(from),
        LvalueRef::bind(to),
        options,
        LvalueRef::bind(&mut ec),
    );
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_213: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_3(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_213 = std::slice::from_raw_parts(
                                c"cannot copy".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"cannot copy".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(from),
                        LvalueRef::bind(to),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
}
pub unsafe fn write_224(
    p: LvalueRef<Const<std_filesystem_path>>,
    s: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    let s = s.as_ptr() as *const Vec<libc::c_char>;
    object!(o, Stream, |o| basic_ofstream_construct_225(
        o,
        LvalueRef::bind(p),
        Stream::OUT,
    ));
    {
        (o).put_str(&string_bytes(&(*s)));
    };
}
pub unsafe fn read_226(__return: *mut Vec<libc::c_char>, p: LvalueRef<Const<std_filesystem_path>>) {
    let p = p.as_ptr() as *const std_filesystem_path;
    object!(i, Stream, |i| basic_ifstream_construct_227(
        i,
        LvalueRef::bind(p),
        Stream::IN,
    ));
    let mut s: Vec<libc::c_char> = vec![0];
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        (i).get_line(&mut s, b'\n');
    };
    __return.write(std::mem::replace(&mut s, vec![0]));
    return;
}
pub unsafe fn attempt_228(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_217,) => {
                                        (*__tmp_217).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_216,) => {
                                    (*__tmp_216).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_216)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_215,) => {
                                    (*__tmp_215).put(' ' as libc::c_char);
                                    &mut (*__tmp_215)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_214,) => {
                        (*__tmp_214).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_229(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_221,) => {
                                        (*__tmp_221).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_220,) => {
                                    (*__tmp_220).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_220)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_219,) => {
                                    (*__tmp_219).put(' ' as libc::c_char);
                                    &mut (*__tmp_219)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_218,) => {
                        (*__tmp_218).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_230(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_225,) => {
                                        (*__tmp_225).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_224,) => {
                                    (*__tmp_224).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_224)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_223,) => {
                                    (*__tmp_223).put(' ' as libc::c_char);
                                    &mut (*__tmp_223)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_222,) => {
                        (*__tmp_222).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_231(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_229,) => {
                                        (*__tmp_229).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_228,) => {
                                    (*__tmp_228).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_228)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_227,) => {
                                    (*__tmp_227).put(' ' as libc::c_char);
                                    &mut (*__tmp_227)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_226,) => {
                        (*__tmp_226).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_232(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_233,) => {
                                        (*__tmp_233).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_232,) => {
                                    (*__tmp_232).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_232)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_231,) => {
                                    (*__tmp_231).put(' ' as libc::c_char);
                                    &mut (*__tmp_231)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_230,) => {
                        (*__tmp_230).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_233(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_237,) => {
                                        (*__tmp_237).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_236,) => {
                                    (*__tmp_236).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_236)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_235,) => {
                                    (*__tmp_235).put(' ' as libc::c_char);
                                    &mut (*__tmp_235)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_234,) => {
                        (*__tmp_234).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_234(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_241,) => {
                                        (*__tmp_241).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_240,) => {
                                    (*__tmp_240).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_240)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_239,) => {
                                    (*__tmp_239).put(' ' as libc::c_char);
                                    &mut (*__tmp_239)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_238,) => {
                        (*__tmp_238).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_235(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_245,) => {
                                        (*__tmp_245).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_244,) => {
                                    (*__tmp_244).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_244)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_243,) => {
                                    (*__tmp_243).put(' ' as libc::c_char);
                                    &mut (*__tmp_243)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_242,) => {
                        (*__tmp_242).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_236(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_249,) => {
                                        (*__tmp_249).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_248,) => {
                                    (*__tmp_248).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_248)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_247,) => {
                                    (*__tmp_247).put(' ' as libc::c_char);
                                    &mut (*__tmp_247)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_246,) => {
                        (*__tmp_246).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_237(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_253,) => {
                                        (*__tmp_253).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_252,) => {
                                    (*__tmp_252).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_252)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_251,) => {
                                    (*__tmp_251).put(' ' as libc::c_char);
                                    &mut (*__tmp_251)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_250,) => {
                        (*__tmp_250).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_238(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_257,) => {
                                        (*__tmp_257).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_256,) => {
                                    (*__tmp_256).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_256)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_255,) => {
                                    (*__tmp_255).put(' ' as libc::c_char);
                                    &mut (*__tmp_255)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_254,) => {
                        (*__tmp_254).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_239(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_261,) => {
                                        (*__tmp_261).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_260,) => {
                                    (*__tmp_260).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_260)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_259,) => {
                                    (*__tmp_259).put(' ' as libc::c_char);
                                    &mut (*__tmp_259)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_258,) => {
                        (*__tmp_258).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_240(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_265,) => {
                                        (*__tmp_265).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_264,) => {
                                    (*__tmp_264).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_264)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_263,) => {
                                    (*__tmp_263).put(' ' as libc::c_char);
                                    &mut (*__tmp_263)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_262,) => {
                        (*__tmp_262).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_241(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_269,) => {
                                        (*__tmp_269).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_268,) => {
                                    (*__tmp_268).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_268)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_267,) => {
                                    (*__tmp_267).put(' ' as libc::c_char);
                                    &mut (*__tmp_267)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_266,) => {
                        (*__tmp_266).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_242(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_273,) => {
                                        (*__tmp_273).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_272,) => {
                                    (*__tmp_272).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_272)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_271,) => {
                                    (*__tmp_271).put(' ' as libc::c_char);
                                    &mut (*__tmp_271)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_270,) => {
                        (*__tmp_270).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_243(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_277,) => {
                                        (*__tmp_277).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_276,) => {
                                    (*__tmp_276).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_276)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_275,) => {
                                    (*__tmp_275).put(' ' as libc::c_char);
                                    &mut (*__tmp_275)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_274,) => {
                        (*__tmp_274).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_244(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_281,) => {
                                        (*__tmp_281).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_280,) => {
                                    (*__tmp_280).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_280)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_279,) => {
                                    (*__tmp_279).put(' ' as libc::c_char);
                                    &mut (*__tmp_279)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_278,) => {
                        (*__tmp_278).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_245(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_285,) => {
                                        (*__tmp_285).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_284,) => {
                                    (*__tmp_284).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_284)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_283,) => {
                                    (*__tmp_283).put(' ' as libc::c_char);
                                    &mut (*__tmp_283)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_282,) => {
                        (*__tmp_282).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_246(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_289,) => {
                                        (*__tmp_289).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_288,) => {
                                    (*__tmp_288).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_288)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_287,) => {
                                    (*__tmp_287).put(' ' as libc::c_char);
                                    &mut (*__tmp_287)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_286,) => {
                        (*__tmp_286).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_247(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_293,) => {
                                        (*__tmp_293).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_292,) => {
                                    (*__tmp_292).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_292)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_291,) => {
                                    (*__tmp_291).put(' ' as libc::c_char);
                                    &mut (*__tmp_291)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_290,) => {
                        (*__tmp_290).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_248(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_297,) => {
                                        (*__tmp_297).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_296,) => {
                                    (*__tmp_296).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_296)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_295,) => {
                                    (*__tmp_295).put(' ' as libc::c_char);
                                    &mut (*__tmp_295)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_294,) => {
                        (*__tmp_294).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_249(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_301,) => {
                                        (*__tmp_301).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_300,) => {
                                    (*__tmp_300).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_300)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_299,) => {
                                    (*__tmp_299).put(' ' as libc::c_char);
                                    &mut (*__tmp_299)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_298,) => {
                        (*__tmp_298).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_250(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_305,) => {
                                        (*__tmp_305).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_304,) => {
                                    (*__tmp_304).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_304)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_303,) => {
                                    (*__tmp_303).put(' ' as libc::c_char);
                                    &mut (*__tmp_303)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_302,) => {
                        (*__tmp_302).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_251(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_309,) => {
                                        (*__tmp_309).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_308,) => {
                                    (*__tmp_308).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_308)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_307,) => {
                                    (*__tmp_307).put(' ' as libc::c_char);
                                    &mut (*__tmp_307)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_306,) => {
                        (*__tmp_306).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_252(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_313,) => {
                                        (*__tmp_313).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_312,) => {
                                    (*__tmp_312).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_312)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_311,) => {
                                    (*__tmp_311).put(' ' as libc::c_char);
                                    &mut (*__tmp_311)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_310,) => {
                        (*__tmp_310).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_253(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_317,) => {
                                        (*__tmp_317).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_316,) => {
                                    (*__tmp_316).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_316)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_315,) => {
                                    (*__tmp_315).put(' ' as libc::c_char);
                                    &mut (*__tmp_315)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_314,) => {
                        (*__tmp_314).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_254(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_321,) => {
                                        (*__tmp_321).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_320,) => {
                                    (*__tmp_320).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_320)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_319,) => {
                                    (*__tmp_319).put(' ' as libc::c_char);
                                    &mut (*__tmp_319)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_318,) => {
                        (*__tmp_318).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_255(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_325,) => {
                                        (*__tmp_325).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_324,) => {
                                    (*__tmp_324).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_324)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_323,) => {
                                    (*__tmp_323).put(' ' as libc::c_char);
                                    &mut (*__tmp_323)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_322,) => {
                        (*__tmp_322).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_256(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_329,) => {
                                        (*__tmp_329).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_328,) => {
                                    (*__tmp_328).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_328)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_327,) => {
                                    (*__tmp_327).put(' ' as libc::c_char);
                                    &mut (*__tmp_327)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_326,) => {
                        (*__tmp_326).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_257(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_333,) => {
                                        (*__tmp_333).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_332,) => {
                                    (*__tmp_332).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_332)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_331,) => {
                                    (*__tmp_331).put(' ' as libc::c_char);
                                    &mut (*__tmp_331)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_330,) => {
                        (*__tmp_330).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_258(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_337,) => {
                                        (*__tmp_337).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_336,) => {
                                    (*__tmp_336).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_336)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_335,) => {
                                    (*__tmp_335).put(' ' as libc::c_char);
                                    &mut (*__tmp_335)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_334,) => {
                        (*__tmp_334).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_259(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_341,) => {
                                        (*__tmp_341).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_340,) => {
                                    (*__tmp_340).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_340)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_339,) => {
                                    (*__tmp_339).put(' ' as libc::c_char);
                                    &mut (*__tmp_339)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_338,) => {
                        (*__tmp_338).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_260(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_345,) => {
                                        (*__tmp_345).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_344,) => {
                                    (*__tmp_344).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_344)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_343,) => {
                                    (*__tmp_343).put(' ' as libc::c_char);
                                    &mut (*__tmp_343)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_342,) => {
                        (*__tmp_342).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_261(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_349,) => {
                                        (*__tmp_349).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_348,) => {
                                    (*__tmp_348).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_348)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_347,) => {
                                    (*__tmp_347).put(' ' as libc::c_char);
                                    &mut (*__tmp_347)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_346,) => {
                        (*__tmp_346).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn attempt_262(mut name: *const libc::c_char, mut f: FnPtr<fn()>) {
    match ::libcc2rs::catch::<()>(&["NSt10filesystem16filesystem_errorE"], || unsafe {
        f.call();
        {
            {
                (*libcc2rs::cout_unsafe()).put_c_str((name) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c" ok\n".as_ptr()) as *const libc::c_char);
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<*mut std_filesystem_filesystem_error>("NSt10filesystem16filesystem_errorE")
            {
                let e: *const std_filesystem_filesystem_error = __thrown;
                match ((({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream =
                            &mut (*match (match ({
                                match ({
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((name) as *const libc::c_char);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .put_c_str((c": ".as_ptr()) as *const libc::c_char);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    }
                                } as *mut Stream,)
                                {
                                    (__tmp_353,) => {
                                        (*__tmp_353).put_c_str(
                                            (std_filesystem_filesystem_error::what_virtual(
                                                LvalueRef::bind(&raw const (*e)),
                                            ))
                                                as *const libc::c_char,
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((c" | ".as_ptr()) as *const libc::c_char);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_352,) => {
                                    (*__tmp_352).put(std_error_code::value(LvalueRef::bind(
                                        &raw const (*((std_system_error::code(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )))
                                        .as_ptr()
                                            as *const std_error_code)),
                                    )));
                                    &raw mut (*__tmp_352)
                                }
                            } as *mut Stream,)
                            {
                                (__tmp_351,) => {
                                    (*__tmp_351).put(' ' as libc::c_char);
                                    &mut (*__tmp_351)
                                }
                            });
                        let _p: *const std_filesystem_path =
                            (std_filesystem_filesystem_error::path1(LvalueRef::bind(
                                &raw const (*e),
                            )))
                            .as_ptr() as *const std_filesystem_path;
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                    })
                    .as_ptr() as *mut Stream));
                    let _p: *const std_filesystem_path =
                        (std_filesystem_filesystem_error::path2(LvalueRef::bind(&raw const (*e))))
                            .as_ptr() as *const std_filesystem_path;
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
                })
                .as_ptr() as *mut Stream) as *mut Stream,)
                {
                    (__tmp_350,) => {
                        (*__tmp_350).put('\n' as libc::c_char);
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn list_263(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut o: std_filesystem_directory_options,
) {
    let p = p.as_ptr() as *const std_filesystem_path;
    object!(names, CxxVector<Vec<libc::c_char>>, |names| {
        Constructor::construct(names, ())
    });
    {
        object!(
            it,
            std_filesystem_recursive_directory_iterator::constructor_3(LvalueRef::bind(p), o)
        );
        'loop_: while {
            temporary!(__tmp_354: std_filesystem_recursive_directory_iterator = ZeroInitialization::zero_init());
            {
                let _a: *const std_filesystem_recursive_directory_iterator = &it;
                temporary!(__tmp_354 = <std_filesystem_recursive_directory_iterator>::default());
                operator_ne_212(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_354))
            }
        } {
            'for_body: {
                if {
                    temporary!(__tmp_355: std_filesystem_path = ZeroInitialization::zero_init());
                    temporary!(__tmp_356: std_filesystem_path = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_355, std_filesystem_path::filename ( LvalueRef::bind(&raw const ( * ((std_filesystem_directory_entry::path ( LvalueRef::bind(&raw const ( * std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ) , ) ).as_ptr() as *const std_filesystem_path ) ) ) , &raw mut __tmp_355 , ) );
                        temporary!(
                            __tmp_356,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_356,
                                c"skipme".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        operator_eq_109(
                            LvalueRef::bind(&mut __tmp_355),
                            LvalueRef::bind(&mut __tmp_356),
                        )
                    }
                } {
                    std_filesystem_recursive_directory_iterator::disable_recursion_pending(
                        LvalueRef::bind(&raw mut it),
                    );
                }
                {
                    temporary!(__tmp_361: std_filesystem_path = ZeroInitialization::zero_init());
                    temporary!(__tmp_360: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    temporary!(__tmp_359: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    temporary!(__tmp_363: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    temporary!(__tmp_357: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    CxxVector::push_back((& mut names ).bind_lvalue(), (temporary!(__tmp_357 = {let mut __s =  match ( temporary!(__tmp_359 = {let mut __s =  i32::format_into( std_filesystem_recursive_directory_iterator::depth ( LvalueRef::bind(&raw const it ) , )  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>()  ; __s.append_chars(( *temporary!(__tmp_360, std_filesystem_path::string ( LvalueRef::bind(& ( * (temporary!(__tmp_361, std_filesystem_path::lexically_relative ( LvalueRef::bind(&raw const ( * ((std_filesystem_directory_entry::path ( LvalueRef::bind(&raw const ( * std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ) , ) ).as_ptr() as *const std_filesystem_path ) ) ) , &raw mut __tmp_361 , LvalueRef ::bind ( p ) , ) ) ) ) ) , &raw mut __tmp_360 , ) )   ).chars()); __s} ) as *mut Vec<libc::c_char>  , {   if std_filesystem_directory_entry::is_directory_23 ( LvalueRef::bind(&raw const ( * std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ) , ) { c"/" .as_ptr() } else { if std_filesystem_directory_entry::is_symlink_33 ( LvalueRef::bind(&raw const ( * std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ) , ) { c"@" .as_ptr() } else { c"" .as_ptr() } }    },) { (__tmp_358, mut __tmp_362,) => { {let mut __tmp2 =  std::mem::replace( &mut ( * __tmp_358 )  , vec![0])  ; __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts(  __tmp_362  , (0..).position(|i| *(__tmp_362 ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2} } }  ; __s.append_chars(( *temporary!(__tmp_363 =   if std_filesystem_directory_entry::is_regular_file_29 ( LvalueRef::bind(&raw const ( * std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ) , ) { u64::format_into( std_filesystem_directory_entry::file_size_35 ( LvalueRef::bind(&raw const ( * std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ) , )  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() } else { std::slice::from_raw_parts( c"" .as_ptr()  , (0..).take_while(|&i| *(c"" .as_ptr() ).add(i) != 0).count() + 1).to_vec() }   )   ).chars()); __s} )).bind_rvalue())
                };
            }
            std_filesystem_recursive_directory_iterator::operator_inc_12(LvalueRef::bind(
                &raw mut it,
            ));
        }
    }
    {
        temporary!(__tmp_364: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_365: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_364 = (names).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_365 = (names).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Vec<libc::c_char> {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Vec<libc::c_char>;
                let __b = __at(__y) as *const Vec<libc::c_char>;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        let mut __begin1: RandomAccessIterator<Vec<libc::c_char>> = (names).begin();
        let mut __end1: RandomAccessIterator<Vec<libc::c_char>> = (names).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let n: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*n)));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(root, std_filesystem_path, |root| {
        temporary!(__tmp_367: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_366: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_370: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_369: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_368: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_366, {
                temporary!(__tmp_367, temp_directory_path_203(&raw mut __tmp_367,));
                canonical_170(&raw mut __tmp_366, LvalueRef::bind(&mut __tmp_367))
            });
            temporary!(
                __tmp_368,
                std_filesystem_path::constructor_4(
                    &raw mut __tmp_368,
                    RvalueRef::bind(temporary!(
                        __tmp_369 = {
                            let mut __s = ::std::slice::from_raw_parts(
                                c"cpp2rust_filesystem_".as_ptr(),
                                libc::strlen(c"cpp2rust_filesystem_".as_ptr()),
                            )
                            .to_vec();
                            __s.extend_from_slice(
                                &(*temporary!(
                                    __tmp_370 = i32::format_into(
                                        libc::getpid(),
                                        &mut std::fmt::NumBuffer::new()
                                    )
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                                )),
                            );
                            __s
                        }
                    )),
                    std_filesystem_path_format_auto_format
                )
            );
            operator_div_108(
                root,
                LvalueRef::bind(&mut __tmp_366),
                LvalueRef::bind(&mut __tmp_368),
            )
        }
    });
    remove_all_216(LvalueRef::bind(&root));
    {
        temporary!(__tmp_378: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_377: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_380: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_379: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_382: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_381: std_filesystem_path = ZeroInitialization::zero_init());
        {
            match (match (match (match (match ({
                let mut __tmp_376 = { exists_147(LvalueRef::bind(&root)) };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_376);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_375,) => {
                    (*__tmp_375).put({
                        temporary!(__tmp_377, {
                            let _a: *const std_filesystem_path = &root;
                            temporary!(
                                __tmp_378,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_378,
                                    c"a/b/c".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            operator_div_108(
                                &raw mut __tmp_377,
                                LvalueRef::bind(_a),
                                LvalueRef::bind(&mut __tmp_378),
                            )
                        });
                        create_directories_191(LvalueRef::bind(&mut __tmp_377))
                    });
                    &raw mut (*__tmp_375)
                }
            } as *mut Stream,)
            {
                (__tmp_374,) => {
                    (*__tmp_374).put({
                        temporary!(__tmp_379, {
                            let _a: *const std_filesystem_path = &root;
                            temporary!(
                                __tmp_380,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_380,
                                    c"a/b/c/".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            operator_div_108(
                                &raw mut __tmp_379,
                                LvalueRef::bind(_a),
                                LvalueRef::bind(&mut __tmp_380),
                            )
                        });
                        create_directories_191(LvalueRef::bind(&mut __tmp_379))
                    });
                    &raw mut (*__tmp_374)
                }
            } as *mut Stream,)
            {
                (__tmp_373,) => {
                    (*__tmp_373).put({
                        temporary!(__tmp_381, {
                            let _a: *const std_filesystem_path = &root;
                            temporary!(
                                __tmp_382,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_382,
                                    c"a".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            operator_div_108(
                                &raw mut __tmp_381,
                                LvalueRef::bind(_a),
                                LvalueRef::bind(&mut __tmp_382),
                            )
                        });
                        create_directory_188(LvalueRef::bind(&mut __tmp_381))
                    });
                    &raw mut (*__tmp_373)
                }
            } as *mut Stream,)
            {
                (__tmp_372,) => {
                    (*__tmp_372).put(exists_147(LvalueRef::bind(&root)));
                    &raw mut (*__tmp_372)
                }
            } as *mut Stream,)
            {
                (__tmp_371,) => {
                    (*__tmp_371).put(is_directory_150(LvalueRef::bind(&root)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    current_path_166(LvalueRef::bind(&root));
    {
        temporary!(__tmp_385: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_388: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_387: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_386: std_filesystem_path = ZeroInitialization::zero_init());
        match ((({
            let _os: *mut Stream = &mut (*match ({
                {
                    temporary!(__tmp_385, current_path_164(&raw mut __tmp_385,));
                    operator_eq_109(LvalueRef::bind(&mut __tmp_385), LvalueRef::bind(&root))
                }
            },)
            {
                (mut __tmp_384,) => {
                    (*libcc2rs::cout_unsafe()).put(__tmp_384);
                    &mut (*libcc2rs::cout_unsafe())
                }
            });
            temporary!(
                __tmp_386,
                std_filesystem_path::lexically_relative(
                    LvalueRef::bind(
                        &(*(temporary!(__tmp_387, {
                            temporary!(
                                __tmp_388,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_388,
                                    c"x".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            absolute_168(&raw mut __tmp_387, LvalueRef::bind(&mut __tmp_388))
                        })))
                    ),
                    &raw mut __tmp_386,
                    LvalueRef::bind(&root),
                )
            );
            operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_386))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_383,) => {
                (*__tmp_383).put('\n' as libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_389: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_390: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_389,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_389,
                    c"f.txt".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_390 = std::slice::from_raw_parts(
                    c"hello world".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"hello world".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            write_224(
                LvalueRef::bind(&mut __tmp_389),
                LvalueRef::bind(&mut __tmp_390),
            )
        }
    };
    {
        temporary!(__tmp_391: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_392: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_391,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_391,
                    c"a/g.txt".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_392 = std::slice::from_raw_parts(
                    c"gee".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"gee".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            write_224(
                LvalueRef::bind(&mut __tmp_391),
                LvalueRef::bind(&mut __tmp_392),
            )
        }
    };
    {
        temporary!(__tmp_393: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_394: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_393,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_393,
                    c"a/b/h".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_394 = std::slice::from_raw_parts(
                    c"".as_ptr(),
                    (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            write_224(
                LvalueRef::bind(&mut __tmp_393),
                LvalueRef::bind(&mut __tmp_394),
            )
        }
    };
    {
        temporary!(__tmp_395: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_395,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_395,
                    c"a/skipme".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            create_directory_188(LvalueRef::bind(&mut __tmp_395))
        }
    };
    {
        temporary!(__tmp_396: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_397: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_396,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_396,
                    c"a/skipme/z".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_397 = std::slice::from_raw_parts(
                    c"zz".as_ptr(),
                    (0..).take_while(|&i| *(c"zz".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            write_224(
                LvalueRef::bind(&mut __tmp_396),
                LvalueRef::bind(&mut __tmp_397),
            )
        }
    };
    {
        temporary!(__tmp_398: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_399: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_398,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_398,
                    c"f.txt".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_399,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_399,
                    c"link".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            create_symlink_180(
                LvalueRef::bind(&mut __tmp_398),
                LvalueRef::bind(&mut __tmp_399),
            )
        }
    };
    {
        temporary!(__tmp_400: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_401: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_400,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_400,
                    c"a/b".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_401,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_401,
                    c"dlink".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            create_directory_symlink_181(
                LvalueRef::bind(&mut __tmp_400),
                LvalueRef::bind(&mut __tmp_401),
            )
        }
    };
    {
        temporary!(__tmp_402: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_403: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_402,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_402,
                    c"f.txt".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_403,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_403,
                    c"hard".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            create_hard_link_183(
                LvalueRef::bind(&mut __tmp_402),
                LvalueRef::bind(&mut __tmp_403),
            )
        }
    };
    {
        temporary!(__tmp_404: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_405: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_404,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_404,
                    c"nowhere".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_405,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_405,
                    c"dangling".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            create_symlink_180(
                LvalueRef::bind(&mut __tmp_404),
                LvalueRef::bind(&mut __tmp_405),
            )
        }
    };
    list_263(
        LvalueRef::bind(&root),
        std_filesystem_directory_options_none,
    );
    list_263(
        LvalueRef::bind(&root),
        std_filesystem_directory_options_follow_directory_symlink,
    );
    let mut n: i32 = 0;
    {
        temporary!(__tmp_406: std_filesystem_directory_iterator = ZeroInitialization::zero_init());
        let __range1: *mut std_filesystem_directory_iterator = {
            temporary!(__tmp_407: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(
                __tmp_406,
                std_filesystem_directory_iterator::constructor_2(
                    &raw mut __tmp_406,
                    LvalueRef::bind(temporary!(
                        __tmp_407,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_407,
                            c".".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    ))
                )
            )
        };
        object!(__begin1, std_filesystem_directory_iterator, |__begin1| {
            temporary!(__tmp_408: std_filesystem_directory_iterator = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_408,
                    std_filesystem_directory_iterator::constructor_7(
                        &raw mut __tmp_408,
                        LvalueRef::bind(__range1)
                    )
                );
                begin_208(__begin1, ParameterObject::bind(&mut __tmp_408))
            }
        });
        object!(__end1, std_filesystem_directory_iterator, |__end1| {
            temporary!(__tmp_409: std_filesystem_directory_iterator = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_409,
                    std_filesystem_directory_iterator::constructor_7(
                        &raw mut __tmp_409,
                        LvalueRef::bind(__range1)
                    )
                );
                end_209(__end1, ParameterObject::bind(&mut __tmp_409))
            }
        });
        'loop_: while {
            let _a: *const std_filesystem_directory_iterator = &__begin1;
            operator_ne_207(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let e: *const std_filesystem_directory_entry =
                    &(*((std_filesystem_directory_iterator::operator_deref(LvalueRef::bind(
                        &raw const __begin1,
                    )))
                    .as_ptr() as *const std_filesystem_directory_entry));
                n.postfix_inc();
                if {
                    temporary!(__tmp_410: std_filesystem_path = ZeroInitialization::zero_init());
                    temporary!(__tmp_411: std_filesystem_path = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_410,
                            std_filesystem_path::filename(
                                LvalueRef::bind(
                                    &raw const (*((std_filesystem_directory_entry::path(
                                        LvalueRef::bind(&raw const (*e)),
                                    ))
                                    .as_ptr()
                                        as *const std_filesystem_path))
                                ),
                                &raw mut __tmp_410,
                            )
                        );
                        temporary!(
                            __tmp_411,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_411,
                                c"f.txt".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        operator_eq_109(
                            LvalueRef::bind(&mut __tmp_410),
                            LvalueRef::bind(&mut __tmp_411),
                        )
                    }
                } {
                    {
                        temporary!(__tmp_414: std_filesystem_path = ZeroInitialization::zero_init());
                        match (match ((({
                            let _os: *mut Stream = &mut (*(({
                                let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                                operator_shl_204(LvalueRef::bind(_os), LvalueRef::bind(e))
                            })
                            .as_ptr()
                                as *mut Stream));
                            temporary!(
                                __tmp_414,
                                std_filesystem_path::stem(
                                    LvalueRef::bind(
                                        &raw const (*((std_filesystem_directory_entry::path(
                                            LvalueRef::bind(&raw const (*e)),
                                        ))
                                        .as_ptr()
                                            as *const std_filesystem_path))
                                    ),
                                    &raw mut __tmp_414,
                                )
                            );
                            operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_414))
                        })
                        .as_ptr() as *mut Stream)
                            as *mut Stream,)
                        {
                            (__tmp_413,) => {
                                (*__tmp_413).put(std_filesystem_directory_entry::exists_17(
                                    LvalueRef::bind(&raw const (*e)),
                                ));
                                &raw mut (*__tmp_413)
                            }
                        } as *mut Stream,)
                        {
                            (__tmp_412,) => {
                                (*__tmp_412).put('\n' as libc::c_char);
                            }
                        }
                    };
                }
            }
            std_filesystem_directory_iterator::operator_inc_8(LvalueRef::bind(&raw mut __begin1));
        }
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put(n);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        temporary!(__tmp_426: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_427: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_428: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_429: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_430: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_431: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_432: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_433: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_434: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_435: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_436: std_filesystem_path = ZeroInitialization::zero_init());
        {
            match (
                match (match (match (match (match (match (match (match (match ({
                    let mut __tmp_425 = {
                        {
                            temporary!(
                                __tmp_426,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_426,
                                    c"f.txt".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            file_size_156(LvalueRef::bind(&mut __tmp_426))
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(__tmp_425);
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                }
                    as *mut Stream,)
                {
                    (__tmp_424,) => {
                        (*__tmp_424).put({
                            temporary!(
                                __tmp_427,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_427,
                                    c"f.txt".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            hard_link_count_158(LvalueRef::bind(&mut __tmp_427))
                        });
                        &raw mut (*__tmp_424)
                    }
                }
                    as *mut Stream,)
                {
                    (__tmp_423,) => {
                        (*__tmp_423).put({
                            temporary!(
                                __tmp_428,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_428,
                                    c"link".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            is_symlink_154(LvalueRef::bind(&mut __tmp_428))
                        });
                        &raw mut (*__tmp_423)
                    }
                } as *mut Stream,)
                {
                    (__tmp_422,) => {
                        (*__tmp_422).put({
                            temporary!(
                                __tmp_429,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_429,
                                    c"link".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            is_regular_file_153(LvalueRef::bind(&mut __tmp_429))
                        });
                        &raw mut (*__tmp_422)
                    }
                } as *mut Stream,)
                {
                    (__tmp_421,) => {
                        (*__tmp_421).put({
                            temporary!(
                                __tmp_430,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_430,
                                    c"dangling".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            is_symlink_154(LvalueRef::bind(&mut __tmp_430))
                        });
                        &raw mut (*__tmp_421)
                    }
                } as *mut Stream,)
                {
                    (__tmp_420,) => {
                        (*__tmp_420).put({
                            temporary!(
                                __tmp_431,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_431,
                                    c"dangling".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            exists_147(LvalueRef::bind(&mut __tmp_431))
                        });
                        &raw mut (*__tmp_420)
                    }
                } as *mut Stream,)
                {
                    (__tmp_419,) => {
                        (*__tmp_419).put({
                            temporary!(
                                __tmp_432,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_432,
                                    c"a/b/h".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            is_empty_214(LvalueRef::bind(&mut __tmp_432))
                        });
                        &raw mut (*__tmp_419)
                    }
                } as *mut Stream,)
                {
                    (__tmp_418,) => {
                        (*__tmp_418).put({
                            temporary!(
                                __tmp_433,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_433,
                                    c"a/b/c".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            is_empty_214(LvalueRef::bind(&mut __tmp_433))
                        });
                        &raw mut (*__tmp_418)
                    }
                } as *mut Stream,)
                {
                    (__tmp_417,) => {
                        (*__tmp_417).put({
                            temporary!(
                                __tmp_434,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_434,
                                    c"a".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            is_empty_214(LvalueRef::bind(&mut __tmp_434))
                        });
                        &raw mut (*__tmp_417)
                    }
                } as *mut Stream,)
                {
                    (__tmp_416,) => {
                        (*__tmp_416).put({
                            temporary!(
                                __tmp_435,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_435,
                                    c"/dev/null".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            is_other_152(LvalueRef::bind(&mut __tmp_435))
                        });
                        &raw mut (*__tmp_416)
                    }
                } as *mut Stream,
            ) {
                (__tmp_415,) => {
                    (*__tmp_415).put({
                        temporary!(
                            __tmp_436,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_436,
                                c"/dev/null".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        is_character_file_149(LvalueRef::bind(&mut __tmp_436))
                    });
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_441: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_440: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_444: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_443: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_442: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_447: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_446: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_445: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_449: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_450: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_448: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_452: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_453: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_451: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_454: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_455: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_456: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_457: std_filesystem_path = ZeroInitialization::zero_init());
        match (match (match ((({
            let _os: *mut Stream = &mut (*(({
                let _os: *mut Stream = &mut (*(({
                    let _os: *mut Stream = &mut (*(({
                        let _os: *mut Stream = &mut (*(({
                            let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                            temporary!(__tmp_440, {
                                temporary!(
                                    __tmp_441,
                                    std_filesystem_path::constructor_7(
                                        &raw mut __tmp_441,
                                        c"link".as_ptr(),
                                        std_filesystem_path_format_auto_format
                                    )
                                );
                                read_symlink_178(
                                    &raw mut __tmp_440,
                                    LvalueRef::bind(&mut __tmp_441),
                                )
                            });
                            operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_440))
                        })
                        .as_ptr()
                            as *mut Stream));
                        temporary!(
                            __tmp_442,
                            std_filesystem_path::lexically_relative(
                                LvalueRef::bind(
                                    &(*(temporary!(__tmp_443, {
                                        temporary!(
                                            __tmp_444,
                                            std_filesystem_path::constructor_7(
                                                &raw mut __tmp_444,
                                                c"a/../link".as_ptr(),
                                                std_filesystem_path_format_auto_format
                                            )
                                        );
                                        canonical_170(
                                            &raw mut __tmp_443,
                                            LvalueRef::bind(&mut __tmp_444),
                                        )
                                    })))
                                ),
                                &raw mut __tmp_442,
                                LvalueRef::bind(&root),
                            )
                        );
                        operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_442))
                    })
                    .as_ptr() as *mut Stream));
                    temporary!(
                        __tmp_445,
                        std_filesystem_path::lexically_relative(
                            LvalueRef::bind(
                                &(*(temporary!(__tmp_446, {
                                    temporary!(
                                        __tmp_447,
                                        std_filesystem_path::constructor_7(
                                            &raw mut __tmp_447,
                                            c"a/zz/../y/q".as_ptr(),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    weakly_canonical_172(
                                        &raw mut __tmp_446,
                                        LvalueRef::bind(&mut __tmp_447),
                                    )
                                })))
                            ),
                            &raw mut __tmp_445,
                            LvalueRef::bind(&root),
                        )
                    );
                    operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_445))
                })
                .as_ptr() as *mut Stream));
                temporary!(__tmp_448, {
                    temporary!(
                        __tmp_449,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_449,
                            c"a/b".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_450,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_450,
                            c"a/skipme".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    relative_173(
                        &raw mut __tmp_448,
                        LvalueRef::bind(&mut __tmp_449),
                        LvalueRef::bind(&mut __tmp_450),
                    )
                });
                operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_448))
            })
            .as_ptr() as *mut Stream));
            temporary!(__tmp_451, {
                temporary!(
                    __tmp_452,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_452,
                        c"f.txt".as_ptr(),
                        std_filesystem_path_format_auto_format
                    )
                );
                temporary!(__tmp_453, current_path_164(&raw mut __tmp_453,));
                proximate_174(
                    &raw mut __tmp_451,
                    LvalueRef::bind(&mut __tmp_452),
                    LvalueRef::bind(&mut __tmp_453),
                )
            });
            operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_451))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_439,) => {
                (*__tmp_439).put({
                    temporary!(
                        __tmp_454,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_454,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_455,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_455,
                            c"hard".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    equivalent_176(
                        LvalueRef::bind(&mut __tmp_454),
                        LvalueRef::bind(&mut __tmp_455),
                    )
                });
                &raw mut (*__tmp_439)
            }
        } as *mut Stream,)
        {
            (__tmp_438,) => {
                (*__tmp_438).put({
                    temporary!(
                        __tmp_456,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_456,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_457,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_457,
                            c"a/g.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    equivalent_176(
                        LvalueRef::bind(&mut __tmp_456),
                        LvalueRef::bind(&mut __tmp_457),
                    )
                });
                &raw mut (*__tmp_438)
            }
        } as *mut Stream,)
        {
            (__tmp_437,) => {
                (*__tmp_437).put('\n' as libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_463: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_464: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_466: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_465: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_467: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_468: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_469: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_470: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_472: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_471: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match (match (match (match ({
                let mut __tmp_462 = {
                    {
                        temporary!(
                            __tmp_463,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_463,
                                c"f.txt".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_464,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_464,
                                c"copy".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_file_220(
                            LvalueRef::bind(&mut __tmp_463),
                            LvalueRef::bind(&mut __tmp_464),
                            std_filesystem_copy_options_none,
                        )
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_462);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_461,) => {
                    (*__tmp_461).put_str(&string_bytes(
                        &(*temporary!(__tmp_465, {
                            temporary!(
                                __tmp_466,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_466,
                                    c"copy".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            read_226(&raw mut __tmp_465, LvalueRef::bind(&mut __tmp_466))
                        })),
                    ));
                    &raw mut (*__tmp_461)
                }
            } as *mut Stream,)
            {
                (__tmp_460,) => {
                    (*__tmp_460).put({
                        temporary!(
                            __tmp_467,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_467,
                                c"a/g.txt".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_468,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_468,
                                c"copy".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_file_220(
                            LvalueRef::bind(&mut __tmp_467),
                            LvalueRef::bind(&mut __tmp_468),
                            std_filesystem_copy_options_skip_existing,
                        )
                    });
                    &raw mut (*__tmp_460)
                }
            } as *mut Stream,)
            {
                (__tmp_459,) => {
                    (*__tmp_459).put({
                        temporary!(
                            __tmp_469,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_469,
                                c"a/g.txt".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_470,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_470,
                                c"copy".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_file_220(
                            LvalueRef::bind(&mut __tmp_469),
                            LvalueRef::bind(&mut __tmp_470),
                            std_filesystem_copy_options_overwrite_existing,
                        )
                    });
                    &raw mut (*__tmp_459)
                }
            } as *mut Stream,)
            {
                (__tmp_458,) => {
                    (*__tmp_458).put_str(&string_bytes(
                        &(*temporary!(__tmp_471, {
                            temporary!(
                                __tmp_472,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_472,
                                    c"copy".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            read_226(&raw mut __tmp_471, LvalueRef::bind(&mut __tmp_472))
                        })),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_473: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_474: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_473,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_473,
                    c"a".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_474,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_474,
                    c"a2".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            copy_223(
                LvalueRef::bind(&mut __tmp_473),
                LvalueRef::bind(&mut __tmp_474),
                std_filesystem_copy_options_recursive,
            )
        }
    };
    {
        temporary!(__tmp_475: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_475,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_475,
                    c"a2".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            list_263(
                LvalueRef::bind(&mut __tmp_475),
                std_filesystem_directory_options_none,
            )
        }
    };
    {
        temporary!(__tmp_476: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_477: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_476,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_476,
                    c"a".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_477,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_477,
                    c"a3".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            copy_223(
                LvalueRef::bind(&mut __tmp_476),
                LvalueRef::bind(&mut __tmp_477),
                std_filesystem_copy_options_none,
            )
        }
    };
    {
        temporary!(__tmp_478: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_478,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_478,
                    c"a3".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            list_263(
                LvalueRef::bind(&mut __tmp_478),
                std_filesystem_directory_options_none,
            )
        }
    };
    {
        temporary!(__tmp_479: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_480: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_479,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_479,
                    c"f.txt".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_480,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_480,
                    c"a3".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            copy_223(
                LvalueRef::bind(&mut __tmp_479),
                LvalueRef::bind(&mut __tmp_480),
                std_filesystem_copy_options_none,
            )
        }
    };
    {
        temporary!(__tmp_481: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_482: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_481,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_481,
                    c"link".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_482,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_482,
                    c"link2".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            copy_223(
                LvalueRef::bind(&mut __tmp_481),
                LvalueRef::bind(&mut __tmp_482),
                std_filesystem_copy_options_copy_symlinks,
            )
        }
    };
    {
        temporary!(__tmp_486: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_485: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_488: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_487: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (match ((({
            let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            temporary!(__tmp_485, {
                temporary!(
                    __tmp_486,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_486,
                        c"link2".as_ptr(),
                        std_filesystem_path_format_auto_format
                    )
                );
                read_symlink_178(&raw mut __tmp_485, LvalueRef::bind(&mut __tmp_486))
            });
            operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_485))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_484,) => {
                (*__tmp_484).put_str(&string_bytes(
                    &(*temporary!(__tmp_487, {
                        temporary!(
                            __tmp_488,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_488,
                                c"a3/f.txt".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        read_226(&raw mut __tmp_487, LvalueRef::bind(&mut __tmp_488))
                    })),
                ));
                &raw mut (*__tmp_484)
            }
        } as *mut Stream,)
        {
            (__tmp_483,) => {
                (*__tmp_483).put('\n' as libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_489: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_490: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_489,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_489,
                    c"a".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_490,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_490,
                    c"a4".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            copy_223(
                LvalueRef::bind(&mut __tmp_489),
                LvalueRef::bind(&mut __tmp_490),
                operator_bitor_127(
                    std_filesystem_copy_options_recursive,
                    std_filesystem_copy_options_directories_only,
                ),
            )
        }
    };
    {
        temporary!(__tmp_491: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_491,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_491,
                    c"a4".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            list_263(
                LvalueRef::bind(&mut __tmp_491),
                std_filesystem_directory_options_none,
            )
        }
    };
    {
        temporary!(__tmp_492: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_493: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_492,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_492,
                    c"copy".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            temporary!(
                __tmp_493,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_493,
                    c"moved".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            rename_195(
                LvalueRef::bind(&mut __tmp_492),
                LvalueRef::bind(&mut __tmp_493),
            )
        }
    };
    {
        temporary!(__tmp_494: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_494,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_494,
                    c"moved".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            resize_file_197(LvalueRef::bind(&mut __tmp_494), 2_u64)
        }
    };
    {
        temporary!(__tmp_497: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_499: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_498: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_496 = {
                    {
                        temporary!(
                            __tmp_497,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_497,
                                c"copy".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        exists_147(LvalueRef::bind(&mut __tmp_497))
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_496);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_495,) => {
                    (*__tmp_495).put_str(&string_bytes(
                        &(*temporary!(__tmp_498, {
                            temporary!(
                                __tmp_499,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_499,
                                    c"moved".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            read_226(&raw mut __tmp_498, LvalueRef::bind(&mut __tmp_499))
                        })),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    {
        temporary!(__tmp_500: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_500,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_500,
                    c"moved".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            permissions_199(
                LvalueRef::bind(&mut __tmp_500),
                operator_bitor_121(
                    std_filesystem_perms_owner_read,
                    std_filesystem_perms_owner_write,
                ),
                std_filesystem_perm_options_replace,
            )
        }
    };
    {
        temporary!(__tmp_503: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_502: std_filesystem_file_status = ZeroInitialization::zero_init());
        match ({
            (*libcc2rs::cout_unsafe()).with_flags(Stream::OCT, Stream::BASEFIELD);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_501,) => {
                (*__tmp_501).put(std_filesystem_file_status::permissions_4(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_502 = {
                            temporary!(
                                __tmp_503,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_503,
                                    c"moved".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            status_144(LvalueRef::bind(&mut __tmp_503))
                        }
                    ))),
                )) as i32);
            }
        }
    };
    {
        temporary!(__tmp_504: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_504,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_504,
                    c"moved".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            permissions_199(
                LvalueRef::bind(&mut __tmp_504),
                std_filesystem_perms_group_all,
                std_filesystem_perm_options_add,
            )
        }
    };
    {
        temporary!(__tmp_507: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_506: std_filesystem_file_status = ZeroInitialization::zero_init());
        match ({
            (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_505,) => {
                (*__tmp_505).put(std_filesystem_file_status::permissions_4(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_506 = {
                            temporary!(
                                __tmp_507,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_507,
                                    c"moved".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            status_144(LvalueRef::bind(&mut __tmp_507))
                        }
                    ))),
                )) as i32);
            }
        }
    };
    {
        temporary!(__tmp_508: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_508,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_508,
                    c"moved".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            permissions_199(
                LvalueRef::bind(&mut __tmp_508),
                std_filesystem_perms_owner_write,
                std_filesystem_perm_options_remove,
            )
        }
    };
    {
        temporary!(__tmp_511: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_510: std_filesystem_file_status = ZeroInitialization::zero_init());
        {
            {
                match ({
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                } as *mut Stream,)
                {
                    (__tmp_509,) => {
                        (*__tmp_509).put(
                            std_filesystem_file_status::permissions_4(LvalueRef::bind(
                                &(*(temporary!(
                                    __tmp_510 = {
                                        temporary!(
                                            __tmp_511,
                                            std_filesystem_path::constructor_7(
                                                &raw mut __tmp_511,
                                                c"moved".as_ptr(),
                                                std_filesystem_path_format_auto_format
                                            )
                                        );
                                        status_144(LvalueRef::bind(&mut __tmp_511))
                                    }
                                ))),
                            )) as i32,
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).with_flags(Stream::DEC, Stream::BASEFIELD);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut t : std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = { temporary!(__tmp_512: std_filesystem_path = ZeroInitialization::zero_init());  { temporary!(__tmp_512, std_filesystem_path::constructor_7(&raw mut __tmp_512, c"moved" .as_ptr() , std_filesystem_path_format_auto_format ) ); last_write_time_160 ( LvalueRef ::bind ( & mut __tmp_512 ) , ) }   } ;
    {
        temporary!(__tmp_513: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_515: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_514: std_chrono_duration_long__std_ratio_3600__1__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_513,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_513,
                    c"moved".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            last_write_time_162(LvalueRef::bind(&mut __tmp_513), {
                let _t: *const std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = & t ;
                temporary!(
                    __tmp_514,
                    std_chrono_duration_long__std_ratio_3600__1__::constructor_3_2(
                        &raw mut __tmp_514,
                        LvalueRef::bind(temporary!(__tmp_515 = 1))
                    )
                );
                operator_sub_45(LvalueRef::bind(_t), LvalueRef::bind(&mut __tmp_514))
            })
        }
    };
    {
        temporary!(__tmp_521: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_520: std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_519: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_523: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_522: std_chrono_duration_long__std_ratio_3600__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_525: std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_524: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_527: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_526: std_chrono_duration_long__std_ratio_60__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_528: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_529: std_filesystem_path = ZeroInitialization::zero_init());
        {
            match (match ({
                let mut __tmp_518 = {
                    {
                        temporary!(
                            __tmp_519 = {
                                let _a: *const std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = & t ;
                                temporary!(
                                    __tmp_520 = {
                                        temporary!(
                                            __tmp_521,
                                            std_filesystem_path::constructor_7(
                                                &raw mut __tmp_521,
                                                c"moved".as_ptr(),
                                                std_filesystem_path_format_auto_format
                                            )
                                        );
                                        last_write_time_160(LvalueRef::bind(&mut __tmp_521))
                                    }
                                );
                                operator_sub_46(
                                    LvalueRef::bind(_a),
                                    LvalueRef::bind(&mut __tmp_520),
                                )
                            }
                        );
                        temporary!(
                            __tmp_522,
                            std_chrono_duration_long__std_ratio_3600__1__::constructor_3_2(
                                &raw mut __tmp_522,
                                LvalueRef::bind(temporary!(__tmp_523 = 1))
                            )
                        );
                        operator_eq_43(
                            LvalueRef::bind(&mut __tmp_519),
                            LvalueRef::bind(&mut __tmp_522),
                        )
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_518);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_517,) => {
                    (*__tmp_517).put(libcc2rs::is_lt({
                        temporary!(
                            __tmp_524 = {
                                temporary!(__tmp_525 = std_filesystem___file_clock::now());
                                operator_sub_46(
                                    LvalueRef::bind(&mut __tmp_525),
                                    LvalueRef::bind(&t),
                                )
                            }
                        );
                        temporary!(
                            __tmp_526,
                            std_chrono_duration_long__std_ratio_60__1__::constructor_3_2(
                                &raw mut __tmp_526,
                                LvalueRef::bind(temporary!(__tmp_527 = 5))
                            )
                        );
                        operator_cmp_44(
                            LvalueRef::bind(&mut __tmp_524),
                            LvalueRef::bind(&mut __tmp_526),
                        )
                    }));
                    &raw mut (*__tmp_517)
                }
            } as *mut Stream,)
            {
                (__tmp_516,) => {
                    (*__tmp_516).put({
                        temporary!(
                            __tmp_528,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_528,
                                c"moved".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        temporary!(
                            __tmp_529,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_529,
                                c"f.txt".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        copy_file_220(
                            LvalueRef::bind(&mut __tmp_528),
                            LvalueRef::bind(&mut __tmp_529),
                            std_filesystem_copy_options_update_existing,
                        )
                    });
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut ec: std_error_code = <std_error_code>::default();
    {
        temporary!(__tmp_540: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_541: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_542: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_543: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_544: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_545: std_error_condition = ZeroInitialization::zero_init());
        temporary!(__tmp_547: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_546: std_filesystem_file_status = ZeroInitialization::zero_init());
        {
            match (match (match (match (match (match (match (match (match ({
                let mut __tmp_539 = {
                    {
                        temporary!(
                            __tmp_540,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_540,
                                c"none".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        file_size_155(LvalueRef::bind(&mut __tmp_540), LvalueRef::bind(&mut ec))
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_539);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            }
                as *mut Stream,)
            {
                (__tmp_538,) => {
                    (*__tmp_538).put(std_error_code::value(LvalueRef::bind(&raw const ec)));
                    &raw mut (*__tmp_538)
                }
            } as *mut Stream,)
            {
                (__tmp_537,) => {
                    (*__tmp_537).put_str(&string_bytes(
                        &(*temporary!(
                            __tmp_541,
                            std_error_code::message(
                                LvalueRef::bind(&raw const ec),
                                &raw mut __tmp_541,
                            )
                        )),
                    ));
                    &raw mut (*__tmp_537)
                }
            } as *mut Stream,)
            {
                (__tmp_536,) => {
                    (*__tmp_536).put({
                        temporary!(
                            __tmp_542,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_542,
                                c"none".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        exists_148(LvalueRef::bind(&mut __tmp_542), LvalueRef::bind(&mut ec))
                    });
                    &raw mut (*__tmp_536)
                }
            } as *mut Stream,)
            {
                (__tmp_535,) => {
                    (*__tmp_535).put(std_error_code::value(LvalueRef::bind(&raw const ec)));
                    &raw mut (*__tmp_535)
                }
            } as *mut Stream,)
            {
                (__tmp_534,) => {
                    (*__tmp_534).put({
                        temporary!(
                            __tmp_543,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_543,
                                c"none".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        remove_192(LvalueRef::bind(&mut __tmp_543), LvalueRef::bind(&mut ec))
                    });
                    &raw mut (*__tmp_534)
                }
            } as *mut Stream,)
            {
                (__tmp_533,) => {
                    (*__tmp_533).put({
                        temporary!(
                            __tmp_544,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_544,
                                c"moved".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        remove_193(LvalueRef::bind(&mut __tmp_544))
                    });
                    &raw mut (*__tmp_533)
                }
            } as *mut Stream,)
            {
                (__tmp_532,) => {
                    (*__tmp_532).put({
                        let _a: *const std_error_code = &ec;
                        temporary!(
                            __tmp_545,
                            std_error_condition::constructor_3_1(
                                &raw mut __tmp_545,
                                std_errc_no_such_file_or_directory
                            )
                        );
                        operator_eq_95(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_545))
                    });
                    &raw mut (*__tmp_532)
                }
            } as *mut Stream,)
            {
                (__tmp_531,) => {
                    (*__tmp_531).put(
                        (std_filesystem_file_status::type_3(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_546 = {
                                    temporary!(
                                        __tmp_547,
                                        std_filesystem_path::constructor_7(
                                            &raw mut __tmp_547,
                                            c"none".as_ptr(),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    status_143(
                                        LvalueRef::bind(&mut __tmp_547),
                                        LvalueRef::bind(&mut ec),
                                    )
                                }
                            ))),
                        ))) == (std_filesystem_file_type_not_found),
                    );
                    &raw mut (*__tmp_531)
                }
            } as *mut Stream,)
            {
                (__tmp_530,) => {
                    (*__tmp_530).put(std_error_code::value(LvalueRef::bind(&raw const ec)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    attempt_228(
        c"size".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_548: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_548,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_548,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    file_size_156(LvalueRef::bind(&mut __tmp_548))
                }
            };
        }),
    );
    attempt_229(
        c"sizedir".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_549: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_549,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_549,
                            c"a".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    file_size_156(LvalueRef::bind(&mut __tmp_549))
                }
            };
        }),
    );
    attempt_230(
        c"copy".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_550: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_551: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_550,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_550,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_551,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_551,
                            c"hard".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    copy_file_220(
                        LvalueRef::bind(&mut __tmp_550),
                        LvalueRef::bind(&mut __tmp_551),
                        std_filesystem_copy_options_none,
                    )
                }
            };
        }),
    );
    attempt_231(
        c"copy2".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_552: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_553: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_552,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_552,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_553,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_553,
                            c"a/g.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    copy_file_220(
                        LvalueRef::bind(&mut __tmp_552),
                        LvalueRef::bind(&mut __tmp_553),
                        std_filesystem_copy_options_none,
                    )
                }
            };
        }),
    );
    attempt_232(
        c"copy3".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_554: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_555: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_554,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_554,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_555,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_555,
                            c"x".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    copy_file_220(
                        LvalueRef::bind(&mut __tmp_554),
                        LvalueRef::bind(&mut __tmp_555),
                        std_filesystem_copy_options_none,
                    )
                }
            };
        }),
    );
    attempt_233(
        c"copy4".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_556: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_557: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_556,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_556,
                            c"a".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_557,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_557,
                            c"x".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    copy_file_220(
                        LvalueRef::bind(&mut __tmp_556),
                        LvalueRef::bind(&mut __tmp_557),
                        std_filesystem_copy_options_none,
                    )
                }
            };
        }),
    );
    attempt_234(
        c"copydir".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_558: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_559: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_558,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_558,
                            c"a".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_559,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_559,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    copy_223(
                        LvalueRef::bind(&mut __tmp_558),
                        LvalueRef::bind(&mut __tmp_559),
                        std_filesystem_copy_options_none,
                    )
                }
            };
        }),
    );
    attempt_235(
        c"copysame".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_560: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_561: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_560,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_560,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_561,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_561,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    copy_223(
                        LvalueRef::bind(&mut __tmp_560),
                        LvalueRef::bind(&mut __tmp_561),
                        std_filesystem_copy_options_none,
                    )
                }
            };
        }),
    );
    attempt_236(
        c"copynone".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_562: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_563: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_562,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_562,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_563,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_563,
                            c"x".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    copy_223(
                        LvalueRef::bind(&mut __tmp_562),
                        LvalueRef::bind(&mut __tmp_563),
                        std_filesystem_copy_options_none,
                    )
                }
            };
        }),
    );
    attempt_237(
        c"copylink".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_564: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_565: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_564,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_564,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_565,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_565,
                            c"sl".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    copy_223(
                        LvalueRef::bind(&mut __tmp_564),
                        LvalueRef::bind(&mut __tmp_565),
                        std_filesystem_copy_options_create_symlinks,
                    )
                }
            };
        }),
    );
    attempt_238(
        c"copyhard".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_566: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_567: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_566,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_566,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_567,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_567,
                            c"hl".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    copy_223(
                        LvalueRef::bind(&mut __tmp_566),
                        LvalueRef::bind(&mut __tmp_567),
                        std_filesystem_copy_options_create_hard_links,
                    )
                }
            };
        }),
    );
    attempt_239(
        c"rename".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_568: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_569: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_568,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_568,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_569,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_569,
                            c"x".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    rename_195(
                        LvalueRef::bind(&mut __tmp_568),
                        LvalueRef::bind(&mut __tmp_569),
                    )
                }
            };
        }),
    );
    attempt_240(
        c"rm".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_570: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_570,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_570,
                            c"a".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    remove_193(LvalueRef::bind(&mut __tmp_570))
                }
            };
        }),
    );
    attempt_241(
        c"mkdir".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_571: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_571,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_571,
                            c"no/such".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    create_directory_188(LvalueRef::bind(&mut __tmp_571))
                }
            };
        }),
    );
    attempt_242(
        c"mkdir2".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_572: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_572,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_572,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    create_directory_188(LvalueRef::bind(&mut __tmp_572))
                }
            };
        }),
    );
    attempt_243(
        c"mkdirs".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_573: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_573,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_573,
                            c"f.txt/x".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    create_directories_191(LvalueRef::bind(&mut __tmp_573))
                }
            };
        }),
    );
    attempt_244(
        c"mkdirs2".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_574: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_574,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_574,
                            c"".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    create_directories_191(LvalueRef::bind(&mut __tmp_574))
                }
            };
        }),
    );
    attempt_245(
        c"mkdirs3".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_575: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_575,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_575,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    create_directories_191(LvalueRef::bind(&mut __tmp_575))
                }
            };
        }),
    );
    attempt_246(
        c"mkdirs4".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_576: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_576,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_576,
                            c"n1/../n2/./n3/".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    create_directories_191(LvalueRef::bind(&mut __tmp_576))
                }
            };
        }),
    );
    attempt_247(
        c"iter".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_577: std_filesystem_directory_iterator = ZeroInitialization::zero_init());
                let __range2: *mut std_filesystem_directory_iterator = {
                    temporary!(__tmp_578: std_filesystem_path = ZeroInitialization::zero_init());
                    temporary!(
                        __tmp_577,
                        std_filesystem_directory_iterator::constructor_2(
                            &raw mut __tmp_577,
                            LvalueRef::bind(temporary!(
                                __tmp_578,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_578,
                                    c"none".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            ))
                        )
                    )
                };
                object!(__begin2, std_filesystem_directory_iterator, |__begin2| {
                    temporary!(__tmp_579: std_filesystem_directory_iterator = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_579,
                            std_filesystem_directory_iterator::constructor_7(
                                &raw mut __tmp_579,
                                LvalueRef::bind(__range2)
                            )
                        );
                        begin_208(__begin2, ParameterObject::bind(&mut __tmp_579))
                    }
                });
                object!(__end2, std_filesystem_directory_iterator, |__end2| {
                    temporary!(__tmp_580: std_filesystem_directory_iterator = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_580,
                            std_filesystem_directory_iterator::constructor_7(
                                &raw mut __tmp_580,
                                LvalueRef::bind(__range2)
                            )
                        );
                        end_209(__end2, ParameterObject::bind(&mut __tmp_580))
                    }
                });
                'loop_: while {
                    let _a: *const std_filesystem_directory_iterator = &__begin2;
                    operator_ne_207(LvalueRef::bind(_a), LvalueRef::bind(&__end2))
                } {
                    'for_body: {
                        let e: *const std_filesystem_directory_entry =
                            &(*((std_filesystem_directory_iterator::operator_deref(
                                LvalueRef::bind(&raw const __begin2),
                            ))
                            .as_ptr()
                                as *const std_filesystem_directory_entry));
                    }
                    std_filesystem_directory_iterator::operator_inc_8(LvalueRef::bind(
                        &raw mut __begin2,
                    ));
                }
            }
        }),
    );
    attempt_248(
        c"riter".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            object!(i, std_filesystem_recursive_directory_iterator, |i| {
                temporary!(__tmp_581: std_filesystem_path = ZeroInitialization::zero_init());
                std_filesystem_recursive_directory_iterator::constructor_2(
                    i,
                    LvalueRef::bind(temporary!(
                        __tmp_581,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_581,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    )),
                )
            });
        }),
    );
    attempt_249(
        c"canon".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_583: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_582: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_582, {
                        temporary!(
                            __tmp_583,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_583,
                                c"none".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        canonical_170(&raw mut __tmp_582, LvalueRef::bind(&mut __tmp_583))
                    });
                }
            };
        }),
    );
    attempt_250(
        c"cd".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_584: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_584,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_584,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    current_path_166(LvalueRef::bind(&mut __tmp_584))
                }
            };
        }),
    );
    attempt_251(
        c"abs".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_586: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_585: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_585, {
                        temporary!(
                            __tmp_586,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_586,
                                c"".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        absolute_168(&raw mut __tmp_585, LvalueRef::bind(&mut __tmp_586))
                    });
                }
            };
        }),
    );
    attempt_252(
        c"readlink".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_588: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_587: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_587, {
                        temporary!(
                            __tmp_588,
                            std_filesystem_path::constructor_7(
                                &raw mut __tmp_588,
                                c"f.txt".as_ptr(),
                                std_filesystem_path_format_auto_format
                            )
                        );
                        read_symlink_178(&raw mut __tmp_587, LvalueRef::bind(&mut __tmp_588))
                    });
                }
            };
        }),
    );
    attempt_253(
        c"empty".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_589: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_589,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_589,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    is_empty_214(LvalueRef::bind(&mut __tmp_589))
                }
            };
        }),
    );
    attempt_254(
        c"equiv".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_590: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_591: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_590,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_590,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_591,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_591,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    equivalent_176(
                        LvalueRef::bind(&mut __tmp_590),
                        LvalueRef::bind(&mut __tmp_591),
                    )
                }
            };
        }),
    );
    attempt_255(
        c"equiv2".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_592: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_593: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_592,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_592,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_593,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_593,
                            c"none2".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    equivalent_176(
                        LvalueRef::bind(&mut __tmp_592),
                        LvalueRef::bind(&mut __tmp_593),
                    )
                }
            };
        }),
    );
    attempt_256(
        c"perm".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_594: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_594,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_594,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    permissions_199(
                        LvalueRef::bind(&mut __tmp_594),
                        std_filesystem_perms_all,
                        std_filesystem_perm_options_replace,
                    )
                }
            };
        }),
    );
    attempt_257(
        c"resize".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_595: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_595,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_595,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    resize_file_197(LvalueRef::bind(&mut __tmp_595), 3_u64)
                }
            };
        }),
    );
    attempt_258(
        c"time".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_596: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_596,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_596,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    last_write_time_160(LvalueRef::bind(&mut __tmp_596))
                }
            };
        }),
    );
    attempt_259(
        c"sym".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_597: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_598: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_597,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_597,
                            c"x".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_598,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_598,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    create_symlink_180(
                        LvalueRef::bind(&mut __tmp_597),
                        LvalueRef::bind(&mut __tmp_598),
                    )
                }
            };
        }),
    );
    attempt_260(
        c"links".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_599: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_599,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_599,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    hard_link_count_158(LvalueRef::bind(&mut __tmp_599))
                }
            };
        }),
    );
    attempt_261(
        c"space".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_600: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_600,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_600,
                            c"none".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    space_201(LvalueRef::bind(&mut __tmp_600))
                }
            };
        }),
    );
    attempt_262(
        c"copysym".as_ptr(),
        FnPtr::<fn()>::new(|| unsafe {
            {
                temporary!(__tmp_601: std_filesystem_path = ZeroInitialization::zero_init());
                temporary!(__tmp_602: std_filesystem_path = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_601,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_601,
                            c"f.txt".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    temporary!(
                        __tmp_602,
                        std_filesystem_path::constructor_7(
                            &raw mut __tmp_602,
                            c"q".as_ptr(),
                            std_filesystem_path_format_auto_format
                        )
                    );
                    copy_symlink_185(
                        LvalueRef::bind(&mut __tmp_601),
                        LvalueRef::bind(&mut __tmp_602),
                    )
                }
            };
        }),
    );
    let mut sp: std_filesystem_space_info = {
        temporary!(__tmp_603: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_603,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_603,
                    c"/".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            space_201(LvalueRef::bind(&mut __tmp_603))
        }
    };
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put((sp.capacity) >= (sp.free));
            };
            {
                (*libcc2rs::cout_unsafe()).put((sp.capacity) > (0_u64));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(e, std_filesystem_directory_entry, |e| {
        temporary!(__tmp_604: std_filesystem_path = ZeroInitialization::zero_init());
        std_filesystem_directory_entry::constructor_4(
            e,
            LvalueRef::bind(temporary!(
                __tmp_604,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_604,
                    c"f.txt".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            )),
        )
    });
    {
        temporary!(__tmp_608: std_filesystem_file_status = ZeroInitialization::zero_init());
        match ((({
            let _os: *mut Stream = &mut (*match ({
                let mut __tmp_607 = {
                    std_filesystem_directory_entry::is_regular_file_29(LvalueRef::bind(
                        &raw const e,
                    ))
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_607);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_606,) => {
                    (*__tmp_606).put(std_filesystem_directory_entry::file_size_35(
                        LvalueRef::bind(&raw const e),
                    ));
                    &mut (*__tmp_606)
                }
            });
            let _p: *const std_filesystem_path =
                (std_filesystem_directory_entry::path(LvalueRef::bind(&raw const e))).as_ptr()
                    as *const std_filesystem_path;
            operator_shl_111(LvalueRef::bind(_os), LvalueRef::bind(_p))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_605,) => {
                (*__tmp_605).put(
                    (std_filesystem_file_status::type_3(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_608 = std_filesystem_directory_entry::status_41(LvalueRef::bind(
                                &raw const e
                            ),)
                        ))),
                    ))) == (std_filesystem_file_type_regular),
                );
            }
        }
    };
    {
        temporary!(__tmp_609: std_filesystem_path = ZeroInitialization::zero_init());
        {
            let __object = &raw mut e;
            temporary!(
                __tmp_609,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_609,
                    c"a".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            std_filesystem_directory_entry::assign_9(
                LvalueRef::bind(__object),
                LvalueRef::bind(&mut __tmp_609),
            )
        }
    };
    {
        temporary!(__tmp_613: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_612: std_filesystem_directory_entry = ZeroInitialization::zero_init());
        match ({
            let mut __tmp_611 =
                { std_filesystem_directory_entry::is_directory_23(LvalueRef::bind(&raw const e)) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_611);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_610,) => {
                (*__tmp_610).put(libcc2rs::is_lt({
                    let __object = &raw const e;
                    temporary!(
                        __tmp_612,
                        std_filesystem_directory_entry::constructor_4(
                            &raw mut __tmp_612,
                            LvalueRef::bind(temporary!(
                                __tmp_613,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_613,
                                    c"link".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            ))
                        )
                    );
                    std_filesystem_directory_entry::operator_cmp(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(&mut __tmp_612),
                    )
                }));
            }
        }
    };
    {
        temporary!(__tmp_614: std_filesystem_path = ZeroInitialization::zero_init());
        {
            let __object = &raw mut e;
            temporary!(
                __tmp_614,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_614,
                    c"link".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            std_filesystem_directory_entry::replace_filename_11(
                LvalueRef::bind(__object),
                LvalueRef::bind(&mut __tmp_614),
            )
        }
    };
    {
        {
            let mut __tmp_615 =
                { std_filesystem_directory_entry::is_symlink_33(LvalueRef::bind(&raw const e)) };
            (*libcc2rs::cout_unsafe()).put(__tmp_615);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(it, std_filesystem_recursive_directory_iterator, |it| {
        temporary!(__tmp_616: std_filesystem_path = ZeroInitialization::zero_init());
        std_filesystem_recursive_directory_iterator::constructor_2(
            it,
            LvalueRef::bind(temporary!(
                __tmp_616,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_616,
                    c"a".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            )),
        )
    });
    'loop_: while {
        temporary!(__tmp_617: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_618: std_filesystem_path = ZeroInitialization::zero_init());
        (!({
            temporary!(__tmp_617, std_filesystem_path::filename ( LvalueRef::bind(&raw const ( * ((std_filesystem_directory_entry::path ( LvalueRef::bind(&raw const ( * std_filesystem_recursive_directory_iterator :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ) , ) ).as_ptr() as *const std_filesystem_path ) ) ) , &raw mut __tmp_617 , ) );
            temporary!(
                __tmp_618,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_618,
                    c"z".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            operator_eq_109(
                LvalueRef::bind(&mut __tmp_617),
                LvalueRef::bind(&mut __tmp_618),
            )
        })) && ((std_filesystem_recursive_directory_iterator::depth(LvalueRef::bind(
            &raw const it,
        ))) == (0))
    } {
        std_filesystem_recursive_directory_iterator::operator_inc_12(LvalueRef::bind(&raw mut it));
    }
    std_filesystem_recursive_directory_iterator::pop_16(LvalueRef::bind(&raw mut it));
    {
        temporary!(__tmp_620: std_filesystem_recursive_directory_iterator = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_619 = {
                    ({
                        let _a: *const std_filesystem_recursive_directory_iterator = &it;
                        temporary!(
                            __tmp_620 = <std_filesystem_recursive_directory_iterator>::default()
                        );
                        operator_eq_211(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_620))
                    }) || ((std_filesystem_recursive_directory_iterator::depth(LvalueRef::bind(
                        &raw const it,
                    ))) == (0))
                };
                (*libcc2rs::cout_unsafe()).put(__tmp_619);
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut f: Stream = Stream::closed();
    let _dtor_f = DestroyGuard::new(&raw mut f);
    {
        temporary!(__tmp_622: std_filesystem_path = ZeroInitialization::zero_init());
        temporary!(__tmp_621: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_621, {
                let _a: *const std_filesystem_path = &root;
                temporary!(
                    __tmp_622,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_622,
                        c"f.txt".as_ptr(),
                        std_filesystem_path_format_auto_format
                    )
                );
                operator_div_108(
                    &raw mut __tmp_621,
                    LvalueRef::bind(_a),
                    LvalueRef::bind(&mut __tmp_622),
                )
            });
            basic_fstream_open_264(
                LvalueRef::bind(&mut f),
                LvalueRef::bind(&mut __tmp_621),
                Stream::IN,
            )
        }
    };
    let mut w: Vec<libc::c_char> = vec![0];
    let _dtor_w = DestroyGuard::new(&raw mut w);
    {
        (f).extract_string(&mut w);
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&w));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    (f).close();
    {
        temporary!(__tmp_623: std_filesystem_path = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_623,
                std_filesystem_path::constructor_7(
                    &raw mut __tmp_623,
                    c"/".as_ptr(),
                    std_filesystem_path_format_auto_format
                )
            );
            current_path_166(LvalueRef::bind(&mut __tmp_623))
        }
    };
    {
        match (match ({
            let mut __tmp_626 = { remove_all_216(LvalueRef::bind(&root)) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_626);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_625,) => {
                (*__tmp_625).put(remove_all_216(LvalueRef::bind(&root)));
                &raw mut (*__tmp_625)
            }
        } as *mut Stream,)
        {
            (__tmp_624,) => {
                (*__tmp_624).put(exists_147(LvalueRef::bind(&root)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn throwing___throw_length_error_76(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_out_of_range_51(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_265() {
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
pub unsafe fn throwing___throw_bad_array_new_length_266() {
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
pub unsafe fn checked_array_size_75(mut n: usize) -> usize {
    if (n) > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize)
    {
        throwing___throw_bad_array_new_length_266();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64)) >> (47)) != (0_u64) {
        throwing___throw_bad_alloc_265();
    }
    return n;
}
pub unsafe fn checked_array_size_80(mut n: usize) -> usize {
    if (n) > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<u16>() as u64) as usize)
    {
        throwing___throw_bad_array_new_length_266();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<u16>() as u64)) >> (47)) != (0_u64) {
        throwing___throw_bad_alloc_265();
    }
    return n;
}
pub unsafe fn checked_array_size_84(mut n: usize) -> usize {
    if (n) > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<u32>() as u64) as usize)
    {
        throwing___throw_bad_array_new_length_266();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<u32>() as u64)) >> (47)) != (0_u64) {
        throwing___throw_bad_alloc_265();
    }
    return n;
}
pub unsafe fn checked_array_size_88(mut n: usize) -> usize {
    if (n) > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<u8>() as u64) as usize)
    {
        throwing___throw_bad_array_new_length_266();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<u8>() as u64)) >> (47)) != (0_u64) {
        throwing___throw_bad_alloc_265();
    }
    return n;
}
pub unsafe fn basic_ifstream_construct_227(
    __return: *mut Stream,
    path: LvalueRef<Const<std_filesystem_path>>,
    mut mode: i32,
) {
    let path = path.as_ptr() as *const std_filesystem_path;
    __return.write(Stream::from_file(
        ::std::ffi::CStr::from_ptr(std_filesystem_path::c_str(LvalueRef::bind(
            &raw const (*path),
        )))
        .to_bytes(),
        (mode) | Stream::IN,
    ));
    return;
}
pub unsafe fn basic_ofstream_construct_225(
    __return: *mut Stream,
    path: LvalueRef<Const<std_filesystem_path>>,
    mut mode: i32,
) {
    let path = path.as_ptr() as *const std_filesystem_path;
    __return.write(Stream::from_file(
        ::std::ffi::CStr::from_ptr(std_filesystem_path::c_str(LvalueRef::bind(
            &raw const (*path),
        )))
        .to_bytes(),
        (mode) | Stream::OUT,
    ));
    return;
}
pub unsafe fn basic_fstream_open_264(
    stream: LvalueRef<Stream>,
    path: LvalueRef<Const<std_filesystem_path>>,
    mut mode: i32,
) {
    let stream = stream.as_ptr() as *mut Stream;
    let path = path.as_ptr() as *const std_filesystem_path;
    {
        let mut __tmp_627 = { std_filesystem_path::c_str(LvalueRef::bind(&raw const (*path))) };
        (*stream).open(::std::ffi::CStr::from_ptr(__tmp_627).to_bytes(), mode)
    };
}
pub unsafe fn basic_string_construct_113(
    __return: *mut Vec<libc::c_char>,
    mut first: *const u8,
    mut last: *const u8,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while (first) != (last) {
        'for_body: {
            {
                let mut __tmp_628 = { (*first) as libc::c_char };
                (string).pop();
                (string).push(__tmp_628);
                (string).push(0)
            };
        }
        first.prefix_inc();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_swap_116(
    self_: LvalueRef<Vec<libc::c_char>>,
    other: LvalueRef<Vec<libc::c_char>>,
) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *mut Vec<libc::c_char>;
    swap((self_).bind_lvalue(), (other).bind_lvalue());
}
pub unsafe fn basic_string_construct_112(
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
pub unsafe fn basic_string_operator_PlusEqual_114(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    return LvalueRef::bind({
        let mut __tmp_629 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_630 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts(__tmp_629, __tmp_630).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn char_traits_eq_53(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_eq_58(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.as_ptr() as *const u16;
    let b = b.as_ptr() as *const u16;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_eq_61(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.as_ptr() as *const u32;
    let b = b.as_ptr() as *const u32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_74(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_lt_52(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    {
        return (((*a) as u8) as i32) < (((*b) as u8) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_lt_55(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    {
        return (*a) < (*b);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_lt_57(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.as_ptr() as *const u16;
    let b = b.as_ptr() as *const u16;
    {
        return ((*a) as i32) < ((*b) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_lt_60(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.as_ptr() as *const u32;
    let b = b.as_ptr() as *const u32;
    {
        return (*a) < (*b);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_lt_63(a: LvalueRef<Const<u8>>, b: LvalueRef<Const<u8>>) -> bool {
    let a = a.as_ptr() as *const u8;
    let b = b.as_ptr() as *const u8;
    {
        return ((*a) as i32) < ((*b) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn check_position_267(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut name: *const libc::c_char,
) {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    if (pos) > ((*self_).len() - 1) {
        {
            temporary!(__tmp_632: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_633: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_631: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_51(
                (*temporary!(
                    __tmp_631 = {
                        let mut __tmp2 = {
                            let mut __s = {
                                let mut __tmp2 = {
                                    let mut __s = {
                                        let mut __tmp2 = {
                                            let mut __tmp2 = std::slice::from_raw_parts(
                                                c"basic_string::".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| {
                                                        *(c"basic_string::".as_ptr()).add(i) != 0
                                                    })
                                                    .count()
                                                    + 1,
                                            )
                                            .to_vec();
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                name,
                                                (0..).position(|i| *(name).add(i) == 0).unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            c": __pos (which is ".as_ptr(),
                                            (0..)
                                                .position(|i| {
                                                    *(c": __pos (which is ".as_ptr()).add(i) == 0
                                                })
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    };
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_632 = u64::format_into(
                                                pos as u64,
                                                &mut std::fmt::NumBuffer::new()
                                            )
                                            .bytes()
                                            .map(|__b| __b as libc::c_char)
                                            .chain([0])
                                            .collect::<Vec<_>>()
                                        ))
                                        .chars(),
                                    );
                                    __s
                                };
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    c") > this->size() (which is ".as_ptr(),
                                    (0..)
                                        .position(|i| {
                                            *(c") > this->size() (which is ".as_ptr()).add(i) == 0
                                        })
                                        .unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            };
                            __s.append_chars(
                                (*temporary!(
                                    __tmp_633 = u64::format_into(
                                        ((*self_).len() - 1) as u64,
                                        &mut std::fmt::NumBuffer::new()
                                    )
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                                ))
                                .chars(),
                            );
                            __s
                        };
                        __tmp2.pop();
                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                            c")".as_ptr(),
                            (0..).position(|i| *(c")".as_ptr()).add(i) == 0).unwrap(),
                        ));
                        __tmp2.push(0);
                        __tmp2
                    }
                ))
                .as_ptr(),
            )
        };
    }
}
pub unsafe fn throwing_basic_string_substr_117(
    __return: *mut Vec<libc::c_char>,
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
) {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    check_position_267(LvalueRef::bind(self_), pos, c"substr".as_ptr());
    __return.write({
        let __range = (pos)..::std::cmp::min((pos).saturating_add(n), (*self_).len() - 1);
        let mut __tmp1 = (&(*self_))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    });
    return;
}
pub unsafe fn throwing_basic_string_erase_115(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut n: usize,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    check_position_267(LvalueRef::bind(self_), pos, c"erase".as_ptr());
    return LvalueRef::bind({
        (*self_).replace_chars(pos, n, &[]);
        &raw mut (*self_)
    });
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_shared_ptr_std_filesystem___cpp2rust_directory_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_10(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_filesystem_path::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_12(
            __return,
            RvalueRef::bind(args),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std_filesystem_filesystem_error___state_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std_filesystem___cpp2rust_directory_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std_filesystem___cpp2rust_directory_stack_ {
    __empty: EmptyObject,
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_const_std_filesystem_filesystem_error___state_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_filesystem_filesystem_error___state_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_filesystem_filesystem_error___state_::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const num_1);
    std::cell::LazyCell::force(&*&raw const den_3);
    std::cell::LazyCell::force(&*&raw const num_5);
    std::cell::LazyCell::force(&*&raw const den_6);
    std::cell::LazyCell::force(&*&raw const num_7);
    std::cell::LazyCell::force(&*&raw const den_8);
    std::cell::LazyCell::force(&*&raw const num_9);
    std::cell::LazyCell::force(&*&raw const den_10);
    std::cell::LazyCell::force(&*&raw const num_11);
    std::cell::LazyCell::force(&*&raw const den_12);
    std::cell::LazyCell::force(&*&raw const num_13);
    std::cell::LazyCell::force(&*&raw const den_14);
    std::cell::LazyCell::force(&*&raw const num_15);
    std::cell::LazyCell::force(&*&raw const den_16);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_17);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_18);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_19);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_20);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_21);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_22);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_23);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_24);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_25);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_26);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_27);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_28);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_29);
    std::cell::LazyCell::force(&*&raw const is_steady_48);
    std::cell::LazyCell::force(&*&raw const is_steady_49);
    std::cell::LazyCell::force(&*&raw const npos_50);
    std::cell::LazyCell::force(&*&raw const npos_71);
    std::cell::LazyCell::force(&*&raw const npos_77);
    std::cell::LazyCell::force(&*&raw const npos_81);
    std::cell::LazyCell::force(&*&raw const npos_85);
    std::cell::LazyCell::force(&*&raw const preferred_separator_107);
}
