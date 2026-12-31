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
            if __type == ::std::any::TypeId::of::<std_exception>() {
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
            std_exception::what(LvalueRef::bind((__this.as_ptr() as *const std_exception)))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl Polymorphic for std_exception {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_exception) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = (this.as_ptr() as *mut std_exception);
        let __p = (__p as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = (_a0.as_ptr() as *const std_exception);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_exception);
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_exception);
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
            let __p = (derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_alloc,
                    __base
                ) as *const std_bad_alloc),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_alloc), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_alloc {
    unsafe fn upcast(__p: *mut std_bad_alloc) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_alloc> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_alloc {
        (derived_ptr!(__p, std_bad_alloc, __base) as *mut std_bad_alloc)
    }
}
impl Polymorphic for std_bad_alloc {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_alloc) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = (this.as_ptr() as *mut std_bad_alloc);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_alloc);
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_alloc);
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
        let _a0 = (_a0.as_ptr() as *mut std_bad_alloc);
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
            let __p = (derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return (base_ptr!(__p, __base) as *mut std_bad_alloc).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_array_new_length::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_array_new_length,
                    __base.__base
                ) as *const std_bad_array_new_length),
            ))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_array_new_length>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std_bad_array_new_length),
                __base.__base
            ) as *const std_exception),
        ))
    }
}
impl Upcast<std_bad_alloc> for std_bad_array_new_length {
    unsafe fn upcast(__p: *mut std_bad_array_new_length) -> *mut std_bad_alloc {
        (base_ptr!(__p, __base) as *mut std_bad_alloc)
    }
}
impl Downcast<std_bad_array_new_length> for std_bad_alloc {
    unsafe fn downcast(__p: *mut std_bad_alloc) -> *mut std_bad_array_new_length {
        (derived_ptr!(__p, std_bad_array_new_length, __base) as *mut std_bad_array_new_length)
    }
}
impl Upcast<std_exception> for std_bad_array_new_length {
    unsafe fn upcast(__p: *mut std_bad_array_new_length) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_bad_array_new_length> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_array_new_length {
        (derived_ptr!(__p, std_bad_array_new_length, __base.__base)
            as *mut std_bad_array_new_length)
    }
}
impl Polymorphic for std_bad_array_new_length {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_array_new_length) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_array_new_length {
    unsafe fn delete_virtual(__p: *mut std_bad_array_new_length) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = (this.as_ptr() as *mut std_bad_array_new_length);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_array_new_length);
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
        let _a0 = (_a0.as_ptr() as *const std_bad_array_new_length);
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
        let _a0 = (_a0.as_ptr() as *mut std_bad_array_new_length);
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_char_ptr_ {
    base_: *mut libc::c_char,
}
impl std_reverse_iterator_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = LvalueRef<libc::c_char>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false__ { base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false__ { type DifferenceType = isize ; type ValueType = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Pointer = *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Reference = LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true__ { base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true__ { type DifferenceType = isize ; type ValueType = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Pointer = *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Reference = LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false__ { type DifferenceType = isize ; type ValueType = (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ; type Pointer = *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ; type Reference = LvalueRef<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true__ { type DifferenceType = isize ; type ValueType = (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ; type Pointer = *const (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ; type Reference = LvalueRef<Const<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_piecewise_construct_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
pub static mut allocator_arg_0: libcc2rs::LazyStatic<std_allocator_arg_t> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_allocator_arg_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    __empty: u8,
}
impl std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn get ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) -> LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >> { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); return LvalueRef ::bind ( allocator ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____
{
    __empty: u8,
}
impl std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub unsafe fn get ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) -> LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >> { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); return LvalueRef ::bind ( allocator ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___
{
    __empty: u8,
}
impl std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub unsafe fn get ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) -> LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >> { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); return LvalueRef ::bind ( allocator ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__ {
    __empty: u8,
}
impl std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__ {
    pub unsafe fn get(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) -> LvalueRef<Const<std_pmr_polymorphic_allocator_int_>> {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        return LvalueRef::bind(allocator);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__int___
{
    __empty: u8,
}
impl std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__int___ {
    pub unsafe fn get(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    ) -> LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>> {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        return LvalueRef::bind(allocator);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_int_ {
    __empty: u8,
}
impl std___cpp2rust_using_allocator_int_ {
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_int__const_int_ref(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: LvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        let args = (args.as_ptr() as *const i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_int__int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        let args = (args.as_ptr() as *mut i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
        let args = (args.as_ptr() as *mut i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
        args: RvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
        let args = (args.as_ptr() as *const i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int___(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
        {
            return 0_i32;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        args: LvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        let args = (args.as_ptr() as *const i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int___(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    ) -> i32 {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        {
            return 0_i32;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_ref(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
        args: LvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
        let args = (args.as_ptr() as *const i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        args: RvalueRef<Const<i32>>,
    ) -> i32 {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        let args = (args.as_ptr() as *const i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        let args = (args.as_ptr() as *mut i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____int_ref(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
        args: LvalueRef<i32>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
        let args = (args.as_ptr() as *mut i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____int(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
        let args = (args.as_ptr() as *mut i32);
        {
            return (*args);
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_char_ {
    __empty: u8,
}
impl std___cpp2rust_using_allocator_char_ {
    pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_char_(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) -> libc::c_char {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        {
            return (0 as libc::c_char);
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    __empty: u8,
}
impl std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______const_char__ref_arr47arr ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args : *const [ libc::c_char ; 47] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); { { { temporary!(__tmp_0: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return, ( * args ) .as_ptr() , LvalueRef::bind(temporary!(__tmp_0, std_pmr_polymorphic_allocator_char_::constructor_4_1(&raw mut __tmp_0, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); let args = (args.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { { { temporary!(__tmp_1: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_5(__return, LvalueRef::bind(args ), LvalueRef::bind(temporary!(__tmp_1, std_pmr_polymorphic_allocator_char_::constructor_4_1(&raw mut __tmp_1, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_______ ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); { { { temporary!(__tmp_2: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(__return, LvalueRef::bind(temporary!(__tmp_2, std_pmr_polymorphic_allocator_char_::constructor_4_2(&raw mut __tmp_2, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_char__ref_arr4arr ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args : *const [ libc::c_char ; 4] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); { { { temporary!(__tmp_3: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return, ( * args ) .as_ptr() , LvalueRef::bind(temporary!(__tmp_3, std_pmr_polymorphic_allocator_char_::constructor_4_2(&raw mut __tmp_3, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_char__ref_arr6arr ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args : *const [ libc::c_char ; 6] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); { { { temporary!(__tmp_4: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return, ( * args ) .as_ptr() , LvalueRef::bind(temporary!(__tmp_4, std_pmr_polymorphic_allocator_char_::constructor_4_2(&raw mut __tmp_4, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args = (args.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { { { temporary!(__tmp_5: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_6(__return, RvalueRef::bind(args ), LvalueRef::bind(temporary!(__tmp_5, std_pmr_polymorphic_allocator_char_::constructor_4_2(&raw mut __tmp_5, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); let args = (args.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { { { temporary!(__tmp_6: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_6(__return, RvalueRef::bind(args ), LvalueRef::bind(temporary!(__tmp_6, std_pmr_polymorphic_allocator_char_::constructor_4_3(&raw mut __tmp_6, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______const_char__ref_arr35arr ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args : *const [ libc::c_char ; 35] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); { { { temporary!(__tmp_7: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(__return, ( * args ) .as_ptr() , LvalueRef::bind(temporary!(__tmp_7, std_pmr_polymorphic_allocator_char_::constructor_4_1(&raw mut __tmp_7, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); let args = (args.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { { { temporary!(__tmp_8: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_6(__return, RvalueRef::bind(args ), LvalueRef::bind(temporary!(__tmp_8, std_pmr_polymorphic_allocator_char_::constructor_4_1(&raw mut __tmp_8, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args = (args.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { { { temporary!(__tmp_9: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_5(__return, LvalueRef::bind(args ), LvalueRef::bind(temporary!(__tmp_9, std_pmr_polymorphic_allocator_char_::constructor_4_2(&raw mut __tmp_9, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); let args = (args.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { { { temporary!(__tmp_10: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_5(__return, LvalueRef::bind(args ), LvalueRef::bind(temporary!(__tmp_10, std_pmr_polymorphic_allocator_char_::constructor_4_3(&raw mut __tmp_10, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: RvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); let args = (args.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { { { temporary!(__tmp_11: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_5(__return, LvalueRef::bind(args ), LvalueRef::bind(temporary!(__tmp_11, std_pmr_polymorphic_allocator_char_::constructor_4_3(&raw mut __tmp_11, LvalueRef::bind(allocator )) ) )) } ;
return ;
;
} } panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    __empty: u8,
}
impl std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, first: RvalueRef<Const<i32 >>, second: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let first = (first.as_ptr() as *const i32 ); let second = (second.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ) ;
std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( &raw mut (*__return).1 , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( second ) , ) ;
} ;
return ;
;
} pub unsafe fn make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_ref_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( __return: *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, first: LvalueRef<Const<i32 >>, second: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let first = (first.as_ptr() as *const i32 ); let second = (second.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_ref ( LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( first ) , ) ) ;
std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( &raw mut (*__return).1 , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( second ) , ) ;
} ;
return ;
;
} pub unsafe fn make_3_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, value: LvalueRef<Const<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let value = (value.as_ptr() as *const (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ); ( { let _first: *const i32  = & (( * value ) ).0 ; let _second: *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = & (( * value ) ).1 ; std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_ref_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( __return , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( _first ) , LvalueRef ::bind ( _second ) , ) } ) ;
return ;
;
} pub unsafe fn make_5_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, value: RvalueRef<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let value = (value.as_ptr() as *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ); ( { let _first: *const i32  = & (( * value ) ).0 ; let _second: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = & mut (( * value ) ).1 ; std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( _first ) , RvalueRef ::bind ( _second ) , ) } ) ;
return ;
;
} pub unsafe fn make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( __return: *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, mut _a1 : std___cpp2rust_mapped , key: RvalueRef<i32 >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let key = (key.as_ptr() as *mut i32 ); { (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( key ) , ) ) ;
std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_______ ( &raw mut (*__return).1 , LvalueRef ::bind ( allocator ) , ) ;
} ;
return ;
;
} pub unsafe fn make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int_const_char__ref_arr4arr ( __return: *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, mut _a1 : std___cpp2rust_mapped , key: RvalueRef<i32 >, args : *const [ libc::c_char ; 4] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let key = (key.as_ptr() as *mut i32 ); { (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( key ) , ) ) ;
std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_char__ref_arr4arr ( &raw mut (*__return).1 , LvalueRef ::bind ( allocator ) , args , ) ;
} ;
return ;
;
} pub unsafe fn make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int_const_char__ref_arr6arr ( __return: *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, mut _a1 : std___cpp2rust_mapped , key: RvalueRef<i32 >, args : *const [ libc::c_char ; 6] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let key = (key.as_ptr() as *mut i32 ); { (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( key ) , ) ) ;
std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_char__ref_arr6arr ( &raw mut (*__return).1 , LvalueRef ::bind ( allocator ) , args , ) ;
} ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__
{
    __empty: u8,
}
impl std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { pub unsafe fn make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref_int_ref ( __return: *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, first: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, second: LvalueRef<i32 >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); let first = (first.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); let second = (second.as_ptr() as *mut i32 ); { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( &raw mut (*__return).0 , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( first ) , ) ;
(&raw mut (*__return).1).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____int_ref ( LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( second ) , ) ) ;
} ;
return ;
;
} pub unsafe fn make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____int ( __return: *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, first: RvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, second: RvalueRef<i32 >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); let first = (first.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); let second = (second.as_ptr() as *mut i32 ); { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( &raw mut (*__return).0 , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ;
(&raw mut (*__return).1).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( second ) , ) ) ;
} ;
return ;
;
} pub unsafe fn make_4_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____int ( __return: *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, value: LvalueRef<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); let value = (value.as_ptr() as *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ); ( { let _first: *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = & (( * value ) ).0 ; let _second: *mut i32  = & mut (( * value ) ).1 ; std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref_int_ref ( __return , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( _first ) , LvalueRef ::bind ( _second ) , ) } ) ;
return ;
;
} pub unsafe fn make_5_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____int ( __return: *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, value: RvalueRef<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); let value = (value.as_ptr() as *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ); ( { let _first: *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = & (( * value ) ).0 ; let _second: *mut i32  = & mut (( * value ) ).1 ; std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____int ( __return , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( _first ) , RvalueRef ::bind ( _second ) , ) } ) ;
return ;
;
} pub unsafe fn make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __return: *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, mut _a1 : std___cpp2rust_mapped , key: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); let key = (key.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( &raw mut (*__return).0 , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( key ) , ) ;
(&raw mut (*__return).1).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int___ ( LvalueRef ::bind ( allocator ) , ) ) ;
} ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_std_pair_const_int__int__ {
    __empty: u8,
}
impl std___cpp2rust_using_allocator_std_pair_const_int__int__ {
    pub unsafe fn make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref_const_int_ref(
        __return: *mut (i32, i32),
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        first: LvalueRef<Const<i32>>,
        second: LvalueRef<Const<i32>>,
    ) {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        let first = (first.as_ptr() as *const i32);
        let second = (second.as_ptr() as *const i32);
        {
            (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref ( LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( first ) , ) ) ;
            (&raw mut (*__return).1).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref ( LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( second ) , ) ) ;
        };
        return;
    }
    pub unsafe fn make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_int(
        __return: *mut (i32, i32),
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        first: RvalueRef<Const<i32>>,
        second: RvalueRef<i32>,
    ) {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        let first = (first.as_ptr() as *const i32);
        let second = (second.as_ptr() as *mut i32);
        {
            (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( first ) , ) ) ;
            (&raw mut (*__return).1).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( second ) , ) ) ;
        };
        return;
    }
    pub unsafe fn make_3_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_int(
        __return: *mut (i32, i32),
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        value: LvalueRef<Const<(i32, i32)>>,
    ) {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        let value = (value.as_ptr() as *const (i32, i32));
        ({
            let _first: *const i32 = &(*value).0;
            let _second: *const i32 = &(*value).1;
            std___cpp2rust_using_allocator_std_pair_const_int__int__::make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref_const_int_ref ( __return , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( _first ) , LvalueRef ::bind ( _second ) , )
        });
        return;
    }
    pub unsafe fn make_5_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_int(
        __return: *mut (i32, i32),
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        value: RvalueRef<(i32, i32)>,
    ) {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        let value = (value.as_ptr() as *mut (i32, i32));
        ({
            let _first: *const i32 = &(*value).0;
            let _second: *mut i32 = &mut (*value).1;
            std___cpp2rust_using_allocator_std_pair_const_int__int__::make_2_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_int ( __return , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( _first ) , RvalueRef ::bind ( _second ) , )
        });
        return;
    }
    pub unsafe fn make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref(
        __return: *mut (i32, i32),
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        mut _a1: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        let key = (key.as_ptr() as *const i32);
        {
            (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref ( LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( key ) , ) ) ;
            (&raw mut (*__return).1).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int___ ( LvalueRef ::bind ( allocator ) , ) ) ;
        };
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub allocator : std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , pub object : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , }
impl std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_1 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let mut released : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); if ! ( ( ( * this ) . object ).is_null() ) { ( { let _allocator: *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  = ( * this ) . object ; allocator_traits_deallocate_2 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) } ) ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub allocator : std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ , pub object : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , }
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_4_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_3 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); let mut released : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); if ! ( ( ( * this ) . object ).is_null() ) { ( { let _allocator: *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = ( * this ) . object ; allocator_traits_deallocate_4 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) } ) ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub allocator : std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ , pub object : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ , }
impl std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) { let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_4_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_5 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); let mut released : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); if ! ( ( ( * this ) . object ).is_null() ) { ( { let _allocator: *mut std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = ( * this ) . object ; allocator_traits_deallocate_6 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) } ) ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__ {
    pub allocator: std_pmr_polymorphic_allocator_int_,
    pub object: *mut i32,
}
impl std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        (&raw mut (*this).allocator).write((*other));
        (&raw mut (*this).object).write(allocator_traits_allocate_7(
            LvalueRef::bind(&mut (*this).allocator),
            1_usize,
        ));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__);
        let mut released: *mut i32 = (*this).object;
        (*this).object = std::ptr::null_mut();
        return released;
    }
}
impl Destructible for std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__);
        if !(((*this).object).is_null()) {
            ({
                let _allocator: *mut std_pmr_polymorphic_allocator_int_ = &mut (*this).allocator;
                let _pointer: *mut i32 = (*this).object;
                allocator_traits_deallocate_8(LvalueRef::bind(_allocator), _pointer, 1_usize)
            });
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__
{
    pub allocator: std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__,
    pub object: *mut std___cpp2rust_tree_node_int_,
}
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__::constructor_4_1(
            &raw mut (*this).allocator,
            LvalueRef::bind(other),
        );
        (&raw mut (*this).object).write(allocator_traits_allocate_9(
            LvalueRef::bind(&mut (*this).allocator),
            1_usize,
        ));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_tree_node_int_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__ );
        let mut released: *mut std___cpp2rust_tree_node_int_ = (*this).object;
        (*this).object = std::ptr::null_mut();
        return released;
    }
}
impl Destructible
    for std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__ );
        if !(((*this).object).is_null()) {
            ({
                let _allocator: *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ =
                    &mut (*this).allocator;
                let _pointer: *mut std___cpp2rust_tree_node_int_ = (*this).object;
                allocator_traits_deallocate_10(LvalueRef::bind(_allocator), _pointer, 1_usize)
            });
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_allocation_std___cpp2rust_forward_node_int___std_pmr_polymorphic_allocator_int__
{
    pub allocator: std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__,
    pub object: *mut std___cpp2rust_forward_node_int_,
}
impl
    std___cpp2rust_allocation_std___cpp2rust_forward_node_int___std_pmr_polymorphic_allocator_int__
{
    pub unsafe fn constructor_1(
        this: *mut Self,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__::constructor_4_1(
            &raw mut (*this).allocator,
            LvalueRef::bind(other),
        );
        (&raw mut (*this).object).write(allocator_traits_allocate_11(
            LvalueRef::bind(&mut (*this).allocator),
            1_usize,
        ));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_forward_node_int_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_forward_node_int___std_pmr_polymorphic_allocator_int__ );
        let mut released: *mut std___cpp2rust_forward_node_int_ = (*this).object;
        (*this).object = std::ptr::null_mut();
        return released;
    }
}
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_forward_node_int___std_pmr_polymorphic_allocator_int__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_forward_node_int___std_pmr_polymorphic_allocator_int__ ); if ! ( ( ( * this ) . object ).is_null() ) { ( { let _allocator: *mut std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_forward_node_int_  = ( * this ) . object ; allocator_traits_deallocate_12 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) } ) ;
} } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__
{
    pub allocator: std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__,
    pub object: *mut std___cpp2rust_list_node_int_,
}
impl std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__::constructor_4_1(
            &raw mut (*this).allocator,
            LvalueRef::bind(other),
        );
        (&raw mut (*this).object).write(allocator_traits_allocate_13(
            LvalueRef::bind(&mut (*this).allocator),
            1_usize,
        ));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_list_node_int_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__ );
        let mut released: *mut std___cpp2rust_list_node_int_ = (*this).object;
        (*this).object = std::ptr::null_mut();
        return released;
    }
}
impl Destructible
    for std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__ );
        if !(((*this).object).is_null()) {
            ({
                let _allocator: *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ =
                    &mut (*this).allocator;
                let _pointer: *mut std___cpp2rust_list_node_int_ = (*this).object;
                allocator_traits_deallocate_14(LvalueRef::bind(_allocator), _pointer, 1_usize)
            });
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___
{
    pub allocator:
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___,
    pub object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
}
impl std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__ >>, ) { let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__ ); std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___::constructor_4_1(&raw mut (*this).allocator, LvalueRef::bind(other )) ;
(&raw mut (*this).object).write(allocator_traits_allocate_15 ( LvalueRef ::bind ( & mut ( * this ) . allocator ) , 1_usize , ) ); } pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___ ); let mut released : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = ( * this ) . object ;
;
;
( * this ) . object = std::ptr::null_mut() ;
return released ;
} }
impl Destructible for std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___ ); if ! ( ( ( * this ) . object ).is_null() ) { ( { let _allocator: *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___  = & mut ( * this ) . allocator ; let _pointer: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . object ; allocator_traits_deallocate_16 ( LvalueRef ::bind ( _allocator ) , _pointer , 1_usize , ) } ) ;
} } }pub unsafe fn __cpp2rust_new_node_17 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args : *const [ libc::c_char ; 47] , ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___{
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_2_1(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) ), args ) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_18 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___{
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    let args = (args.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_2_2(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) ), LvalueRef::bind(args )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_19 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____{
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_1(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) ), RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_20 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<i32 >, args_3 : *const [ libc::c_char ; 4] , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____{
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_2(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) ), RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 ), args_3 ) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_21 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<i32 >, args_3 : *const [ libc::c_char ; 6] , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____{
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_3(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) ), RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 ), args_3 ) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_22 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: RvalueRef<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____{
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    let args = (args.as_ptr()
        as *mut (
            i32,
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        ));
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_4(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) ), RvalueRef::bind(args )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_23 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__{
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr()
        as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::constructor_3_1(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) ), RvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_24(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    let args = (args.as_ptr() as *const i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_int_ =
                    (allocation.object as *mut ::libc::c_void).cast();
                std___cpp2rust_tree_node_int_::constructor_3_1(
                    __p,
                    (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)),
                    LvalueRef::bind(
                        ((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get(
                            LvalueRef::bind(allocator),
                        ))
                        .as_ptr()
                            as *const std_pmr_polymorphic_allocator_int_),
                    ),
                    LvalueRef::bind(args),
                );
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_25(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_forward_node_int_ {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    let args = (args.as_ptr() as *const i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_forward_node_int___std_pmr_polymorphic_allocator_int__::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_forward_node_int_ =
                    (allocation.object as *mut ::libc::c_void).cast();
                std___cpp2rust_forward_node_int_::constructor_2_1(
                    __p,
                    (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)),
                    LvalueRef::bind(
                        ((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get(
                            LvalueRef::bind(allocator),
                        ))
                        .as_ptr()
                            as *const std_pmr_polymorphic_allocator_int_),
                    ),
                    LvalueRef::bind(args),
                );
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_forward_node_int___std_pmr_polymorphic_allocator_int__::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_26(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    let args = (args.as_ptr() as *const i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_list_node_int_ =
                    (allocation.object as *mut ::libc::c_void).cast();
                std___cpp2rust_list_node_int_::constructor_2_1(
                    __p,
                    (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)),
                    LvalueRef::bind(
                        ((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get(
                            LvalueRef::bind(allocator),
                        ))
                        .as_ptr()
                            as *const std_pmr_polymorphic_allocator_int_),
                    ),
                    LvalueRef::bind(args),
                );
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_27(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    let args = (args.as_ptr() as *mut i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_list_node_int_ =
                    (allocation.object as *mut ::libc::c_void).cast();
                std___cpp2rust_list_node_int_::constructor_2_2(
                    __p,
                    (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)),
                    LvalueRef::bind(
                        ((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get(
                            LvalueRef::bind(allocator),
                        ))
                        .as_ptr()
                            as *const std_pmr_polymorphic_allocator_int_),
                    ),
                    RvalueRef::bind(args),
                );
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_list_node_int___std_pmr_polymorphic_allocator_int__::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_28(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator =
        (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ =
                    (allocation.object as *mut ::libc::c_void).cast();
                std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_3_1(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__int___::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__ ) ), RvalueRef::bind(args_1 ), LvalueRef::bind(args_2 )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_29 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: LvalueRef<Const<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____{
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    let args = (args.as_ptr()
        as *const (
            i32,
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        ));
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_3_5(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) ), LvalueRef::bind(args )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_30(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    args: LvalueRef<Const<(i32, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator =
        (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    let args = (args.as_ptr() as *const (i32, i32));
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ =
                    (allocation.object as *mut ::libc::c_void).cast();
                std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_3_2(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__int___::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__ ) ), LvalueRef::bind(args )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_31(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator =
        (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    let args = (args.as_ptr() as *mut (i32, i32));
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ =
                    (allocation.object as *mut ::libc::c_void).cast();
                std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_3_3(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_int__int___::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__ ) ), RvalueRef::bind(args )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_std_pair_const_int__int____std_pmr_polymorphic_allocator_std_pair_const_int__int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_32(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    let args = (args.as_ptr() as *mut i32);
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_tree_node_int_ =
                    (allocation.object as *mut ::libc::c_void).cast();
                std___cpp2rust_tree_node_int_::constructor_3_2(
                    __p,
                    (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)),
                    LvalueRef::bind(
                        ((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get(
                            LvalueRef::bind(allocator),
                        ))
                        .as_ptr()
                            as *const std_pmr_polymorphic_allocator_int_),
                    ),
                    RvalueRef::bind(args),
                );
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_tree_node_int___std_pmr_polymorphic_allocator_int__::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_33 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: LvalueRef<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__{
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    let args = (args.as_ptr()
        as *mut (
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            i32,
        ));
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::constructor_3_2(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) ), LvalueRef::bind(args )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_34 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: RvalueRef<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__{
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    let args = (args.as_ptr()
        as *mut (
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            i32,
        ));
    {
        object!(allocation, std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_1(LvalueRef::bind(allocator )));
        {
            {
                let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = (( allocation . object as *mut ::libc::c_void ) ).cast();
                std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::constructor_3_3(__p, (*libcc2rs::LazyStatic::get(&raw mut allocator_arg_0)) , LvalueRef::bind(((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) ), RvalueRef::bind(args )) ;
                __p
            };
        }
        return std___cpp2rust_allocation_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::release ( LvalueRef::bind(&raw mut allocation ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_35(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    let args = (args.as_ptr() as *const i32);
    {
        object!(
            allocation,
            std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__::constructor_1(
                LvalueRef::bind(allocator)
            )
        );
        {
            let __p: *mut i32 = (allocation.object as *mut ::libc::c_void).cast();
            (__p).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__const_int_ref ( LvalueRef ::bind ( ((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_int_ ) ) , LvalueRef ::bind ( args ) , ) ) ;
            __p
        };
        return std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__::release(
            LvalueRef::bind(&raw mut allocation),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_36(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    let args = (args.as_ptr() as *mut i32);
    {
        object!(
            allocation,
            std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__::constructor_1(
                LvalueRef::bind(allocator)
            )
        );
        {
            let __p: *mut i32 = (allocation.object as *mut ::libc::c_void).cast();
            (__p).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__int ( LvalueRef ::bind ( ((std___cpp2rust_passes_allocator_std_pmr_polymorphic_allocator_int__::get ( LvalueRef ::bind ( allocator ) , ) ).as_ptr() as *const std_pmr_polymorphic_allocator_int_ ) ) , RvalueRef ::bind ( args ) , ) ) ;
            __p
        };
        return std___cpp2rust_allocation_int__std_pmr_polymorphic_allocator_int__::release(
            LvalueRef::bind(&raw mut allocation),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_37(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
    mut object : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___,
) {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
    {
        if !((object).is_null()) {
            object!(rebound, std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_4_1(LvalueRef::bind(allocator )));
            allocator_traits_destroy_38(LvalueRef::bind(&mut rebound), object);
            allocator_traits_deallocate_2(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_39(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____,
) {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    {
        if !((object).is_null()) {
            object!(rebound, std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_4_1(LvalueRef::bind(allocator )));
            allocator_traits_destroy_40(LvalueRef::bind(&mut rebound), object);
            allocator_traits_deallocate_4(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_41(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
    mut object : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__,
) {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    {
        if !((object).is_null()) {
            object!(rebound, std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_4_1(LvalueRef::bind(allocator )));
            allocator_traits_destroy_42(LvalueRef::bind(&mut rebound), object);
            allocator_traits_deallocate_6(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_43(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    mut object: *mut i32,
) {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    {
        if !((object).is_null()) {
            let mut rebound: std_pmr_polymorphic_allocator_int_ = (*allocator);
            allocator_traits_destroy_44(LvalueRef::bind(&mut rebound), object);
            allocator_traits_deallocate_8(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_45(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    mut object: *mut std___cpp2rust_tree_node_int_,
) {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    {
        if !((object).is_null()) {
            object!(
                rebound,
                std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__::constructor_4_1(
                    LvalueRef::bind(allocator)
                )
            );
            allocator_traits_destroy_46(LvalueRef::bind(&mut rebound), object);
            allocator_traits_deallocate_10(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_47(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    mut object: *mut std___cpp2rust_forward_node_int_,
) {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    {
        if !((object).is_null()) {
            object!(
                rebound,
                std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__::constructor_4_1(
                    LvalueRef::bind(allocator)
                )
            );
            allocator_traits_destroy_48(LvalueRef::bind(&mut rebound), object);
            allocator_traits_deallocate_12(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_49(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    mut object: *mut std___cpp2rust_list_node_int_,
) {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    {
        if !((object).is_null()) {
            object!(
                rebound,
                std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__::constructor_4_1(
                    LvalueRef::bind(allocator)
                )
            );
            allocator_traits_destroy_50(LvalueRef::bind(&mut rebound), object);
            allocator_traits_deallocate_14(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_delete_51(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
) {
    let allocator =
        (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    {
        if !((object).is_null()) {
            object!(rebound, std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___::constructor_4_1(LvalueRef::bind(allocator )));
            allocator_traits_destroy_52(LvalueRef::bind(&mut rebound), object);
            allocator_traits_deallocate_16(LvalueRef::bind(&mut rebound), object, 1_usize);
        }
    }
}
pub unsafe fn __cpp2rust_copied_53(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> std_pmr_polymorphic_allocator_char_ {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    {
        return {
            let mut __v: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init();
            <std_pmr_polymorphic_allocator_char_  as AllocatorTraits>::select_on_container_copy_construction((&raw mut __v), (allocator ).bind_lvalue_const()) ;
            __v
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_copied_54 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) -> std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____{
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    {
        return {
            let mut __v: std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = ZeroInitialization::zero_init();
            <std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  as AllocatorTraits>::select_on_container_copy_construction((&raw mut __v), (allocator ).bind_lvalue_const()) ;
            __v
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_55(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
) -> std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
    let allocator =
        (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    {
        return {
            let mut __v: std_pmr_polymorphic_allocator_std_pair_const_int__int__ =
                ZeroInitialization::zero_init();
            <std_pmr_polymorphic_allocator_std_pair_const_int__int__  as AllocatorTraits>::select_on_container_copy_construction((&raw mut __v), (allocator ).bind_lvalue_const()) ;
            __v
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_56(
    allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
) -> std_pmr_polymorphic_allocator_int_ {
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    {
        return {
            let mut __v: std_pmr_polymorphic_allocator_int_ = ZeroInitialization::zero_init();
            <std_pmr_polymorphic_allocator_int_  as AllocatorTraits>::select_on_container_copy_construction((&raw mut __v), (allocator ).bind_lvalue_const()) ;
            __v
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_copied_57 ( allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) -> std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__{
    let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    {
        return {
            let mut __v: std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = ZeroInitialization::zero_init();
            <std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  as AllocatorTraits>::select_on_container_copy_construction((&raw mut __v), (allocator ).bind_lvalue_const()) ;
            __v
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_58(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    {
        return ({
            let _a: *const std_pmr_polymorphic_allocator_char_ = a;
            operator_eq_59(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_60(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    {
        return ({
            let _a: *const std_pmr_polymorphic_allocator_int_ = a;
            operator_eq_61(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_62(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    {
        return ({
            let _a: *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = a ;
            operator_eq_63(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_64(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    {
        return ({
            let _a: *const std_pmr_polymorphic_allocator_std_pair_const_int__int__ = a;
            operator_eq_65(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_66(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    {
        return ({
            let _a: *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = a ;
            operator_eq_67(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_68(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    {
        return __cpp2rust_same_allocator_60(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_69(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    {
        return __cpp2rust_same_allocator_58(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_70(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    {
        return __cpp2rust_same_allocator_62(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_71(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    {
        return __cpp2rust_same_allocator_64(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_72(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    {
        return __cpp2rust_same_allocator_66(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_73(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_int_>,
    other: LvalueRef<std_pmr_polymorphic_allocator_int_>,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_int_);
    let other = (other.as_ptr() as *mut std_pmr_polymorphic_allocator_int_);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_74(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    other: LvalueRef<std_pmr_polymorphic_allocator_char_>,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    let other = (other.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_75(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
    other: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    let other = (other.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    {}
}
pub unsafe fn __cpp2rust_move_allocator_76(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_int__int__>,
    other: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_int__int__>,
) {
    let allocator =
        (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    let other = (other.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_77(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >,
    other: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    let other = (other.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_78(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_79(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_80(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_81(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_int__int__>,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
) {
    let allocator =
        (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_82(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_int_>,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_int_);
    let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_83(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >,
    other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    __empty: u8,
}
impl
    std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
        b: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
        let a = (a.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let b = (b.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return ({
            let _a: *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = a ;
            operator_eq_84(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: u8,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_set_int_ {
    pub unsafe fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const i32);
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn key ( value: LvalueRef<Const<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >>, ) -> LvalueRef<Const<i32 >> { let value = (value.as_ptr() as *const (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int_
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int_ { pub unsafe fn key ( value: LvalueRef<Const<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) >>, ) -> LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >> { let value = (value.as_ptr() as *const (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , pub __allocator_ : *mut std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = ( * this ) . __node_ ; __cpp2rust_delete_39 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub __node_ : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ , pub __allocator_ : *mut std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = ( * this ) . __node_ ; __cpp2rust_delete_41 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__
{
    pub __node_: *mut std___cpp2rust_tree_node_int_,
    pub __allocator_: *mut std_pmr_polymorphic_allocator_int_,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ ); let mut node : *mut std___cpp2rust_tree_node_int_ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut std_pmr_polymorphic_allocator_int_ = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const std_pmr_polymorphic_allocator_int_  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_int_  = ( * this ) . __node_ ; __cpp2rust_delete_45 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    pub __allocator_: *mut std_pmr_polymorphic_allocator_std_pair_const_int__int__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut std_pmr_polymorphic_allocator_std_pair_const_int__int__ = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const std_pmr_polymorphic_allocator_std_pair_const_int__int__  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_51 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int___ { pub position : std___cpp2rust_tree_iterator_int__true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_pmr_polymorphic_allocator_int__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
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
pub struct std___cpp2rust_deque_iterator_int__true_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_deque_int__std_pmr_polymorphic_allocator_int__ {
    slots_: *mut *mut i32,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: std_pmr_polymorphic_allocator_int_,
}
impl std_deque_int__std_pmr_polymorphic_allocator_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write((*allocator));
        ({
            let _first: *const i32 = (*values).begin();
            let _last: *const i32 = (*values).end();
            std_deque_int__std_pmr_polymorphic_allocator_int__::__append_70_const_int_ptr(
                LvalueRef::bind(this),
                _first,
                _last,
            )
        });
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_deque_int__std_pmr_polymorphic_allocator_int__);
        return (*this).size_;
    }
    pub unsafe fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        let value = (value.as_ptr() as *const i32);
        ({
            let _value: *mut i32 =
                std_deque_int__std_pmr_polymorphic_allocator_int__::__new_63_const_int_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(value),
                );
            std_deque_int__std_pmr_polymorphic_allocator_int__::__link_back(
                LvalueRef::bind(this),
                _value,
            )
        });
    }
    pub unsafe fn push_front_49(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        let value = (value.as_ptr() as *mut i32);
        ({
            let _value: *mut i32 = std_deque_int__std_pmr_polymorphic_allocator_int__::__new_63_int(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
            std_deque_int__std_pmr_polymorphic_allocator_int__::__link_front(
                LvalueRef::bind(this),
                _value,
            )
        });
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        ({
            let _value: *mut i32 = (*(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize));
            std_deque_int__std_pmr_polymorphic_allocator_int__::__delete(
                LvalueRef::bind(this),
                _value,
            )
        });
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        'loop_: while (((*this).size_) > (0_usize)) {
            std_deque_int__std_pmr_polymorphic_allocator_int__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        __cpp2rust_delete_43(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        if (((*this).size_) < ((*this).capacity_)) {
            return;
        }
        let mut capacity: usize = if (((*this).capacity_) == (0_usize)) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut i32 = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut i32]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*slots.offset((i) as isize)) = (*(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    ));
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        std_deque_int__std_pmr_polymorphic_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __link_front(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        std_deque_int__std_pmr_polymorphic_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*this).first_.prefix_dec();
        (*(*this)
            .slots_
            .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize)) =
            value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __new_63_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        let args = (args.as_ptr() as *const i32);
        return __cpp2rust_new_element_35(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        let args = (args.as_ptr() as *mut i32);
        return __cpp2rust_new_element_36(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_const_int_ptr(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) {
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        'loop_: while ((first) != (last)) {
            std_deque_int__std_pmr_polymorphic_allocator_int__::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(&(*first)),
            );
            first.prefix_inc();
        }
    }
}
impl Destructible for std_deque_int__std_pmr_polymorphic_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_pmr_polymorphic_allocator_int__);
        std_deque_int__std_pmr_polymorphic_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
    }
}
impl std_pmr_polymorphic_allocator_char_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>,
    ) {
        let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
        (&raw mut (*this).resource_).write(std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::resource ( LvalueRef::bind(&raw const ( * other ) ) , ) );
    }
}
impl std_pmr_polymorphic_allocator_char_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
    ) {
        let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
        (&raw mut (*this).resource_).write(std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::resource ( LvalueRef::bind(&raw const ( * other ) ) , ) );
    }
}
impl std_pmr_polymorphic_allocator_char_ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
    ) {
        let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
        (&raw mut (*this).resource_).write(std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::resource ( LvalueRef::bind(&raw const ( * other ) ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_char_ {
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut resource: *mut std_pmr_memory_resource) {
        (&raw mut (*this).resource_).write(resource);
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut count: usize) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
        if ((count)
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((::std::mem::size_of::<libc::c_char>() as u64))
                as usize))
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_array_new_length =
                        Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                    std_bad_array_new_length::constructor_1(__p);
                    __p
                },
                "bad_array_new_length",
                [
                    ("St20bad_array_new_length", |__p| Box::new(__p)),
                    ("St9bad_alloc", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return (std_pmr_memory_resource::allocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            ((count as u64).wrapping_mul((::std::mem::size_of::<libc::c_char>() as u64)) as usize),
            ::std::mem::align_of::<libc::c_char>(),
        ) as *mut libc::c_char);
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut libc::c_char,
        mut count: usize,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
        std_pmr_memory_resource::deallocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            (memory as *mut ::libc::c_void),
            ((count as u64).wrapping_mul((::std::mem::size_of::<libc::c_char>() as u64)) as usize),
            ::std::mem::align_of::<libc::c_char>(),
        );
    }
    pub unsafe fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_char_ {
        let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        return <std_pmr_polymorphic_allocator_char_>::default();
    }
    pub unsafe fn resource(this: LvalueRef<Const<Self>>) -> *mut std_pmr_memory_resource {
        let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        return (*this).resource_;
    }
    pub unsafe fn construct_14_char(this: LvalueRef<Self>, mut object: *mut libc::c_char) {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
        {
            let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
            (__p).write(std___cpp2rust_using_allocator_char_::make_1_class_std_pmr_polymorphic_allocator_char_ ( LvalueRef ::bind ( & ( * this ) ) , ) ) ;
            __p
        };
    }
    pub unsafe fn destroy_15_char(this: LvalueRef<Self>, mut object: *mut libc::c_char) {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    }
}
impl Default for std_pmr_polymorphic_allocator_char_ {
    fn default() -> Self {
        unsafe {
            std_pmr_polymorphic_allocator_char_ {
                resource_: get_default_resource_85(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_int_ {
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut resource: *mut std_pmr_memory_resource) {
        (&raw mut (*this).resource_).write(resource);
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut count: usize) -> *mut i32 {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_int_);
        if ((count)
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((::std::mem::size_of::<i32>() as u64)) as usize))
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_array_new_length =
                        Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                    std_bad_array_new_length::constructor_1(__p);
                    __p
                },
                "bad_array_new_length",
                [
                    ("St20bad_array_new_length", |__p| Box::new(__p)),
                    ("St9bad_alloc", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return (std_pmr_memory_resource::allocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            ((count as u64).wrapping_mul((::std::mem::size_of::<i32>() as u64)) as usize),
            ::std::mem::align_of::<i32>(),
        ) as *mut i32);
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut memory: *mut i32, mut count: usize) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_int_);
        std_pmr_memory_resource::deallocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            (memory as *mut ::libc::c_void),
            ((count as u64).wrapping_mul((::std::mem::size_of::<i32>() as u64)) as usize),
            ::std::mem::align_of::<i32>(),
        );
    }
    pub unsafe fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_int_ {
        let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        return <std_pmr_polymorphic_allocator_int_>::default();
    }
    pub unsafe fn resource(this: LvalueRef<Const<Self>>) -> *mut std_pmr_memory_resource {
        let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        return (*this).resource_;
    }
    pub unsafe fn construct_14_int_const_int_ref(
        this: LvalueRef<Self>,
        mut object: *mut i32,
        args: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_int_);
        let args = (args.as_ptr() as *const i32);
        {
            let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
            (__p).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__const_int_ref ( LvalueRef ::bind ( & ( * this ) ) , LvalueRef ::bind ( args ) , ) ) ;
            __p
        };
    }
    pub unsafe fn construct_14_int_int(
        this: LvalueRef<Self>,
        mut object: *mut i32,
        args: RvalueRef<i32>,
    ) {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_int_);
        let args = (args.as_ptr() as *mut i32);
        {
            let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
            (__p).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__int ( LvalueRef ::bind ( & ( * this ) ) , RvalueRef ::bind ( args ) , ) ) ;
            __p
        };
    }
    pub unsafe fn destroy_15_int(this: LvalueRef<Self>, mut object: *mut i32) {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_int_);
    }
}
impl Default for std_pmr_polymorphic_allocator_int_ {
    fn default() -> Self {
        unsafe {
            std_pmr_polymorphic_allocator_int_ {
                resource_: get_default_resource_85(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut resource: *mut std_pmr_memory_resource , ) { (&raw mut (*this).resource_).write(resource ); } pub unsafe fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); if ( ( count ) > ( ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( ::std::mem::size_of::<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>() as u64 ) ) as usize ) ) ) { ::libcc2rs::throw_unsafe({ let __p: *mut std_bad_array_new_length  = Box::leak(Box::new(<std_bad_array_new_length >::zero_init())); std_bad_array_new_length::constructor_1(__p) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc ))), ("St9exception", |__p| Box::new((base_ptr!(__p, __base.__base) as *mut std_exception ))), ]) ;
} return ( std_pmr_memory_resource::allocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>() as u64 ) ) as usize ) , ::std::mem::align_of::<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>() , ) as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ;
} pub unsafe fn deallocate ( this: LvalueRef<Self> , mut memory : *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , mut count : usize , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); std_pmr_memory_resource::deallocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( memory as *mut ::libc::c_void ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>() as u64 ) ) as usize ) , ::std::mem::align_of::<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>() , ) ;
} pub unsafe fn select_on_container_copy_construction ( this: LvalueRef<Const<Self>> , ) -> std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); return <std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >::default() ;
} pub unsafe fn resource ( this: LvalueRef<Const<Self>> , ) -> *mut std_pmr_memory_resource { let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); return ( * this ) . resource_ ;
} pub unsafe fn construct_14_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____const_char__ref_arr35arr ( this: LvalueRef<Self> , mut object : *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , args : *const [ libc::c_char ; 35] , ) { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); { let __p: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = (( object as *mut ::libc::c_void ) ).cast(); std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______const_char__ref_arr35arr ( __p , LvalueRef ::bind ( & ( * this ) ) , args , ) ;
__p } ;
} pub unsafe fn construct_14_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( this: LvalueRef<Self> , mut object : *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , args: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); let args = (args.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); { let __p: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = (( object as *mut ::libc::c_void ) ).cast(); std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( __p , LvalueRef ::bind ( & ( * this ) ) , RvalueRef ::bind ( args ) , ) ;
__p } ;
} pub unsafe fn destroy_15_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( this: LvalueRef<Self> , mut object : *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , ) { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); <std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ as Destructible>::destroy ( LvalueRef::bind(&raw mut ( * object ) ) , ) ;
} }
impl Default for std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { fn default() -> Self { unsafe { std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { resource_ : get_default_resource_85 ( ) , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut resource: *mut std_pmr_memory_resource , ) { (&raw mut (*this).resource_).write(resource ); } pub unsafe fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); if ( ( count ) > ( ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( ::std::mem::size_of::<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__)>() as u64 ) ) as usize ) ) ) { ::libcc2rs::throw_unsafe({ let __p: *mut std_bad_array_new_length  = Box::leak(Box::new(<std_bad_array_new_length >::zero_init())); std_bad_array_new_length::constructor_1(__p) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc ))), ("St9exception", |__p| Box::new((base_ptr!(__p, __base.__base) as *mut std_exception ))), ]) ;
} return ( std_pmr_memory_resource::allocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__)>() as u64 ) ) as usize ) , ::std::mem::align_of::<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__)>() , ) as *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ) ;
} pub unsafe fn deallocate ( this: LvalueRef<Self> , mut memory : *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) , mut count : usize , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std_pmr_memory_resource::deallocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( memory as *mut ::libc::c_void ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__)>() as u64 ) ) as usize ) , ::std::mem::align_of::<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__)>() , ) ;
} pub unsafe fn select_on_container_copy_construction ( this: LvalueRef<Const<Self>> , ) -> std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); return <std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >::default() ;
} pub unsafe fn resource ( this: LvalueRef<Const<Self>> , ) -> *mut std_pmr_memory_resource { let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); return ( * this ) . resource_ ;
} }
impl Default for std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { fn default() -> Self { unsafe { std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { resource_ : get_default_resource_85 ( ) , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__
{
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut resource: *mut std_pmr_memory_resource , ) { (&raw mut (*this).resource_).write(resource ); } pub unsafe fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); if ( ( count ) > ( ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( ::std::mem::size_of::<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32)>() as u64 ) ) as usize ) ) ) { ::libcc2rs::throw_unsafe({ let __p: *mut std_bad_array_new_length  = Box::leak(Box::new(<std_bad_array_new_length >::zero_init())); std_bad_array_new_length::constructor_1(__p) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc ))), ("St9exception", |__p| Box::new((base_ptr!(__p, __base.__base) as *mut std_exception ))), ]) ;
} return ( std_pmr_memory_resource::allocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32)>() as u64 ) ) as usize ) , ::std::mem::align_of::<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32)>() , ) as *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ) ;
} pub unsafe fn deallocate ( this: LvalueRef<Self> , mut memory : *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) , mut count : usize , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); std_pmr_memory_resource::deallocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( memory as *mut ::libc::c_void ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32)>() as u64 ) ) as usize ) , ::std::mem::align_of::<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32)>() , ) ;
} pub unsafe fn select_on_container_copy_construction ( this: LvalueRef<Const<Self>> , ) -> std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); return <std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >::default() ;
} pub unsafe fn resource ( this: LvalueRef<Const<Self>> , ) -> *mut std_pmr_memory_resource { let this = (this.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); return ( * this ) . resource_ ;
} }
impl Default for std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { fn default() -> Self { unsafe { std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { resource_ : get_default_resource_85 ( ) , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut resource: *mut std_pmr_memory_resource) {
        (&raw mut (*this).resource_).write(resource);
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut count: usize) -> *mut (i32, i32) {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        if ((count)
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((::std::mem::size_of::<(i32, i32)>() as u64))
                as usize))
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_array_new_length =
                        Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                    std_bad_array_new_length::constructor_1(__p);
                    __p
                },
                "bad_array_new_length",
                [
                    ("St20bad_array_new_length", |__p| Box::new(__p)),
                    ("St9bad_alloc", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return (std_pmr_memory_resource::allocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            ((count as u64).wrapping_mul((::std::mem::size_of::<(i32, i32)>() as u64)) as usize),
            ::std::mem::align_of::<(i32, i32)>(),
        ) as *mut (i32, i32));
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut memory: *mut (i32, i32), mut count: usize) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        std_pmr_memory_resource::deallocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            (memory as *mut ::libc::c_void),
            ((count as u64).wrapping_mul((::std::mem::size_of::<(i32, i32)>() as u64)) as usize),
            ::std::mem::align_of::<(i32, i32)>(),
        );
    }
    pub unsafe fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
        let this =
            (this.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        return <std_pmr_polymorphic_allocator_std_pair_const_int__int__>::default();
    }
    pub unsafe fn resource(this: LvalueRef<Const<Self>>) -> *mut std_pmr_memory_resource {
        let this =
            (this.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        return (*this).resource_;
    }
}
impl Default for std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
    fn default() -> Self {
        unsafe {
            std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
                resource_: get_default_resource_85(),
            }
        }
    }
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_4_1(this: *mut Self, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); (&raw mut (*this).resource_).write(std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::resource ( LvalueRef::bind(&raw const ( * other ) ) , ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); if ( ( count ) > ( ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( ::std::mem::size_of::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>() as u64 ) ) as usize ) ) ) { ::libcc2rs::throw_unsafe({ let __p: *mut std_bad_array_new_length  = Box::leak(Box::new(<std_bad_array_new_length >::zero_init())); std_bad_array_new_length::constructor_1(__p) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc ))), ("St9exception", |__p| Box::new((base_ptr!(__p, __base.__base) as *mut std_exception ))), ]) ;
} return ( std_pmr_memory_resource::allocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>() as u64 ) ) as usize ) , ::std::mem::align_of::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>() , ) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) ;
} pub unsafe fn deallocate ( this: LvalueRef<Self> , mut memory : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , mut count : usize , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std_pmr_memory_resource::deallocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( memory as *mut ::libc::c_void ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>() as u64 ) ) as usize ) , ::std::mem::align_of::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___>() , ) ;
} pub unsafe fn destroy_15_struct_std___cpp2rust_list_node_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( this: LvalueRef<Self> , mut object : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , ) { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(object )) ;
} }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub unsafe fn constructor_4_1(this: *mut Self, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); (&raw mut (*this).resource_).write(std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::resource ( LvalueRef::bind(&raw const ( * other ) ) , ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____
{
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub unsafe fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); if ( ( count ) > ( ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( ::std::mem::size_of::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>() as u64 ) ) as usize ) ) ) { ::libcc2rs::throw_unsafe({ let __p: *mut std_bad_array_new_length  = Box::leak(Box::new(<std_bad_array_new_length >::zero_init())); std_bad_array_new_length::constructor_1(__p) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc ))), ("St9exception", |__p| Box::new((base_ptr!(__p, __base.__base) as *mut std_exception ))), ]) ;
} return ( std_pmr_memory_resource::allocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>() as u64 ) ) as usize ) , ::std::mem::align_of::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>() , ) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) ;
} pub unsafe fn deallocate ( this: LvalueRef<Self> , mut memory : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , mut count : usize , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); std_pmr_memory_resource::deallocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( memory as *mut ::libc::c_void ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>() as u64 ) ) as usize ) , ::std::mem::align_of::<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____>() , ) ;
} pub unsafe fn destroy_15_struct_std___cpp2rust_tree_node_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_______ ( this: LvalueRef<Self> , mut object : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , ) { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); Destructible::destroy(ReferenceBinding::bind_lvalue(object )) ;
} }
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub unsafe fn constructor_4_1(this: *mut Self, other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) { let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); (&raw mut (*this).resource_).write(std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::resource ( LvalueRef::bind(&raw const ( * other ) ) , ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___
{
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub unsafe fn allocate ( this: LvalueRef<Self> , mut count : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); if ( ( count ) > ( ( ( ( ( ( ( - 1_i32 as usize ) as usize ) ) . wrapping_div ( 2_usize ) as u64 ) ) . wrapping_div ( ( ::std::mem::size_of::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>() as u64 ) ) as usize ) ) ) { ::libcc2rs::throw_unsafe({ let __p: *mut std_bad_array_new_length  = Box::leak(Box::new(<std_bad_array_new_length >::zero_init())); std_bad_array_new_length::constructor_1(__p) ;
__p } , "bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc ))), ("St9exception", |__p| Box::new((base_ptr!(__p, __base.__base) as *mut std_exception ))), ]) ;
} return ( std_pmr_memory_resource::allocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>() as u64 ) ) as usize ) , ::std::mem::align_of::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>() , ) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) ;
} pub unsafe fn deallocate ( this: LvalueRef<Self> , mut memory : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ , mut count : usize , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); std_pmr_memory_resource::deallocate ( LvalueRef::bind(&raw mut ( * ( * this ) . resource_ ) ) , ( memory as *mut ::libc::c_void ) , ( ( ( count as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>() as u64 ) ) as usize ) , ::std::mem::align_of::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__>() , ) ;
} pub unsafe fn destroy_15_struct_std___cpp2rust_hash_node_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int___ ( this: LvalueRef<Self> , mut object : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ , ) { let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); Destructible::destroy(ReferenceBinding::bind_lvalue(object )) ;
} }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        (&raw mut (*this).resource_).write(std_pmr_polymorphic_allocator_int_::resource(
            LvalueRef::bind(&raw const (*other)),
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut count: usize,
    ) -> *mut std___cpp2rust_tree_node_int_ {
        let this =
            (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__);
        if ((count)
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((::std::mem::size_of::<std___cpp2rust_tree_node_int_>() as u64))
                as usize))
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_array_new_length =
                        Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                    std_bad_array_new_length::constructor_1(__p);
                    __p
                },
                "bad_array_new_length",
                [
                    ("St20bad_array_new_length", |__p| Box::new(__p)),
                    ("St9bad_alloc", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return (std_pmr_memory_resource::allocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            ((count as u64)
                .wrapping_mul((::std::mem::size_of::<std___cpp2rust_tree_node_int_>() as u64))
                as usize),
            ::std::mem::align_of::<std___cpp2rust_tree_node_int_>(),
        ) as *mut std___cpp2rust_tree_node_int_);
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut std___cpp2rust_tree_node_int_,
        mut count: usize,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__);
        std_pmr_memory_resource::deallocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            (memory as *mut ::libc::c_void),
            ((count as u64)
                .wrapping_mul((::std::mem::size_of::<std___cpp2rust_tree_node_int_>() as u64))
                as usize),
            ::std::mem::align_of::<std___cpp2rust_tree_node_int_>(),
        );
    }
    pub unsafe fn destroy_15_struct_std___cpp2rust_tree_node_int_(
        this: LvalueRef<Self>,
        mut object: *mut std___cpp2rust_tree_node_int_,
    ) {
        let this =
            (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__);
    }
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        (&raw mut (*this).resource_).write(std_pmr_polymorphic_allocator_int_::resource(
            LvalueRef::bind(&raw const (*other)),
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut count: usize,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        let this =
            (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__);
        if ((count)
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((::std::mem::size_of::<std___cpp2rust_forward_node_int_>() as u64))
                as usize))
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_array_new_length =
                        Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                    std_bad_array_new_length::constructor_1(__p);
                    __p
                },
                "bad_array_new_length",
                [
                    ("St20bad_array_new_length", |__p| Box::new(__p)),
                    ("St9bad_alloc", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return (std_pmr_memory_resource::allocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            ((count as u64)
                .wrapping_mul((::std::mem::size_of::<std___cpp2rust_forward_node_int_>() as u64))
                as usize),
            ::std::mem::align_of::<std___cpp2rust_forward_node_int_>(),
        ) as *mut std___cpp2rust_forward_node_int_);
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut std___cpp2rust_forward_node_int_,
        mut count: usize,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__);
        std_pmr_memory_resource::deallocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            (memory as *mut ::libc::c_void),
            ((count as u64)
                .wrapping_mul((::std::mem::size_of::<std___cpp2rust_forward_node_int_>() as u64))
                as usize),
            ::std::mem::align_of::<std___cpp2rust_forward_node_int_>(),
        );
    }
    pub unsafe fn destroy_15_struct_std___cpp2rust_forward_node_int_(
        this: LvalueRef<Self>,
        mut object: *mut std___cpp2rust_forward_node_int_,
    ) {
        let this =
            (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__);
    }
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let other = (other.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        (&raw mut (*this).resource_).write(std_pmr_polymorphic_allocator_int_::resource(
            LvalueRef::bind(&raw const (*other)),
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut count: usize,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this =
            (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__);
        if ((count)
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div((::std::mem::size_of::<std___cpp2rust_list_node_int_>() as u64))
                as usize))
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_array_new_length =
                        Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                    std_bad_array_new_length::constructor_1(__p);
                    __p
                },
                "bad_array_new_length",
                [
                    ("St20bad_array_new_length", |__p| Box::new(__p)),
                    ("St9bad_alloc", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return (std_pmr_memory_resource::allocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            ((count as u64)
                .wrapping_mul((::std::mem::size_of::<std___cpp2rust_list_node_int_>() as u64))
                as usize),
            ::std::mem::align_of::<std___cpp2rust_list_node_int_>(),
        ) as *mut std___cpp2rust_list_node_int_);
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut std___cpp2rust_list_node_int_,
        mut count: usize,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__);
        std_pmr_memory_resource::deallocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            (memory as *mut ::libc::c_void),
            ((count as u64)
                .wrapping_mul((::std::mem::size_of::<std___cpp2rust_list_node_int_>() as u64))
                as usize),
            ::std::mem::align_of::<std___cpp2rust_list_node_int_>(),
        );
    }
    pub unsafe fn destroy_15_struct_std___cpp2rust_list_node_int_(
        this: LvalueRef<Self>,
        mut object: *mut std___cpp2rust_list_node_int_,
    ) {
        let this =
            (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__);
    }
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        other: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    ) {
        let other =
            (other.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        (&raw mut (*this).resource_).write(
            std_pmr_polymorphic_allocator_std_pair_const_int__int__::resource(LvalueRef::bind(
                &raw const (*other),
            )),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {
    resource_: *mut std_pmr_memory_resource,
}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut count: usize,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ );
        if ((count)
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
                (::std::mem::size_of::<std___cpp2rust_tree_node_std_pair_const_int__int__>()
                    as u64),
            ) as usize))
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_bad_array_new_length =
                        Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                    std_bad_array_new_length::constructor_1(__p);
                    __p
                },
                "bad_array_new_length",
                [
                    ("St20bad_array_new_length", |__p| Box::new(__p)),
                    ("St9bad_alloc", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_bad_alloc))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        return (std_pmr_memory_resource::allocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            ((count as u64).wrapping_mul(
                (::std::mem::size_of::<std___cpp2rust_tree_node_std_pair_const_int__int__>()
                    as u64),
            ) as usize),
            ::std::mem::align_of::<std___cpp2rust_tree_node_std_pair_const_int__int__>(),
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__);
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
        mut count: usize,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ );
        std_pmr_memory_resource::deallocate(
            LvalueRef::bind(&raw mut (*(*this).resource_)),
            (memory as *mut ::libc::c_void),
            ((count as u64).wrapping_mul(
                (::std::mem::size_of::<std___cpp2rust_tree_node_std_pair_const_int__int__>()
                    as u64),
            ) as usize),
            ::std::mem::align_of::<std___cpp2rust_tree_node_std_pair_const_int__int__>(),
        );
    }
    pub unsafe fn destroy_15_struct_std___cpp2rust_tree_node_struct_std_pair_const_int__int___(
        this: LvalueRef<Self>,
        mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    ) {
        let this = (this.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_link {
    pub next: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_forward_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_forward_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_forward_node_int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        let args = (args.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_forward_link>::default());
        (&raw mut (*this).value).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__const_int_ref ( LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( args ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_node_int_ {
    pub __base: std___cpp2rust_forward_link,
    pub value: i32,
}
impl Upcast<std___cpp2rust_forward_link> for std___cpp2rust_forward_node_int_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_forward_node_int_,
    ) -> *mut std___cpp2rust_forward_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_forward_link)
    }
}
impl Downcast<std___cpp2rust_forward_node_int_> for std___cpp2rust_forward_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_forward_link,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        (derived_ptr!(__p, std___cpp2rust_forward_node_int_, __base)
            as *mut std___cpp2rust_forward_node_int_)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_iterator_int__false_ {
    pub __link_: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_iterator_int__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_forward_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std___cpp2rust_forward_iterator_int__false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_forward_node_int_, __base)
                as *mut std___cpp2rust_forward_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_forward_iterator_int__false_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_forward_iterator_int__false_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_forward_iterator_int__false_);
        let mut old: std___cpp2rust_forward_iterator_int__false_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = ForwardIteratorTag;
}
impl std___cpp2rust_forward_iterator_int__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_forward_iterator_int__false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_forward_list_int__std_pmr_polymorphic_allocator_int__ {
    head_: *mut std___cpp2rust_forward_link,
    allocator_: std_pmr_polymorphic_allocator_int_,
}
impl std_forward_list_int__std_pmr_polymorphic_allocator_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        (&raw mut (*this).head_).write(
            (Box::leak(Box::<std___cpp2rust_forward_link>::new(
                <std___cpp2rust_forward_link>::default(),
            )) as *mut std___cpp2rust_forward_link),
        );
        (&raw mut (*this).allocator_).write((*allocator));
        {
            temporary!(__tmp_12: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_12 = std_forward_list_int__std_pmr_polymorphic_allocator_int__::before_begin_19 ( LvalueRef::bind(this ) , ) ) )) ;
                    __v
                };
                let _first: *const i32 = (*values).begin();
                let _last: *const i32 = (*values).end();
                std_forward_list_int__std_pmr_polymorphic_allocator_int__::insert_after_40_const_int_ptr_0 ( LvalueRef::bind(this ) , _position , _first , _last , )
            })
        };
    }
    pub unsafe fn before_begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this =
            (this.as_ptr() as *mut std_forward_list_int__std_pmr_polymorphic_allocator_int__);
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(&raw mut __v, (*this).head_);
            __v
        };
    }
    pub unsafe fn end_25(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this =
            (this.as_ptr() as *mut std_forward_list_int__std_pmr_polymorphic_allocator_int__);
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                &raw mut __v,
                std::ptr::null_mut(),
            );
            __v
        };
    }
    pub unsafe fn front_30(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this =
            (this.as_ptr() as *mut std_forward_list_int__std_pmr_polymorphic_allocator_int__);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).head_).next,
                std___cpp2rust_forward_node_int_,
                __base
            ) as *mut std___cpp2rust_forward_node_int_))
                .value,
        );
    }
    pub unsafe fn erase_after_43(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_forward_iterator_int__true_,
        mut last: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this =
            (this.as_ptr() as *mut std_forward_list_int__std_pmr_polymorphic_allocator_int__);
        'loop_: while (((*first.__link_).next) != (last.__link_)) {
            std_forward_list_int__std_pmr_polymorphic_allocator_int__::__delete(
                LvalueRef::bind(this),
                std_forward_list_int__std_pmr_polymorphic_allocator_int__::__unlink_after(
                    first.__link_,
                ),
            );
        }
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(&raw mut __v, last.__link_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            (this.as_ptr() as *mut std_forward_list_int__std_pmr_polymorphic_allocator_int__);
        {
            temporary!(__tmp_13: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_14: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _first: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_13 = std_forward_list_int__std_pmr_polymorphic_allocator_int__::before_begin_19 ( LvalueRef::bind(this ) , ) ) )) ;
                    __v
                };
                let _last: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_14 =
                                std_forward_list_int__std_pmr_polymorphic_allocator_int__::end_25(
                                    LvalueRef::bind(this),
                                )
                        )),
                    );
                    __v
                };
                std_forward_list_int__std_pmr_polymorphic_allocator_int__::erase_after_43(
                    LvalueRef::bind(this),
                    _first,
                    _last,
                )
            })
        };
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_forward_node_int_) {
        let this =
            (this.as_ptr() as *mut std_forward_list_int__std_pmr_polymorphic_allocator_int__);
        __cpp2rust_delete_47(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __link(
        mut before: *mut std___cpp2rust_forward_link,
        mut link: *mut std___cpp2rust_forward_link,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        (*link).next = (*before).next;
        (*before).next = link;
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __unlink_after(
        mut before: *mut std___cpp2rust_forward_link,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        let mut link: *mut std___cpp2rust_forward_link = (*before).next;
        (*before).next = (*link).next;
        return (derived_ptr!(link, std___cpp2rust_forward_node_int_, __base)
            as *mut std___cpp2rust_forward_node_int_);
    }
    pub unsafe fn insert_after_40_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this =
            (this.as_ptr() as *mut std_forward_list_int__std_pmr_polymorphic_allocator_int__);
        object!(
            inserted,
            std___cpp2rust_forward_iterator_int__false_::constructor_2(position.__link_)
        );
        'loop_: while ((first) != (last)) {
            MoveAssignable::move_assign((& mut inserted ).bind_lvalue(), (& mut (std_forward_list_int__std_pmr_polymorphic_allocator_int__::__link ( inserted . __link_ , (base_ptr!(std_forward_list_int__std_pmr_polymorphic_allocator_int__::__new_65_const_int_ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) , __base) as *mut std___cpp2rust_forward_link ) , ) )).bind_rvalue()).as_ptr() ;
            first.prefix_inc();
        }
        return inserted;
    }
    unsafe fn __new_65_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        let this =
            (this.as_ptr() as *mut std_forward_list_int__std_pmr_polymorphic_allocator_int__);
        let args = (args.as_ptr() as *const i32);
        return __cpp2rust_new_node_25(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_forward_list_int__std_pmr_polymorphic_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            (this.as_ptr() as *mut std_forward_list_int__std_pmr_polymorphic_allocator_int__);
        std_forward_list_int__std_pmr_polymorphic_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).head_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_internal_list {
    pub __prev: *mut __pthread_internal_list,
    pub __next: *mut __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __pthread_mutex_s {
    pub __lock: i32,
    pub __count: u32,
    pub __owner: i32,
    pub __nusers: u32,
    pub __kind: i32,
    pub __spins: i16,
    pub __elision: i16,
    pub __list: __pthread_internal_list,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    __empty: u8,
}
impl std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ {
    pub unsafe fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ );
        let chars = (chars.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let self_ : *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ = chars ;
        return {
            temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
            StringHash::hash((&(*temporary!(__tmp_15 = std::slice::from_raw_parts((( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(&raw const ( * self_ ) ) , ) as *const libc::c_char ) ), (( ( ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::size ( LvalueRef::bind(&raw const ( * self_ ) ) , ) as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<libc::c_char>() as u64 ) ) as usize ) )).to_vec().iter().copied().chain(std::iter::once(0)).collect::<Vec<_>>() ) ) ))
        };
    }
}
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
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        return (*this).data_;
    }
    pub unsafe fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if ({
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_87(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return -1_i32;
                    }
                    if ({
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_87(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (((*this).size_) < (other.size_)) {
            -1_i32
        } else {
            if (((*this).size_) > (other.size_)) {
                1
            } else {
                0
            }
        };
    }
}
pub unsafe fn operator_cmp_88(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let mut order: i32 = std_basic_string_view_char__std_char_traits_char__::compare_29(
        LvalueRef::bind(&raw const a),
        b,
    );
    return if ((order) < (0)) {
        (libcc2rs::STRONG_ORDERING_LESS)
    } else {
        if ((order) > (0)) {
            (libcc2rs::STRONG_ORDERING_GREATER)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUIVALENT)
        }
    };
}
pub unsafe fn operator_shl_89(
    out: LvalueRef<Stream>,
    mut chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<Stream> {
    let out = (out.as_ptr() as *mut Stream);
    return LvalueRef::bind({
        temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*out).put_str(&string_bytes(
                (&(*temporary!(
                    __tmp_16 = std::slice::from_raw_parts(
                        (std_basic_string_view_char__std_char_traits_char__::data(
                            LvalueRef::bind(&raw const chars),
                        )),
                        (std_basic_string_view_char__std_char_traits_char__::size(
                            LvalueRef::bind(&raw const chars),
                        ))
                    )
                    .to_vec()
                    .iter()
                    .copied()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
                ))),
            ));
            &mut (*out)
        })
    });
}
pub static mut npos_90: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
pub unsafe fn operator_eq_84(
    a: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
) -> bool {
    let a = (a.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
    let b = (b.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
    return ( ( ( ( * a ) . size_ ) == ( ( * b ) . size_ ) ) ) && ( ( ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::compare_147 ( LvalueRef::bind(&raw const ( * a ) ) , LvalueRef ::bind ( b ) , ) ) == ( 0 ) ) ) ;
}
pub unsafe fn operator_cmp_91(
    a: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
    let b = (b.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
    return ({
        let _a: std_basic_string_view_char__std_char_traits_char__  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _b: std_basic_string_view_char__std_char_traits_char__  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        operator_cmp_88(_a, _b)
    });
}
pub unsafe fn operator_shl_92(
    os: LvalueRef<Stream>,
    s: LvalueRef<
        Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>,
    >,
) -> LvalueRef<Stream> {
    let os = (os.as_ptr() as *mut Stream);
    let s = (s.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
    return LvalueRef ::bind ( & mut ( * ((( { let _out: *mut Stream  = os ; operator_shl_89 ( LvalueRef ::bind ( _out ) , std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind(&raw const ( * s ) ) , ) , ) } ) ).as_ptr() as *mut Stream ) ) ) ;
}
pub type anon_93 = usize;
pub const anon_93___local: anon_93 = 15;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ {
    data_: *mut libc::c_char,
    size_: usize,
    capacity_: usize,
    empty_: libc::c_char,
    allocator_: std_pmr_polymorphic_allocator_char_,
}
impl std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write((0 as libc::c_char));
        (&raw mut (*this).allocator_).write((*allocator));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) {
        let other = (other.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        {
            temporary!(__tmp_17: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this, LvalueRef::bind(temporary!(__tmp_17 = __cpp2rust_copied_53 ( LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ) ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        ({
            let _chars: *const libc::c_char  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _n: usize = (*other).size_;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = (other.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write((0 as libc::c_char));
        (&raw mut (*this).allocator_).write((*other).allocator_);
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let other = (other.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this, LvalueRef::bind(allocator )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        ({
            let _chars: *const libc::c_char  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _n: usize = (*other).size_;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
        });
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let other = (other.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this, LvalueRef::bind(allocator )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__take(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const libc::c_char,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_2(this, LvalueRef::bind(allocator )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        ({
            let _chars: *const libc::c_char = chars;
            let _n: usize  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__length ( chars , ) ;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
        });
    }
    pub unsafe fn operator_assign_19(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return LvalueRef ::bind ( ((std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_75 ( LvalueRef::bind(this ) , chars , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
    }
    pub unsafe fn to_std_basic_string_view_char__std_char_traits_char__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<libc::c_char>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return if (((*this).capacity_) > (anon_93___local as usize)) {
            (*this).capacity_
        } else {
            (anon_93___local as usize)
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this ) , 0_usize , ) ;
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut libc::c_char = ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__grow ( LvalueRef::bind(this ) , _n , )
            });
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( ( * this ) . data_ . offset ( ( ( * this ) . size_ ) as isize ) , chars , n , ) ;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( ( * this ) . data_ . offset ( ( ( * this ) . size_ ) as isize ) , chars , n , ) ;
        }
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let other = (other.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return LvalueRef::bind(if (((this).cast_const()) == (other)) {
            ( & mut ( * this ) as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ )
        } else {
            ( ((( { let _chars: *const libc::c_char  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) )
        });
    }
    pub unsafe fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let other = (other.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        if ((this) != (other)) {
            if ({
                let _a: *const std_pmr_polymorphic_allocator_char_ = &(*this).allocator_;
                let _b: *const std_pmr_polymorphic_allocator_char_ = &(*other).allocator_;
                __cpp2rust_takes_memory_69(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocated: *mut libc::c_char = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                });
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind(this ) , ) ;
                ({
                    let _allocator: *mut std_pmr_polymorphic_allocator_char_ =
                        &mut (*this).allocator_;
                    let _other: *mut std_pmr_polymorphic_allocator_char_ = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_74(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                });
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            } else {
                ({
                    let _chars: *const libc::c_char  = ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) .cast_const() ;
                    let _n: usize = (*other).size_;
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , )
                });
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_74(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return LvalueRef ::bind ( ((( { let _n: usize  = ( * this ) . size_ ; std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::replace_96 ( LvalueRef::bind(this ) , 0_usize , _n , chars , n , ) } ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
    }
    pub unsafe fn assign_75(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return LvalueRef ::bind ( ((( { let _chars: *const libc::c_char  = chars ; let _n: usize  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__length ( chars , ) ; std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
    }
    pub unsafe fn erase_93(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::erase".as_ptr(),
        );
        n = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__limit ( LvalueRef::bind(( this ) .cast_const() ) , pos , n , ) ;
        if ((n) != (0_usize)) {
            ({
                let _to: *mut libc::c_char = (*this).data_.offset((pos) as isize);
                let _from: *const libc::c_char =
                    ((*this).data_.offset((pos) as isize).offset((n) as isize)).cast_const();
                let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( _to , _from , _n , )
            });
            ({
                let _n: usize = ((*this).size_).wrapping_sub(n);
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const libc::c_char,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::replace".as_ptr(),
        );
        n = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__limit ( LvalueRef::bind(( this ) .cast_const() ) , pos , n , ) ;
        if ((chars_n) == (0_usize)) {
            return LvalueRef ::bind ( ((std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::erase_93 ( LvalueRef::bind(this ) , pos , n , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
        }
        let mut size: usize = (((*this).size_).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if ((size) > ((*this).capacity_)) {
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , size , )
        } else {
            (*this).capacity_
        };
        let mut replaced : *mut libc::c_char = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( replaced , ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind(this ) , ) ) .cast_const() , pos , ) ;
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy(
            replaced.offset((pos) as isize),
            chars,
            chars_n,
        );
        ({
            let _to: *mut libc::c_char = replaced.offset((pos) as isize).offset((chars_n) as isize);
            let _from: *const libc::c_char  = ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) ) .cast_const() ;
            let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( _to , _from , _n , )
        });
        ({
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        (*this).capacity_ = capacity;
        (*this).data_ = replaced;
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__set_size ( LvalueRef::bind(this ) , size , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            (&(*this).empty_ as *const libc::c_char)
        };
    }
    pub unsafe fn data_114(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__data ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn get_allocator(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_char_ {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return (*this).allocator_;
    }
    pub unsafe fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let other = (other.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return ({
            let _a: *const libc::c_char  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(this ) , ) ;
            let _a_n: usize = (*this).size_;
            let _b: *const libc::c_char  = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _b_n: usize = (*other).size_;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__compare ( _a , _a_n , _b , _b_n , )
        });
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_18: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_18 = (0 as libc::c_char));
                char_traits_eq_94(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_18),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut libc::c_char, mut from: *const libc::c_char, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*to.offset((i) as isize)) = (*from.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __compare(
        mut a: *const libc::c_char,
        mut a_n: usize,
        mut b: *const libc::c_char,
        mut b_n: usize,
    ) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (a_n)) && ((i) < (b_n)) {
                'for_body: {
                    if ({
                        let _a: *const libc::c_char = &(*a.offset((i) as isize));
                        let _b: *const libc::c_char = &(*b.offset((i) as isize));
                        char_traits_lt_87(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return -1_i32;
                    }
                    if ({
                        let _a: *const libc::c_char = &(*b.offset((i) as isize));
                        let _b: *const libc::c_char = &(*a.offset((i) as isize));
                        char_traits_lt_87(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((a_n) < (b_n)) {
            -1_i32
        } else {
            if ((a_n) > (b_n)) { 1 } else { 0 }
        };
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            (&mut (*this).empty_ as *mut libc::c_char)
        };
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        if ((pos) > ((*this).size_)) {
            throwing___throw_out_of_range_95(what);
        }
    }
    unsafe fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return if ((n) < (((*this).size_).wrapping_sub(pos))) {
            n
        } else {
            ((*this).size_).wrapping_sub(pos)
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = (0 as libc::c_char);
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        {
            let mut allocated: *mut libc::c_char = allocator_traits_allocate_96(
                LvalueRef::bind(&mut (*this).allocator_),
                (n).wrapping_add(1_usize),
            );
            {
                let mut i: usize = 0_usize;
                'loop_: while ((i) <= (n)) {
                    'for_body: {
                        allocator_traits_construct_97(
                            LvalueRef::bind(&mut (*this).allocator_),
                            allocated.offset((i) as isize),
                        );
                    }
                    i.prefix_inc();
                }
            }
            return allocated;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut libc::c_char, mut n: usize) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        {
            if !((allocated).is_null()) {
                allocator_traits_deallocate_98(
                    LvalueRef::bind(&mut (*this).allocator_),
                    allocated,
                    (n).wrapping_add(1_usize),
                );
            }
        }
    }
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let other = (other.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        if ({
            let _a: *const std_pmr_polymorphic_allocator_char_ = &(*this).allocator_;
            let _b: *const std_pmr_polymorphic_allocator_char_ = &(*other).allocator_;
            __cpp2rust_same_allocator_58(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            (*this).data_ = (*other).data_;
            (*this).size_ = (*other).size_;
            (*this).capacity_ = (*other).capacity_;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
        } else {
            ({
                let _chars: *const libc::c_char  = ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::data_114 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) .cast_const() ;
                let _n: usize = (*other).size_;
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
            });
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        if ( ( n ) > ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::max_size ( LvalueRef::bind(this ) , ) ) ) { throwing___throw_length_error_99 ( c"basic_string::_M_create" .as_ptr() , ) ;
}
        return if ( ( ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::capacity ( LvalueRef::bind(this ) , ) ) ) ) ) && ( ( ( n ) > ( ( anon_93___local as usize ) ) ) ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let mut capacity : usize = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown : *mut libc::c_char = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        ({
            let _from: *const libc::c_char = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__copy ( grown , _from , _n , )
        });
        (*this).capacity_ = capacity;
        let mut old: *mut libc::c_char = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
}
impl Destructible
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        ({
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
    }
}
impl CopyAssignable
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
            >,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let other = (other.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        if (((this).cast_const()) != (other)) {
            if ({
                let _a: *const std_pmr_polymorphic_allocator_char_ = &(*this).allocator_;
                let _b: *const std_pmr_polymorphic_allocator_char_ = &(*other).allocator_;
                __cpp2rust_replaces_allocator_78(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocated: *mut libc::c_char = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                });
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::__release ( LvalueRef::bind(this ) , ) ;
            }
            ({
                let _allocator: *mut std_pmr_polymorphic_allocator_char_ = &mut (*this).allocator_;
                let _other: *const std_pmr_polymorphic_allocator_char_ = &(*other).allocator_;
                __cpp2rust_copy_allocator_79(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
        }
        return LvalueRef ::bind ( ((std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_72 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
    }
}
impl MoveAssignable
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        >,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__>
    {
        let this = (this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        let other = (other.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ );
        return LvalueRef ::bind ( ((std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::assign_73 ( LvalueRef::bind(this ) , RvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
    }
}
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
pub static mut memory_order_seq_cst_100: libcc2rs::LazyStatic<std_memory_order> =
    libcc2rs::LazyStatic::new(|| unsafe { std_memory_order_seq_cst });
impl std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<*mut std_pmr_memory_resource >, ) { let value = (value.as_ptr() as *mut *mut std_pmr_memory_resource ); std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(value )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__
{
    pub __base: std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_,
}
impl Upcast<std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_> for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { unsafe fn upcast(__p: *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) -> *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ ) } }
impl Downcast<std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ { unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ ) -> *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  { (derived_ptr!(__p, std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base) as *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) } }
impl std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn load ( this: LvalueRef<Const<Self>> , mut _a0 : std_memory_order , ) -> *mut std_pmr_memory_resource { let this = (this.as_ptr() as *const std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ); return ::libcc2rs::atomic_load_unsafe(std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::__object ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ) ;
} pub unsafe fn exchange ( this: LvalueRef<Self> , mut value : *mut std_pmr_memory_resource , mut _a1 : std_memory_order , ) -> *mut std_pmr_memory_resource { let this = (this.as_ptr() as *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ); return ::libcc2rs::atomic_exchange_unsafe(std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::__object ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) , value ) ;
} }
impl Default for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { fn default() -> Self { unsafe { std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { __base : <std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ >::default() , } } } }
impl std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub unsafe fn constructor_2_1(this: *mut Self, value: LvalueRef<*mut std_pmr_memory_resource >, ) { let value = (value.as_ptr() as *mut *mut std_pmr_memory_resource ); std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(value )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub __base : std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ , }
impl Upcast<std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { unsafe fn upcast(__p: *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) -> *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  { (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) } }
impl Downcast<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { unsafe fn downcast(__p: *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) -> *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  { (derived_ptr!(__p, std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base) as *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) } }
impl Upcast<std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_> for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { unsafe fn upcast(__p: *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) -> *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ ) } }
impl Downcast<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ { unsafe fn downcast(__p: *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ ) -> *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  { (derived_ptr!(__p, std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__, __base.__base) as *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) } }
impl std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { fn default() -> Self { unsafe { std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { __base : <std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    value_: *mut std_pmr_memory_resource,
}
impl std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    unsafe fn constructor_2(this: *mut Self, value: LvalueRef<*mut std_pmr_memory_resource>) {
        let value = (value.as_ptr() as *mut *mut std_pmr_memory_resource);
        (&raw mut (*this).value_).write((*value));
    }
    unsafe fn __object(this: LvalueRef<Const<Self>>) -> *mut *mut std_pmr_memory_resource {
        let this =
            (this.as_ptr() as *const std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_);
        return (&mut (*(&raw const (*this).value_).cast_mut())
            as *mut *mut std_pmr_memory_resource);
    }
}
impl Default for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
                value_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_atomic_std_pmr_memory_resource_ptr_ { pub __base : std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ , }
impl Upcast<std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std_atomic_std_pmr_memory_resource_ptr_ { unsafe fn upcast(__p: *mut std_atomic_std_pmr_memory_resource_ptr_ ) -> *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  { (base_ptr!(__p, __base) as *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) } }
impl Downcast<std_atomic_std_pmr_memory_resource_ptr_> for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { unsafe fn downcast(__p: *mut std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) -> *mut std_atomic_std_pmr_memory_resource_ptr_  { (derived_ptr!(__p, std_atomic_std_pmr_memory_resource_ptr_, __base) as *mut std_atomic_std_pmr_memory_resource_ptr_ ) } }
impl Upcast<std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__> for std_atomic_std_pmr_memory_resource_ptr_ { unsafe fn upcast(__p: *mut std_atomic_std_pmr_memory_resource_ptr_ ) -> *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) } }
impl Downcast<std_atomic_std_pmr_memory_resource_ptr_> for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { unsafe fn downcast(__p: *mut std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ ) -> *mut std_atomic_std_pmr_memory_resource_ptr_  { (derived_ptr!(__p, std_atomic_std_pmr_memory_resource_ptr_, __base.__base) as *mut std_atomic_std_pmr_memory_resource_ptr_ ) } }
impl Upcast<std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_>
    for std_atomic_std_pmr_memory_resource_ptr_
{
    unsafe fn upcast(
        __p: *mut std_atomic_std_pmr_memory_resource_ptr_,
    ) -> *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
        (base_ptr!(__p, __base.__base.__base)
            as *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_)
    }
}
impl Downcast<std_atomic_std_pmr_memory_resource_ptr_>
    for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_,
    ) -> *mut std_atomic_std_pmr_memory_resource_ptr_ {
        (derived_ptr!(
            __p,
            std_atomic_std_pmr_memory_resource_ptr_,
            __base.__base.__base
        ) as *mut std_atomic_std_pmr_memory_resource_ptr_)
    }
}
impl std_atomic_std_pmr_memory_resource_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: *mut std_pmr_memory_resource) {
        std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::constructor_2_1(&raw mut (*this).__base, LvalueRef::bind(& mut value )) ;
    }
}
impl Default for std_atomic_std_pmr_memory_resource_ptr_ {
    fn default() -> Self {
        unsafe {
            std_atomic_std_pmr_memory_resource_ptr_ { __base : <std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >::default() , }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_pmr_memory_resource {
    pub __vptr: VPtr<std_pmr_memory_resource_VTable>,
}
pub struct std_pmr_memory_resource_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_pmr_memory_resource, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_pmr_memory_resource),
    pub __destroy: unsafe fn(*mut std_pmr_memory_resource),
    pub do_allocate:
        unsafe fn(LvalueRef<std_pmr_memory_resource>, usize, usize) -> *mut ::libc::c_void,
    pub do_deallocate:
        unsafe fn(LvalueRef<std_pmr_memory_resource>, *mut ::libc::c_void, usize, usize),
    pub do_is_equal: unsafe fn(
        LvalueRef<Const<std_pmr_memory_resource>>,
        LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool,
}
impl std_pmr_memory_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr_memory_resource>(c"NSt3pmr15memory_resourceE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        do_allocate: |__this, __a0, __a1| pure_virtual_call(),
        do_deallocate: |__this, __a0, __a1, __a2| pure_virtual_call(),
        do_is_equal: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn do_allocate_virtual(
        this: LvalueRef<std_pmr_memory_resource>,
        __a0: usize,
        __a1: usize,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std_pmr_memory_resource))
            .__vptr
            .get()
            .do_allocate;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_deallocate_virtual(
        this: LvalueRef<std_pmr_memory_resource>,
        __a0: *mut ::libc::c_void,
        __a1: usize,
        __a2: usize,
    ) {
        let __f = (*(this.as_ptr() as *mut std_pmr_memory_resource))
            .__vptr
            .get()
            .do_deallocate;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr_memory_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_pmr_memory_resource))
            .__vptr
            .get()
            .do_is_equal;
        __f(this, __a0)
    }
}
impl Polymorphic for std_pmr_memory_resource {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_pmr_memory_resource) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_pmr_memory_resource {
    unsafe fn delete_virtual(__p: *mut std_pmr_memory_resource) {
        let __p = (__p as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_pmr_memory_resource {
    unsafe fn destroy_virtual(this: LvalueRef<std_pmr_memory_resource>) {
        let __p = (this.as_ptr() as *mut std_pmr_memory_resource);
        let __p = (__p as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_pmr_memory_resource {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_pmr_memory_resource>>) {
        let _a0 = (_a0.as_ptr() as *const std_pmr_memory_resource);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    pub unsafe fn allocate(
        this: LvalueRef<Self>,
        mut bytes: usize,
        mut alignment: usize,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std_pmr_memory_resource);
        return std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind(this),
            bytes,
            alignment,
        );
    }
    pub unsafe fn deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut ::libc::c_void,
        mut bytes: usize,
        mut alignment: usize,
    ) {
        let this = (this.as_ptr() as *mut std_pmr_memory_resource);
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind(this),
            memory,
            bytes,
            alignment,
        );
    }
    pub unsafe fn is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_pmr_memory_resource);
        let other = (other.as_ptr() as *const std_pmr_memory_resource);
        return std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
}
impl Destructible for std_pmr_memory_resource {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_pmr_memory_resource);
        (&raw mut (*this).__vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn operator_eq_102(
    a: LvalueRef<Const<std_pmr_memory_resource>>,
    b: LvalueRef<Const<std_pmr_memory_resource>>,
) -> bool {
    let a = (a.as_ptr() as *const std_pmr_memory_resource);
    let b = (b.as_ptr() as *const std_pmr_memory_resource);
    return ((a) == (b))
        || (std_pmr_memory_resource::is_equal(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_pmr___cpp2rust_new_delete_resource {
    pub __base: std_pmr_memory_resource,
}
impl std_pmr___cpp2rust_new_delete_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr___cpp2rust_new_delete_resource>(
            c"NSt3pmr30__cpp2rust_new_delete_resourceE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_pmr___cpp2rust_new_delete_resource, __base)
                as *mut std_pmr___cpp2rust_new_delete_resource);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr___cpp2rust_new_delete_resource>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return (base_ptr!(__p, __base) as *mut std_pmr_memory_resource).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr___cpp2rust_new_delete_resource, __base)
                as *mut std_pmr___cpp2rust_new_delete_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr___cpp2rust_new_delete_resource, __base)
                as *mut std_pmr___cpp2rust_new_delete_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| unsafe {
            std_pmr___cpp2rust_new_delete_resource::do_allocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr___cpp2rust_new_delete_resource,
                        __base
                    ) as *mut std_pmr___cpp2rust_new_delete_resource),
                ),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| unsafe {
            std_pmr___cpp2rust_new_delete_resource::do_deallocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr___cpp2rust_new_delete_resource,
                        __base
                    ) as *mut std_pmr___cpp2rust_new_delete_resource),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| unsafe {
            std_pmr___cpp2rust_new_delete_resource::do_is_equal(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_pmr_memory_resource),
                        std_pmr___cpp2rust_new_delete_resource,
                        __base
                    ) as *const std_pmr___cpp2rust_new_delete_resource),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn do_allocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>,
        __a0: usize,
        __a1: usize,
    ) -> *mut ::libc::c_void {
        std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn do_deallocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>,
        __a0: *mut ::libc::c_void,
        __a1: usize,
        __a2: usize,
    ) {
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr___cpp2rust_new_delete_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std_pmr___cpp2rust_new_delete_resource),
                    __base
                ) as *const std_pmr_memory_resource),
            ),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for std_pmr___cpp2rust_new_delete_resource {
    unsafe fn upcast(
        __p: *mut std_pmr___cpp2rust_new_delete_resource,
    ) -> *mut std_pmr_memory_resource {
        (base_ptr!(__p, __base) as *mut std_pmr_memory_resource)
    }
}
impl Downcast<std_pmr___cpp2rust_new_delete_resource> for std_pmr_memory_resource {
    unsafe fn downcast(
        __p: *mut std_pmr_memory_resource,
    ) -> *mut std_pmr___cpp2rust_new_delete_resource {
        (derived_ptr!(__p, std_pmr___cpp2rust_new_delete_resource, __base)
            as *mut std_pmr___cpp2rust_new_delete_resource)
    }
}
impl Polymorphic for std_pmr___cpp2rust_new_delete_resource {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std_pmr___cpp2rust_new_delete_resource,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    unsafe fn delete_virtual(__p: *mut std_pmr___cpp2rust_new_delete_resource) {
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    unsafe fn destroy_virtual(this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>) {
        let __p = (this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource);
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    unsafe fn do_allocate(
        this: LvalueRef<Self>,
        mut bytes: usize,
        mut alignment: usize,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource);
        if ((alignment) > (16_u64 as usize)) {
            return c_aligned_malloc((bytes), ((alignment) as usize));
        }
        return c_malloc((bytes));
    }
    unsafe fn do_deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut ::libc::c_void,
        mut _a1: usize,
        mut alignment: usize,
    ) {
        let this = (this.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource);
        if ((alignment) > (16_u64 as usize)) {
            c_free((memory));
        } else {
            c_free((memory));
        }
    }
    unsafe fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_pmr___cpp2rust_new_delete_resource);
        let other = (other.as_ptr() as *const std_pmr_memory_resource);
        return ((&(*this).__base as *const std_pmr_memory_resource) == (other));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_pmr___cpp2rust_new_delete_resource>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_pmr___cpp2rust_new_delete_resource);
        std_pmr_memory_resource::constructor_2(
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
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<std_pmr___cpp2rust_new_delete_resource>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_pmr___cpp2rust_new_delete_resource);
        std_pmr_memory_resource::constructor_2(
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
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_pmr_memory_resource::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_pmr___cpp2rust_null_resource {
    pub __base: std_pmr_memory_resource,
}
impl std_pmr___cpp2rust_null_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr___cpp2rust_null_resource>(
            c"NSt3pmr24__cpp2rust_null_resourceE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_pmr___cpp2rust_null_resource, __base)
                as *mut std_pmr___cpp2rust_null_resource);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr___cpp2rust_null_resource>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return (base_ptr!(__p, __base) as *mut std_pmr_memory_resource).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr___cpp2rust_null_resource, __base)
                as *mut std_pmr___cpp2rust_null_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr___cpp2rust_null_resource, __base)
                as *mut std_pmr___cpp2rust_null_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| unsafe {
            std_pmr___cpp2rust_null_resource::do_allocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr___cpp2rust_null_resource,
                        __base
                    ) as *mut std_pmr___cpp2rust_null_resource),
                ),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| unsafe {
            std_pmr___cpp2rust_null_resource::do_deallocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr___cpp2rust_null_resource,
                        __base
                    ) as *mut std_pmr___cpp2rust_null_resource),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| unsafe {
            std_pmr___cpp2rust_null_resource::do_is_equal(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_pmr_memory_resource),
                        std_pmr___cpp2rust_null_resource,
                        __base
                    ) as *const std_pmr___cpp2rust_null_resource),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn do_allocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_null_resource>,
        __a0: usize,
        __a1: usize,
    ) -> *mut ::libc::c_void {
        std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr___cpp2rust_null_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn do_deallocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_null_resource>,
        __a0: *mut ::libc::c_void,
        __a1: usize,
        __a2: usize,
    ) {
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr___cpp2rust_null_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr___cpp2rust_null_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std_pmr___cpp2rust_null_resource),
                    __base
                ) as *const std_pmr_memory_resource),
            ),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for std_pmr___cpp2rust_null_resource {
    unsafe fn upcast(__p: *mut std_pmr___cpp2rust_null_resource) -> *mut std_pmr_memory_resource {
        (base_ptr!(__p, __base) as *mut std_pmr_memory_resource)
    }
}
impl Downcast<std_pmr___cpp2rust_null_resource> for std_pmr_memory_resource {
    unsafe fn downcast(__p: *mut std_pmr_memory_resource) -> *mut std_pmr___cpp2rust_null_resource {
        (derived_ptr!(__p, std_pmr___cpp2rust_null_resource, __base)
            as *mut std_pmr___cpp2rust_null_resource)
    }
}
impl Polymorphic for std_pmr___cpp2rust_null_resource {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_pmr___cpp2rust_null_resource) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_pmr___cpp2rust_null_resource {
    unsafe fn delete_virtual(__p: *mut std_pmr___cpp2rust_null_resource) {
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_null_resource {
    unsafe fn destroy_virtual(this: LvalueRef<std_pmr___cpp2rust_null_resource>) {
        let __p = (this.as_ptr() as *mut std_pmr___cpp2rust_null_resource);
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_null_resource {
    unsafe fn do_allocate(
        this: LvalueRef<Self>,
        mut _a0: usize,
        mut _a1: usize,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std_pmr___cpp2rust_null_resource);
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_alloc = Box::leak(Box::new(<std_bad_alloc>::zero_init()));
                std_bad_alloc::constructor_1(__p);
                __p
            },
            "bad_alloc",
            [
                ("St9bad_alloc", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((base_ptr!(__p, __base) as *mut std_exception))
                }),
            ],
        );
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn do_deallocate(
        this: LvalueRef<Self>,
        mut _a0: *mut ::libc::c_void,
        mut _a1: usize,
        mut _a2: usize,
    ) {
        let this = (this.as_ptr() as *mut std_pmr___cpp2rust_null_resource);
    }
    unsafe fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_pmr___cpp2rust_null_resource);
        let other = (other.as_ptr() as *const std_pmr_memory_resource);
        return ((&(*this).__base as *const std_pmr_memory_resource) == (other));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std_pmr___cpp2rust_null_resource>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_pmr___cpp2rust_null_resource);
        std_pmr_memory_resource::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr___cpp2rust_null_resource::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_pmr___cpp2rust_null_resource>) {
        let _a0 = (_a0.as_ptr() as *mut std_pmr___cpp2rust_null_resource);
        std_pmr_memory_resource::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr___cpp2rust_null_resource::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_pmr_memory_resource::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr___cpp2rust_null_resource::__VTABLE_0));
    }
}
pub unsafe fn new_delete_resource_103() -> *mut std_pmr_memory_resource {
    let _noexcept = ::libcc2rs::NoExcept::new();
    resource_104_guard.init_unsafe(|| unsafe {
        let __static: *mut std_pmr_memory_resource = (base_ptr!(
            {
                let __p: *mut std_pmr___cpp2rust_new_delete_resource = Box::leak(Box::new(
                    <std_pmr___cpp2rust_new_delete_resource>::zero_init(),
                ));
                std_pmr___cpp2rust_new_delete_resource::constructor_1(__p);
                __p
            },
            __base
        ) as *mut std_pmr_memory_resource);
        libcc2rs::put_static_value(__static);
        libcc2rs::LazyStatic::get(&raw mut resource_104);
    });
    return (*libcc2rs::LazyStatic::get(&raw mut resource_104));
}
pub unsafe fn null_memory_resource_105() -> *mut std_pmr_memory_resource {
    let _noexcept = ::libcc2rs::NoExcept::new();
    resource_106_guard.init_unsafe(|| unsafe {
        let __static: *mut std_pmr_memory_resource = (base_ptr!(
            {
                let __p: *mut std_pmr___cpp2rust_null_resource =
                    Box::leak(Box::new(<std_pmr___cpp2rust_null_resource>::zero_init()));
                std_pmr___cpp2rust_null_resource::constructor_1(__p);
                __p
            },
            __base
        ) as *mut std_pmr_memory_resource);
        libcc2rs::put_static_value(__static);
        libcc2rs::LazyStatic::get(&raw mut resource_106);
    });
    return (*libcc2rs::LazyStatic::get(&raw mut resource_106));
}
pub unsafe fn __cpp2rust_default_resource_107() -> LvalueRef<std_atomic_std_pmr_memory_resource_ptr_>
{
    &mut **libcc2rs::LazyStatic::get(&raw mut resource_108);
    return LvalueRef::bind(&mut (*&mut **libcc2rs::LazyStatic::get(&raw mut resource_108)));
}
pub unsafe fn get_default_resource_85() -> *mut std_pmr_memory_resource {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::load ( LvalueRef::bind(&raw const ( * ((__cpp2rust_default_resource_107 ( ) ).as_ptr() as *mut std_atomic_std_pmr_memory_resource_ptr_ ) ) . __base . __base ) , (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_100)) , ) ;
}
pub unsafe fn set_default_resource_109(
    mut resource: *mut std_pmr_memory_resource,
) -> *mut std_pmr_memory_resource {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::exchange ( LvalueRef::bind(&raw mut ( * ((__cpp2rust_default_resource_107 ( ) ).as_ptr() as *mut std_atomic_std_pmr_memory_resource_ptr_ ) ) . __base . __base ) , if ( resource ).is_null() { new_delete_resource_103 ( ) } else { resource } , (*libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_100)) , ) ;
}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {}
pub unsafe fn operator_eq_59(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_char_>>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_char_);
    return ({
        let _a: *const std_pmr_memory_resource =
            &(*std_pmr_polymorphic_allocator_char_::resource(LvalueRef::bind(&raw const (*a))));
        let _b: *const std_pmr_memory_resource =
            &(*std_pmr_polymorphic_allocator_char_::resource(LvalueRef::bind(&raw const (*b))));
        operator_eq_102(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
pub unsafe fn operator_eq_61(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
    return ({
        let _a: *const std_pmr_memory_resource =
            &(*std_pmr_polymorphic_allocator_int_::resource(LvalueRef::bind(&raw const (*a))));
        let _b: *const std_pmr_memory_resource =
            &(*std_pmr_polymorphic_allocator_int_::resource(LvalueRef::bind(&raw const (*b))));
        operator_eq_102(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
pub unsafe fn operator_eq_63(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    return ({
        let _a: *const std_pmr_memory_resource  = & ( * std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::resource ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ;
        let _b: *const std_pmr_memory_resource  = & ( * std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::resource ( LvalueRef::bind(&raw const ( * b ) ) , ) ) ;
        operator_eq_102(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
pub unsafe fn operator_eq_67(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ );
    return ({
        let _a: *const std_pmr_memory_resource  = & ( * std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::resource ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ;
        let _b: *const std_pmr_memory_resource  = & ( * std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::resource ( LvalueRef::bind(&raw const ( * b ) ) , ) ) ;
        operator_eq_102(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
pub unsafe fn operator_eq_65(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = (a.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    let b = (b.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
    return ({
        let _a: *const std_pmr_memory_resource =
            &(*std_pmr_polymorphic_allocator_std_pair_const_int__int__::resource(LvalueRef::bind(
                &raw const (*a),
            )));
        let _b: *const std_pmr_memory_resource =
            &(*std_pmr_polymorphic_allocator_std_pair_const_int__int__::resource(LvalueRef::bind(
                &raw const (*b),
            )));
        operator_eq_102(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
static mut resource_104: libcc2rs::LazyStatic<*mut std_pmr_memory_resource> =
    libcc2rs::LazyStatic::new(|| unsafe { libcc2rs::take_static_value() });
static resource_104_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
static mut resource_106: libcc2rs::LazyStatic<*mut std_pmr_memory_resource> =
    libcc2rs::LazyStatic::new(|| unsafe { libcc2rs::take_static_value() });
static resource_106_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
static mut resource_108: libcc2rs::LazyStatic<Box<std_atomic_std_pmr_memory_resource_ptr_>> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let mut __v: Box<std_atomic_std_pmr_memory_resource_ptr_> =
                Box::new(ZeroInitialization::zero_init());
            std_atomic_std_pmr_memory_resource_ptr_::constructor_2(
                &raw mut *__v,
                new_delete_resource_103(),
            );
            __v
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_logic_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_logic_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_logic_error>(c"St11logic_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_logic_error, __base) as *mut std_logic_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_logic_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_logic_error), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_logic_error {
    unsafe fn upcast(__p: *mut std_logic_error) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_logic_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_logic_error {
        (derived_ptr!(__p, std_logic_error, __base) as *mut std_logic_error)
    }
}
impl Polymorphic for std_logic_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_logic_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_logic_error {
    unsafe fn delete_virtual(__p: *mut std_logic_error) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_logic_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_logic_error>) {
        let __p = (this.as_ptr() as *mut std_logic_error);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_logic_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
                (what),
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
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_logic_error);
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_logic_error);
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
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_logic_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace((&mut (*_a0).__what), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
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
                (derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_length_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_length_error, __base.__base) as *mut std_length_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_length_error {
    unsafe fn upcast(__p: *mut std_length_error) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_length_error> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_length_error {
        (derived_ptr!(__p, std_length_error, __base) as *mut std_length_error)
    }
}
impl Upcast<std_exception> for std_length_error {
    unsafe fn upcast(__p: *mut std_length_error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_length_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_length_error {
        (derived_ptr!(__p, std_length_error, __base.__base) as *mut std_length_error)
    }
}
impl Polymorphic for std_length_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_length_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_length_error {
    unsafe fn delete_virtual(__p: *mut std_length_error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_length_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_length_error>) {
        let __p = (this.as_ptr() as *mut std_length_error);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_length_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let _a0 = (_a0.as_ptr() as *const std_length_error);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_length_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_length_error);
        std_logic_error::constructor_5(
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
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_out_of_range>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_out_of_range, __base.__base) as *mut std_out_of_range);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_logic_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_logic_error,
                    __base
                ) as *const std_logic_error),
            ))
        },
    };
}
impl Upcast<std_logic_error> for std_out_of_range {
    unsafe fn upcast(__p: *mut std_out_of_range) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_out_of_range {
        (derived_ptr!(__p, std_out_of_range, __base) as *mut std_out_of_range)
    }
}
impl Upcast<std_exception> for std_out_of_range {
    unsafe fn upcast(__p: *mut std_out_of_range) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_out_of_range> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_out_of_range {
        (derived_ptr!(__p, std_out_of_range, __base.__base) as *mut std_out_of_range)
    }
}
impl Polymorphic for std_out_of_range {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_out_of_range) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_out_of_range {
    unsafe fn delete_virtual(__p: *mut std_out_of_range) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_out_of_range {
    unsafe fn destroy_virtual(this: LvalueRef<std_out_of_range>) {
        let __p = (this.as_ptr() as *mut std_out_of_range);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_out_of_range {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let _a0 = (_a0.as_ptr() as *const std_out_of_range);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_out_of_range::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_out_of_range>) {
        let _a0 = (_a0.as_ptr() as *mut std_out_of_range);
        std_logic_error::constructor_5(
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_runtime_error,
                    __base
                ) as *const std_runtime_error),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_runtime_error), __base)
                as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_runtime_error {
    unsafe fn upcast(__p: *mut std_runtime_error) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_runtime_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_runtime_error {
        (derived_ptr!(__p, std_runtime_error, __base) as *mut std_runtime_error)
    }
}
impl Polymorphic for std_runtime_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_runtime_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = (this.as_ptr() as *mut std_runtime_error);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
                (what),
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
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_runtime_error);
        return ((*this).__what).as_ptr();
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_runtime_error);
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
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_runtime_error);
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace((&mut (*_a0).__what), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
            }
        });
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
            if __type == ::std::any::TypeId::of::<std_error_category>() {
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
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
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
impl Polymorphic for std_error_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_error_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_error_category {
    unsafe fn delete_virtual(__p: *mut std_error_category) {
        let __p = (__p as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    unsafe fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = (this.as_ptr() as *mut std_error_category);
        let __p = (__p as *mut std_error_category);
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
        let this = (this.as_ptr() as *const std_error_category);
        let other = (other.as_ptr() as *const std_error_category);
        return ((this) == (other));
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_error_category);
        let other = (other.as_ptr() as *const std_error_category);
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(this), &(other)));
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
        let category = (category.as_ptr() as *const std_error_category);
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write((category));
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = (this.as_ptr() as *mut std_error_condition);
        let category = (category.as_ptr() as *const std_error_category);
        (*this).value_ = value;
        (*this).category_ = (category);
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_error_condition);
        std_error_condition::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind(((generic_category_110()).as_ptr() as *const std_error_category)),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_error_condition);
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = (this.as_ptr() as *const std_error_condition);
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_error_condition);
        ({
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        });
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_error_condition);
        return (((*this).value_) != (0));
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        unsafe {
            std_error_condition {
                value_: 0,
                category_: ((generic_category_110()).as_ptr() as *const std_error_category),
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
        let category = (category.as_ptr() as *const std_error_category);
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write((category));
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = (this.as_ptr() as *mut std_error_code);
        let category = (category.as_ptr() as *const std_error_category);
        (*this).value_ = value;
        (*this).category_ = (category);
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_error_code);
        std_error_code::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind(((system_category_111()).as_ptr() as *const std_error_category)),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const std_error_code);
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = (this.as_ptr() as *const std_error_code);
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = (this.as_ptr() as *const std_error_code);
        return ({
            let _code: i32 = (*this).value_;
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                _code,
            )
        });
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr() as *const std_error_code);
        ({
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        });
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_error_code);
        return (((*this).value_) != (0));
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_111()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_112(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = (a.as_ptr() as *const std_error_condition);
    let b = (b.as_ptr() as *const std_error_condition);
    return ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            ((std_error_condition::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category);
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_condition::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_condition::value(LvalueRef::bind(&raw const (*b)))));
}
impl std_error_category {
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = (this.as_ptr() as *const std_error_category);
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
        let this = (this.as_ptr() as *const std_error_category);
        let condition = (condition.as_ptr() as *const std_error_condition);
        return {
            temporary!(__tmp_19: std_error_condition = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_19 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_112(LvalueRef::bind(&mut __tmp_19), LvalueRef::bind(condition))
            })
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = (this.as_ptr() as *const std_error_category);
        let code = (code.as_ptr() as *const std_error_code);
        return (std_error_category::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(
                ((std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category),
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
            let __p = (derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return (base_ptr!(__p, __base) as *mut std_error_category).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_generic_category::name(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_error_category),
                    std___cpp2rust_generic_category,
                    __base
                ) as *const std___cpp2rust_generic_category),
            ))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_generic_category,
                        __base
                    ) as *const std___cpp2rust_generic_category),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_generic_category),
                __base
            ) as *const std_error_category),
        ))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_generic_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
            __a1,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_generic_category {
    unsafe fn upcast(__p: *mut std___cpp2rust_generic_category) -> *mut std_error_category {
        (base_ptr!(__p, __base) as *mut std_error_category)
    }
}
impl Downcast<std___cpp2rust_generic_category> for std_error_category {
    unsafe fn downcast(__p: *mut std_error_category) -> *mut std___cpp2rust_generic_category {
        (derived_ptr!(__p, std___cpp2rust_generic_category, __base)
            as *mut std___cpp2rust_generic_category)
    }
}
impl Polymorphic for std___cpp2rust_generic_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_generic_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_generic_category) {
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_generic_category);
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std___cpp2rust_generic_category);
        return c"generic".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = (this.as_ptr() as *const std___cpp2rust_generic_category);
        __return.write({
            let mut __tmp_20 = { (libc::strerror((code))).cast_const() };
            std::slice::from_raw_parts(
                (__tmp_20),
                (0..).take_while(|&i| *(__tmp_20).add(i) != 0).count() + 1,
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
            let __p = (derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return (base_ptr!(__p, __base) as *mut std_error_category).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_system_category::name(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_error_category),
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
            ))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_system_category,
                        __base
                    ) as *const std___cpp2rust_system_category),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_error_category),
                        std___cpp2rust_system_category,
                        __base
                    ) as *const std___cpp2rust_system_category),
                ),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind((__this.as_ptr() as *const std_error_category)),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(
            (base_ptr!(
                (this.as_ptr() as *const std___cpp2rust_system_category),
                __base
            ) as *const std_error_category),
        ))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_system_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std___cpp2rust_system_category),
                    __base
                ) as *const std_error_category),
            ),
            __a0,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_system_category {
    unsafe fn upcast(__p: *mut std___cpp2rust_system_category) -> *mut std_error_category {
        (base_ptr!(__p, __base) as *mut std_error_category)
    }
}
impl Downcast<std___cpp2rust_system_category> for std_error_category {
    unsafe fn downcast(__p: *mut std_error_category) -> *mut std___cpp2rust_system_category {
        (derived_ptr!(__p, std___cpp2rust_system_category, __base)
            as *mut std___cpp2rust_system_category)
    }
}
impl Polymorphic for std___cpp2rust_system_category {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_system_category) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_system_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_system_category) {
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_system_category);
        let __p = (base_ptr!(__p, __base) as *mut std_error_category);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std___cpp2rust_system_category);
        return c"system".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = (this.as_ptr() as *const std___cpp2rust_system_category);
        __return.write({
            let mut __tmp_21 = { (libc::strerror((code))).cast_const() };
            std::slice::from_raw_parts(
                (__tmp_21),
                (0..).take_while(|&i| *(__tmp_21).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = (this.as_ptr() as *const std___cpp2rust_system_category);
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(
                &raw mut __v,
                code,
                LvalueRef::bind(((generic_category_110()).as_ptr() as *const std_error_category)),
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
pub unsafe fn generic_category_110() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_113);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_113)).__base);
}
pub unsafe fn system_category_111() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_114);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_114)).__base);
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
                (derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base.__base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_runtime_error,
                    __base
                ) as *const std_runtime_error),
            ))
        },
    };
}
impl Upcast<std_runtime_error> for std_system_error {
    unsafe fn upcast(__p: *mut std_system_error) -> *mut std_runtime_error {
        (base_ptr!(__p, __base) as *mut std_runtime_error)
    }
}
impl Downcast<std_system_error> for std_runtime_error {
    unsafe fn downcast(__p: *mut std_runtime_error) -> *mut std_system_error {
        (derived_ptr!(__p, std_system_error, __base) as *mut std_system_error)
    }
}
impl Upcast<std_exception> for std_system_error {
    unsafe fn upcast(__p: *mut std_system_error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_system_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_system_error {
        (derived_ptr!(__p, std_system_error, __base.__base) as *mut std_system_error)
    }
}
impl Polymorphic for std_system_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_system_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_system_error {
    unsafe fn delete_virtual(__p: *mut std_system_error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = (this.as_ptr() as *mut std_system_error);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_error_code) {
        {
            temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_22,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_22,)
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
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        {
            temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_23: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_23 = {
                        let mut __s = ({
                            let mut __tmp2 = ((*what).clone());
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                (c": ".as_ptr()),
                                (0..).position(|i| *(c": ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        });
                        __s.append_chars(
                            (*temporary!(
                                __tmp_24,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_24,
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
            temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_25 = std::slice::from_raw_parts(
                        (what),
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
        let category = (category.as_ptr() as *const std_error_category);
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
        let category = (category.as_ptr() as *const std_error_category);
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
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
        let category = (category.as_ptr() as *const std_error_category);
        {
            temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_26 = std::slice::from_raw_parts(
                        (what),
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
        let this = (this.as_ptr() as *const std_system_error);
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_system_error);
        std_runtime_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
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
        let _a0 = (_a0.as_ptr() as *mut std_system_error);
        std_runtime_error::constructor_5(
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
static mut category_113: libcc2rs::LazyStatic<std___cpp2rust_generic_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_113,
                )))
            });
            __static
        }
    });
static mut category_114: libcc2rs::LazyStatic<std___cpp2rust_system_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_114,
                )))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_link {
    pub next: *mut std___cpp2rust_list_link,
    pub previous: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_list_link {
                next: std::ptr::null_mut(),
                previous: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args: *const [ libc::c_char ; 47] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); (&raw mut (*this).__base).write(<std___cpp2rust_list_link >::default() ); std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______const_char__ref_arr47arr ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , args , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); let args = (args.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); (&raw mut (*this).__base).write(<std___cpp2rust_list_link >::default() ); std___cpp2rust_using_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::make_1_class_std_pmr_polymorphic_allocator_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( args ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    pub __base: std___cpp2rust_list_link,
    pub value: std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn upcast(__p: *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) -> *mut std___cpp2rust_list_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_list_link ) } }
impl Downcast<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> for std___cpp2rust_list_link { unsafe fn downcast(__p: *mut std___cpp2rust_list_link ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___  { (derived_ptr!(__p, std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) } }
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(&raw mut (*this).value, LvalueRef::bind(& ( * _a0 ) . value )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(&raw mut (*this).value, RvalueRef::bind(& mut ( * _a0 ) . value )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        let args = (args.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__const_int_ref ( LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( args ) , ) );
    }
}
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: RvalueRef<i32>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( args ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_node_int_ {
    pub __base: std___cpp2rust_list_link,
    pub value: i32,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_int_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_list_node_int_) -> *mut std___cpp2rust_list_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_list_link)
    }
}
impl Downcast<std___cpp2rust_list_node_int_> for std___cpp2rust_list_link {
    unsafe fn downcast(__p: *mut std___cpp2rust_list_link) -> *mut std___cpp2rust_list_node_int_ {
        (derived_ptr!(__p, std___cpp2rust_list_node_int_, __base)
            as *mut std___cpp2rust_list_node_int_)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_
{
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link , ) { (&raw mut (*this).__link_).write(link ); } }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_ { type DifferenceType = isize ; type ValueType = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Pointer = *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Reference = LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_
{
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____true_ { type DifferenceType = isize ; type ValueType = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Pointer = *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type Reference = LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_115(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { end_ : *mut std___cpp2rust_list_link , size_ : usize , allocator_ : std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , }
impl std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); (&raw mut (*this).end_).write((Box::leak(Box::<std___cpp2rust_list_link >::new(<std___cpp2rust_list_link >::default() )) as *mut std___cpp2rust_list_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(( * allocator ) ); std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn front_36 ( this: LvalueRef<Self> , ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * ( * this ) . end_ ) . next , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) ) . value ) ;
} pub unsafe fn back_38 ( this: LvalueRef<Self> , ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * ( * this ) . end_ ) . previous , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) ) . value ) ;
} pub unsafe fn push_back_44 ( this: LvalueRef<Self> , value: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let value = (value.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); ( { let _next: *mut std___cpp2rust_list_link  = ( * this ) . end_ ; let _link: *mut std___cpp2rust_list_link  = (base_ptr!(std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__new_75_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) , __base) as *mut std___cpp2rust_list_link ) ; std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__link ( LvalueRef::bind(this ) , _next , _link , ) } ) ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let mut link : *mut std___cpp2rust_list_link = ( * ( * this ) . end_ ) . next ;
;
;
'loop_: while ( ( link ) != ( ( * this ) . end_ ) ) { let mut next : *mut std___cpp2rust_list_link = ( * link ) . next ;
;
;
std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__delete ( LvalueRef::bind(this ) , (derived_ptr!(link , std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___, __base) as *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ) , ) ;
link = next ;
} std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__reset ( LvalueRef::bind(this ) , ) ;
} unsafe fn __delete ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); __cpp2rust_delete_37 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); ( * ( * this ) . end_ ) . next = ( * this ) . end_ ;
( * ( * this ) . end_ ) . previous = ( * this ) . end_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __link ( this: LvalueRef<Self> , mut next : *mut std___cpp2rust_list_link , mut link : *mut std___cpp2rust_list_link , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); ( * link ) . next = next ;
( * link ) . previous = ( * next ) . previous ;
( * ( * next ) . previous ) . next = link ;
( * next ) . previous = link ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_  = ZeroInitialization::zero_init(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____false_::constructor_2(&raw mut __v, link ) ;
__v } ;
} pub unsafe fn emplace_back_46_const_char__ref_arr47arr ( this: LvalueRef<Self> , args : *const [ libc::c_char ; 47] , ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); ( { let _next: *mut std___cpp2rust_list_link  = ( * this ) . end_ ; let _link: *mut std___cpp2rust_list_link  = (base_ptr!(std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__new_75_const_char__ref_arr47arr ( LvalueRef::bind(this ) , args , ) , __base) as *mut std___cpp2rust_list_link ) ; std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::__link ( LvalueRef::bind(this ) , _next , _link , ) } ) ;
return LvalueRef ::bind ( ((std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::back_38 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
} unsafe fn __new_75_const_char__ref_arr47arr ( this: LvalueRef<Self> , args : *const [ libc::c_char ; 47] , ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); return __cpp2rust_new_node_17 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , args , ) ;
} unsafe fn __new_75_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____ref ( this: LvalueRef<Self> , args: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args = (args.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); return __cpp2rust_new_node_18 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} }
impl Destructible for std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . end_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_list_int__std_pmr_polymorphic_allocator_int__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: std_pmr_polymorphic_allocator_int_,
}
impl std_list_int__std_pmr_polymorphic_allocator_int__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write((*allocator));
        std_list_int__std_pmr_polymorphic_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let values = (values.as_ptr() as *mut CxxInitializerList<i32>);
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write((*allocator));
        std_list_int__std_pmr_polymorphic_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_27: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_27 = std_list_int__std_pmr_polymorphic_allocator_int__::end_22(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                let _first: *const i32 = (*values).begin();
                let _last: *const i32 = (*values).end();
                std_list_int__std_pmr_polymorphic_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(this),
                    _position,
                    _first,
                    _last,
                )
            })
        };
    }
    pub unsafe fn get_allocator(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_int_ {
        let this = (this.as_ptr() as *const std_list_int__std_pmr_polymorphic_allocator_int__);
        return (*this).allocator_;
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_list_int__std_pmr_polymorphic_allocator_int__);
        return (*this).size_;
    }
    pub unsafe fn push_back_44(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        let value = (value.as_ptr() as *const i32);
        ({
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link = (base_ptr!(
                std_list_int__std_pmr_polymorphic_allocator_int__::__new_75_const_int_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link);
            std_list_int__std_pmr_polymorphic_allocator_int__::__link(
                LvalueRef::bind(this),
                _next,
                _link,
            )
        });
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        let value = (value.as_ptr() as *mut i32);
        ({
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link = (base_ptr!(
                std_list_int__std_pmr_polymorphic_allocator_int__::__new_75_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link);
            std_list_int__std_pmr_polymorphic_allocator_int__::__link(
                LvalueRef::bind(this),
                _next,
                _link,
            )
        });
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while ((link) != ((*this).end_)) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_int__std_pmr_polymorphic_allocator_int__::__delete(
                LvalueRef::bind(this),
                (derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
                    as *mut std___cpp2rust_list_node_int_),
            );
            link = next;
        }
        std_list_int__std_pmr_polymorphic_allocator_int__::__reset(LvalueRef::bind(this));
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_int_) {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        __cpp2rust_delete_49(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_int__std_pmr_polymorphic_allocator_int__>,
    ) {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        let other = (other.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        if ({
            let _a: *const std_pmr_polymorphic_allocator_int_ = &(*this).allocator_;
            let _b: *const std_pmr_polymorphic_allocator_int_ = &(*other).allocator_;
            __cpp2rust_same_allocator_60(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            swap(
                (&mut (*this).end_).bind_lvalue(),
                (&mut (*other).end_).bind_lvalue(),
            );
            swap(
                ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let mut position: std___cpp2rust_list_iterator_int__false_ =
                std_list_int__std_pmr_polymorphic_allocator_int__::begin_19(LvalueRef::bind(
                    &raw mut (*other),
                ));
            'loop_: while {
                temporary!(__tmp_28: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                !({
                    let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                    temporary!(
                        __tmp_28 = std_list_int__std_pmr_polymorphic_allocator_int__::end_22(
                            LvalueRef::bind(&raw mut (*other)),
                        )
                    );
                    operator_eq_115(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_28))
                })
            } {
                'for_body: {
                    std_list_int__std_pmr_polymorphic_allocator_int__::push_back_45(
                        LvalueRef::bind(this),
                        RvalueRef::bind(
                            &mut (*((std___cpp2rust_list_iterator_int__false_::operator_deref(
                                LvalueRef::bind(&raw const position),
                            ))
                            .as_ptr() as *mut i32)),
                        ),
                    );
                }
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut position,
                ));
            }
        }
        std_list_int__std_pmr_polymorphic_allocator_int__::clear(LvalueRef::bind(
            &raw mut (*other),
        ));
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    pub unsafe fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while ((first) != (last)) {
            ({
                let _link: *mut std___cpp2rust_list_link = (base_ptr!(
                    std_list_int__std_pmr_polymorphic_allocator_int__::__new_75_const_int_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(&(*first)),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link);
                std_list_int__std_pmr_polymorphic_allocator_int__::__link(
                    LvalueRef::bind(this),
                    position.__link_,
                    _link,
                )
            });
            first.prefix_inc();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    unsafe fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        let args = (args.as_ptr() as *const i32);
        return __cpp2rust_new_node_26(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
    unsafe fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        let args = (args.as_ptr() as *mut i32);
        return __cpp2rust_new_node_27(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
}
impl Destructible for std_list_int__std_pmr_polymorphic_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        std_list_int__std_pmr_polymorphic_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl MoveAssignable for std_list_int__std_pmr_polymorphic_allocator_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_pmr_polymorphic_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_pmr_polymorphic_allocator_int__> {
        let this = (this.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        let other = (other.as_ptr() as *mut std_list_int__std_pmr_polymorphic_allocator_int__);
        if ((this) != (other)) {
            std_list_int__std_pmr_polymorphic_allocator_int__::clear(LvalueRef::bind(this));
            if ({
                let _a: *const std_pmr_polymorphic_allocator_int_ = &(*this).allocator_;
                let _b: *const std_pmr_polymorphic_allocator_int_ = &(*other).allocator_;
                __cpp2rust_takes_memory_68(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocator: *mut std_pmr_polymorphic_allocator_int_ =
                        &mut (*this).allocator_;
                    let _other: *mut std_pmr_polymorphic_allocator_int_ = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_73(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                });
                swap(
                    (&mut (*this).end_).bind_lvalue(),
                    (&mut (*other).end_).bind_lvalue(),
                );
                swap(
                    ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                    ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                );
            } else {
                std_list_int__std_pmr_polymorphic_allocator_int__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_3_1(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_2: RvalueRef<std___cpp2rust_mapped >, args_3: RvalueRef<i32 >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args_2 = (args_2.as_ptr() as *mut std___cpp2rust_mapped ); let args_3 = (args_3.as_ptr() as *mut i32 ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , ( * args_2 ) , RvalueRef ::bind ( args_3 ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_3_2(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_2: RvalueRef<std___cpp2rust_mapped >, args_3: RvalueRef<i32 >, args_4: *const [ libc::c_char ; 4] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args_2 = (args_2.as_ptr() as *mut std___cpp2rust_mapped ); let args_3 = (args_3.as_ptr() as *mut i32 ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int_const_char__ref_arr4arr ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , ( * args_2 ) , RvalueRef ::bind ( args_3 ) , args_4 , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_3_3(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args_2: RvalueRef<std___cpp2rust_mapped >, args_3: RvalueRef<i32 >, args_4: *const [ libc::c_char ; 6] , ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args_2 = (args_2.as_ptr() as *mut std___cpp2rust_mapped ); let args_3 = (args_3.as_ptr() as *mut i32 ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________int_const_char__ref_arr6arr ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , ( * args_2 ) , RvalueRef ::bind ( args_3 ) , args_4 , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_3_4(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: RvalueRef<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args = (args.as_ptr() as *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_5_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( args ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_3_5(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, args: LvalueRef<Const<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); let args = (args.as_ptr() as *const (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); std___cpp2rust_using_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::make_3_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char________const_int_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( args ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (
        i32,
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) } }
impl std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& ( * _a0 ) . value ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: LvalueRef<Const<i32>>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        let args = (args.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__const_int_ref ( LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( args ) , ) );
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
        args: RvalueRef<i32>,
    ) {
        let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(std___cpp2rust_using_allocator_int_::make_1_class_std_pmr_polymorphic_allocator_int__int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( args ) , ) );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_int_ {
    pub __base: std___cpp2rust_tree_link,
    pub value: i32,
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_int_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_int_) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_int_> for std___cpp2rust_tree_link {
    unsafe fn downcast(__p: *mut std___cpp2rust_tree_link) -> *mut std___cpp2rust_tree_node_int_ {
        (derived_ptr!(__p, std___cpp2rust_tree_node_int_, __base)
            as *mut std___cpp2rust_tree_node_int_)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        args_2: RvalueRef<std___cpp2rust_mapped>,
        args_3: LvalueRef<Const<i32>>,
    ) {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        let args_2 = (args_2.as_ptr() as *mut std___cpp2rust_mapped);
        let args_3 = (args_3.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        std___cpp2rust_using_allocator_std_pair_const_int__int__::make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_ref ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , ( * args_2 ) , LvalueRef ::bind ( args_3 ) , ) ;
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        args: LvalueRef<Const<(i32, i32)>>,
    ) {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        let args = (args.as_ptr() as *const (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        std___cpp2rust_using_allocator_std_pair_const_int__int__::make_3_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_int ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( args ) , ) ;
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_3_3(
        this: *mut Self,
        mut _a0: std_allocator_arg_t,
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
        args: RvalueRef<(i32, i32)>,
    ) {
        let allocator =
            (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        let args = (args.as_ptr() as *mut (i32, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        std___cpp2rust_using_allocator_std_pair_const_int__int__::make_5_class_std_pmr_polymorphic_allocator_struct_std_pair_const_int__int____const_int_int ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( args ) , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (i32, i32),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_int__int__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_int__int__> for std___cpp2rust_tree_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__)
    }
}
pub unsafe fn __cpp2rust_tree_next_116(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).right)) {
        link = parent;
        parent = (*parent).parent;
    }
    return if (((*link).right) != (parent)) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_117(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while ((link) == ((*parent).left)) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_118(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if ((parent) == (header)) {
        (*header).parent = to;
    } else if ((from) == ((*parent).left)) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_119(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_118(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_120(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_118(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_121(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if ((parent) == (header)) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if ((parent) == ((*header).left)) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if ((parent) == ((*header).right)) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = ((parent) == ((*grandparent).left));
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if ((link) == ((*parent).right)) {
                __cpp2rust_tree_rotate_left_119(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_120(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_120(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_119(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) ) . value as *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_116 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_116 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { type DifferenceType = isize ; type ValueType = (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ; type Pointer = *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ; type Reference = LvalueRef<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ { type DifferenceType = isize ; type ValueType = (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ; type Pointer = *const (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ; type Reference = LvalueRef<Const<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_);
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_int_, __base)
                as *mut std___cpp2rust_tree_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_);
        (*this).__link_ = __cpp2rust_tree_next_116((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_);
        let mut old: std___cpp2rust_tree_iterator_int__true_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_116((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_int__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (i32, i32) {
        let this =
            (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_int__int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
            .value as *mut (i32, i32));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (*this).__link_ = __cpp2rust_tree_next_116((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = (*this);
        (*this).__link_ = __cpp2rust_tree_next_116((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = (other.as_ptr()
            as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_122(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_123(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_124(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ { header_ : *mut std___cpp2rust_tree_link , size_ : usize , compare_ : std_less_int_ , allocator_ : std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , }
impl std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ { pub unsafe fn constructor_3(this: *mut Self, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(( * allocator ) ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(__cpp2rust_copied_54 ( LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(( * other ) . allocator_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_38 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool) , value: RvalueRef<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let value = (value.as_ptr() as *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32 ) ) , ) ), (false )) ) ;
return ;
;
} __return .write ( ((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__new_75_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__attach ( LvalueRef::bind(this ) , parent , _node , ) } ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); __cpp2rust_delete_39 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); if ( { let _a: *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = & ( * this ) . allocator_ ; let _b: *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_62 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_29: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_  = & position ; temporary!(__tmp_29 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_122 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_29 ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_30: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_30 = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__new_75_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_117 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_121 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); { return { temporary!(__tmp_31: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_31, std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_31 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__new_75_const_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_19 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int_const_char__ref_arr4arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2 : *const [ libc::c_char ; 4] , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_20 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , args_2 , ) ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_int_const_char__ref_arr6arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2 : *const [ libc::c_char ; 6] , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut i32 ); return __cpp2rust_new_node_21 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , args_2 , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let args = (args.as_ptr() as *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ); return __cpp2rust_new_node_22 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char______ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let args = (args.as_ptr() as *const (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ); return __cpp2rust_new_node_29 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = & mut ( * this ) . allocator_ ; let _other: *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_80 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = & ( * this ) . allocator_ ; let _b: *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_70 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = & mut ( * this ) . allocator_ ; let _other: *mut std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_75 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: std_pmr_polymorphic_allocator_int_,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<i32> >, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_int_ >>, ) { let values = (values.as_ptr() as *mut CxxInitializerList<i32> ); let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_int_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(( * allocator ) ); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const i32  = (( * values ) ).begin() ; let _last: *const i32  = (( * values ) ).end() ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::insert_42_const_int_ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(__cpp2rust_copied_56 ( LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(( * other ) . allocator_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); __cpp2rust_delete_45 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); if ( { let _a: *const std_pmr_polymorphic_allocator_int_  = & ( * this ) . allocator_ ; let _b: *const std_pmr_polymorphic_allocator_int_  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_60 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_32: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_int__true_  = & position ; temporary!(__tmp_32 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_123 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_32 ) , ) } ) ) } { 'for_body: { ( { let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__new_75_int ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const i32 ) )  as *mut i32) ) ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_117 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_121 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); { return { temporary!(__tmp_33: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_33, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_33 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *mut std___cpp2rust_tree_node_int_ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_int_ptr_0 ( this: LvalueRef<Self> , mut first : *const i32 , mut last : *const i32 , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); 'loop_: while ( ( first ) != ( last ) ) { ( { let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) ;
first .prefix_inc() ;
} } unsafe fn __new_75_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_int_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); let args = (args.as_ptr() as *const i32 ); return __cpp2rust_new_node_24 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_int_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); let args = (args.as_ptr() as *mut i32 ); return __cpp2rust_new_node_32 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut std_pmr_polymorphic_allocator_int_  = & mut ( * this ) . allocator_ ; let _other: *const std_pmr_polymorphic_allocator_int_  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_82 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const std_pmr_polymorphic_allocator_int_  = & ( * this ) . allocator_ ; let _b: *const std_pmr_polymorphic_allocator_int_  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_68 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut std_pmr_polymorphic_allocator_int_  = & mut ( * this ) . allocator_ ; let _other: *mut std_pmr_polymorphic_allocator_int_  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_73 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: std_pmr_polymorphic_allocator_std_pair_const_int__int__,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ { pub unsafe fn constructor_3(this: *mut Self, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(( * allocator ) ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(__cpp2rust_copied_55 ( LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(( * other ) . allocator_ ); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__lower_bound_79_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); __cpp2rust_delete_51 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); if ( { let _a: *const std_pmr_polymorphic_allocator_std_pair_const_int__int__  = & ( * this ) . allocator_ ; let _b: *const std_pmr_polymorphic_allocator_std_pair_const_int__int__  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_64 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_34: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_34 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_124 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_34 ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_35: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_35 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_117 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_121 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 ) ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); { return { temporary!(__tmp_36: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_36, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_36 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__new_75_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const i32 ); return __cpp2rust_new_node_28 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *const (i32, i32) ); return __cpp2rust_new_node_30 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); let args = (args.as_ptr() as *mut (i32, i32) ); return __cpp2rust_new_node_31 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); let key = (key.as_ptr() as *const i32 ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut std_pmr_polymorphic_allocator_std_pair_const_int__int__  = & mut ( * this ) . allocator_ ; let _other: *const std_pmr_polymorphic_allocator_std_pair_const_int__int__  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_81 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const std_pmr_polymorphic_allocator_std_pair_const_int__int__  = & ( * this ) . allocator_ ; let _b: *const std_pmr_polymorphic_allocator_std_pair_const_int__int__  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_71 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut std_pmr_polymorphic_allocator_std_pair_const_int__int__  = & mut ( * this ) . allocator_ ; let _other: *mut std_pmr_polymorphic_allocator_std_pair_const_int__int__  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_76 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______value_compare
{
    compare_: std_less_int_,
}
impl std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______value_compare { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_> for std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { unsafe fn upcast(__p: *mut std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ) } }
impl Downcast<std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____> for std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_ ) -> *mut std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____  { (derived_ptr!(__p, std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____, __base) as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ) } }
impl std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); let key = (key.as_ptr() as *mut i32 ); return LvalueRef ::bind ( { temporary!(__tmp_37: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_37, std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_37 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_7(this: *mut Self, __a0: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >>, ) { let __a0 = (__a0.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::constructor_3(&raw mut (*this).__base, LvalueRef::bind(__a0 )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn emplace_7_int_const_char__ref_arr4arr_0 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool) , key: RvalueRef<i32 >, value : *const [ libc::c_char ; 4] , ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); let key = (key.as_ptr() as *mut i32 ); std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::__try_emplace_12_int_const_char__ref_arr4arr ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , value , ) ;
return ;
;
} pub unsafe fn try_emplace_9_const_char__ref_arr6arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool) , key: RvalueRef<i32 >, args : *const [ libc::c_char ; 6] , ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); let key = (key.as_ptr() as *mut i32 ); std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::__try_emplace_12_int_const_char__ref_arr6arr ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , args , ) ;
return ;
;
} pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool) , key: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); let key = (key.as_ptr() as *mut i32 ); std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::__try_emplace_12_int ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_int ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool) , key: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); let key = (key.as_ptr() as *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_38: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = ( { temporary!(__tmp_38 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_38 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} unsafe fn __try_emplace_12_int_const_char__ref_arr4arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool) , key: RvalueRef<i32 >, args : *const [ libc::c_char ; 4] , ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); let key = (key.as_ptr() as *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_39: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = ( { temporary!(__tmp_39 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__new_75_struct_std___cpp2rust_mapped_int_const_char__ref_arr4arr ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_39 ) , RvalueRef ::bind ( key ) , args , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} unsafe fn __try_emplace_12_int_const_char__ref_arr6arr ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool) , key: RvalueRef<i32 >, args : *const [ libc::c_char ; 6] , ) { let this = (this.as_ptr() as *mut std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ); let key = (key.as_ptr() as *mut i32 ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_40: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____  = ( { temporary!(__tmp_40 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__new_75_struct_std___cpp2rust_mapped_int_const_char__ref_arr6arr ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_40 ) , RvalueRef ::bind ( key ) , args , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____value_compare
{
    compare_: std_less_int_,
}
impl std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____value_compare { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ , }
impl Upcast<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_> for std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ { unsafe fn upcast(__p: *mut std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ ) -> *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ) } }
impl Downcast<std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___> for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_ ) -> *mut std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___  { (derived_ptr!(__p, std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___, __base) as *mut std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ ) } }
impl std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ {
    pub unsafe fn operator_index_3(
        this: LvalueRef<Self>,
        key: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ );
        let key = (key.as_ptr() as *const i32);
        return LvalueRef::bind({
            temporary!(__tmp_41: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());
            & mut (( * std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_41, std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_41 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ );
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ >,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ );
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        __a0: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_int__int__>>,
    ) {
        let __a0 =
            (__a0.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_int__int__);
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::constructor_3(&raw mut (*this).__base, LvalueRef::bind(__a0 )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn try_emplace_8(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ );
        let key = (key.as_ptr() as *const i32);
        std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___::__try_emplace_12_const_int_ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
        return;
    }
    unsafe fn __try_emplace_12_const_int_ref(
        this: LvalueRef<Self>,
        __return: *mut (
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
            bool,
        ),
        key: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr() as *mut std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ );
        let key = (key.as_ptr() as *const i32);
        let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
        if (parent).is_null() {
            __return .write ( ((std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
            return;
        }
        __return .write ( { temporary!(__tmp_42: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( { temporary!(__tmp_42 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_42 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
        return;
    }
}
pub unsafe fn __cpp2rust_check_thread_125(mut error: i32) {
    if ((error) != (0)) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind(
                        ((generic_category_110()).as_ptr() as *const std_error_category),
                    ),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                }),
                ("St9exception", |__p| {
                    Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                }),
            ],
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_adopt_lock_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_mutex {
    mutex_: ::libc::pthread_mutex_t,
}
impl std_mutex {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).mutex_).write(std::mem::zeroed());
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_mutex);
        __cpp2rust_check_thread_125(libc::pthread_mutex_lock(
            (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t),
        ));
    }
    pub unsafe fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = (this.as_ptr() as *mut std_mutex);
        return ((libc::pthread_mutex_trylock(
            (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t),
        )) == (0));
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_mutex);
        libc::pthread_mutex_unlock((&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t));
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_mutex_t {
        let this = (this.as_ptr() as *mut std_mutex);
        return (&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
}
impl Destructible for std_mutex {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_mutex);
        libc::pthread_mutex_destroy((&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_lock_guard_std_mutex_ {
    mutex_: *mut std_mutex,
}
impl std_lock_guard_std_mutex_ {
    pub unsafe fn constructor_1(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = (mutex.as_ptr() as *mut std_mutex);
        (&raw mut (*this).mutex_).write(mutex);
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_lock_guard_std_mutex_);
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
struct std_pmr_monotonic_buffer_resource_Block {
    pub next: *mut std_pmr_monotonic_buffer_resource_Block,
    pub memory: *mut ::libc::c_void,
    pub size: usize,
    pub alignment: usize,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_pmr_monotonic_buffer_resource {
    pub __base: std_pmr_memory_resource,
    buffer_: *mut ::libc::c_void,
    buffer_size_: usize,
    position_: *mut ::libc::c_void,
    available_: usize,
    next_size_: usize,
    initial_size_: usize,
    blocks_: *mut std_pmr_monotonic_buffer_resource_Block,
    upstream_: *mut std_pmr_memory_resource,
}
impl std_pmr_monotonic_buffer_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr_monotonic_buffer_resource>(
            c"NSt3pmr25monotonic_buffer_resourceE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_pmr_monotonic_buffer_resource, __base)
                as *mut std_pmr_monotonic_buffer_resource);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_monotonic_buffer_resource>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return (base_ptr!(__p, __base) as *mut std_pmr_memory_resource).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr_monotonic_buffer_resource, __base)
                as *mut std_pmr_monotonic_buffer_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr_monotonic_buffer_resource, __base)
                as *mut std_pmr_monotonic_buffer_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| unsafe {
            std_pmr_monotonic_buffer_resource::do_allocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr_monotonic_buffer_resource,
                        __base
                    ) as *mut std_pmr_monotonic_buffer_resource),
                ),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| unsafe {
            std_pmr_monotonic_buffer_resource::do_deallocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr_monotonic_buffer_resource,
                        __base
                    ) as *mut std_pmr_monotonic_buffer_resource),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| unsafe {
            std_pmr_monotonic_buffer_resource::do_is_equal(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_pmr_memory_resource),
                        std_pmr_monotonic_buffer_resource,
                        __base
                    ) as *const std_pmr_monotonic_buffer_resource),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn do_allocate_virtual(
        this: LvalueRef<std_pmr_monotonic_buffer_resource>,
        __a0: usize,
        __a1: usize,
    ) -> *mut ::libc::c_void {
        std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn do_deallocate_virtual(
        this: LvalueRef<std_pmr_monotonic_buffer_resource>,
        __a0: *mut ::libc::c_void,
        __a1: usize,
        __a2: usize,
    ) {
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr_monotonic_buffer_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std_pmr_monotonic_buffer_resource),
                    __base
                ) as *const std_pmr_memory_resource),
            ),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for std_pmr_monotonic_buffer_resource {
    unsafe fn upcast(__p: *mut std_pmr_monotonic_buffer_resource) -> *mut std_pmr_memory_resource {
        (base_ptr!(__p, __base) as *mut std_pmr_memory_resource)
    }
}
impl Downcast<std_pmr_monotonic_buffer_resource> for std_pmr_memory_resource {
    unsafe fn downcast(
        __p: *mut std_pmr_memory_resource,
    ) -> *mut std_pmr_monotonic_buffer_resource {
        (derived_ptr!(__p, std_pmr_monotonic_buffer_resource, __base)
            as *mut std_pmr_monotonic_buffer_resource)
    }
}
impl Polymorphic for std_pmr_monotonic_buffer_resource {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_pmr_monotonic_buffer_resource) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_pmr_monotonic_buffer_resource {
    unsafe fn delete_virtual(__p: *mut std_pmr_monotonic_buffer_resource) {
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_pmr_monotonic_buffer_resource {
    unsafe fn destroy_virtual(this: LvalueRef<std_pmr_monotonic_buffer_resource>) {
        let __p = (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource);
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_pmr_monotonic_buffer_resource {
    pub unsafe fn constructor_1(this: *mut Self, mut upstream: *mut std_pmr_memory_resource) {
        std_pmr_monotonic_buffer_resource::constructor_3(
            this,
            std::ptr::null_mut(),
            0_usize,
            upstream,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut initial_size: usize,
        mut upstream: *mut std_pmr_memory_resource,
    ) {
        std_pmr_memory_resource::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr_monotonic_buffer_resource::__VTABLE_0));
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).buffer_size_).write(0_usize);
        (&raw mut (*this).position_).write(std::ptr::null_mut());
        (&raw mut (*this).available_).write(0_usize);
        (&raw mut (*this).next_size_).write(if ((initial_size) == (0_usize)) {
            1_usize
        } else {
            initial_size
        });
        (&raw mut (*this).initial_size_).write((*this).next_size_);
        (&raw mut (*this).blocks_).write(std::ptr::null_mut());
        (&raw mut (*this).upstream_).write(upstream);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut buffer: *mut ::libc::c_void,
        mut size: usize,
        mut upstream: *mut std_pmr_memory_resource,
    ) {
        std_pmr_memory_resource::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr_monotonic_buffer_resource::__VTABLE_0));
        (&raw mut (*this).buffer_).write(buffer);
        (&raw mut (*this).buffer_size_).write(size);
        (&raw mut (*this).position_).write(buffer);
        (&raw mut (*this).available_).write(size);
        (&raw mut (*this).next_size_).write(if ((size) == (0_usize)) {
            128_usize
        } else {
            (size).wrapping_add((size).wrapping_div(2_usize))
        });
        (&raw mut (*this).initial_size_).write((*this).next_size_);
        (&raw mut (*this).blocks_).write(std::ptr::null_mut());
        (&raw mut (*this).upstream_).write(upstream);
    }
    pub unsafe fn constructor_4(this: *mut Self) {
        std_pmr_monotonic_buffer_resource::constructor_1(this, get_default_resource_85());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_5(this: *mut Self, mut initial_size: usize) {
        std_pmr_monotonic_buffer_resource::constructor_2(
            this,
            initial_size,
            get_default_resource_85(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_6(this: *mut Self, mut buffer: *mut ::libc::c_void, mut size: usize) {
        std_pmr_monotonic_buffer_resource::constructor_3(
            this,
            buffer,
            size,
            get_default_resource_85(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn release(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource);
        'loop_: while !(((*this).blocks_).is_null()) {
            let mut next: *mut std_pmr_monotonic_buffer_resource_Block = (*(*this).blocks_).next;
            ({
                let _memory: *mut ::libc::c_void = (*(*this).blocks_).memory;
                let _bytes: usize = (*(*this).blocks_).size;
                let _alignment: usize = (*(*this).blocks_).alignment;
                std_pmr_memory_resource::deallocate(
                    LvalueRef::bind(&raw mut (*(*this).upstream_)),
                    _memory,
                    _bytes,
                    _alignment,
                )
            });
            {
                let __p = (*this).blocks_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).blocks_ = next;
        }
        (*this).position_ = (*this).buffer_;
        (*this).available_ = (*this).buffer_size_;
        (*this).next_size_ = (*this).initial_size_;
    }
    pub unsafe fn upstream_resource(this: LvalueRef<Const<Self>>) -> *mut std_pmr_memory_resource {
        let this = (this.as_ptr() as *const std_pmr_monotonic_buffer_resource);
        return (*this).upstream_;
    }
    unsafe fn do_allocate(
        this: LvalueRef<Self>,
        mut bytes: usize,
        mut alignment: usize,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource);
        if ((bytes) == (0_usize)) {
            bytes = 1_usize;
        }
        let mut padding: usize = std_pmr_monotonic_buffer_resource::__padding(
            LvalueRef::bind((this).cast_const()),
            alignment,
        );
        if (((*this).position_).is_null())
            || (((padding).wrapping_add(bytes)) > ((*this).available_))
        {
            let mut size: usize = if ((bytes) > ((*this).next_size_)) {
                bytes
            } else {
                (*this).next_size_
            };
            let mut block_alignment: usize =
                (if ((alignment) > (::std::mem::align_of::<[u128; 2]>())) {
                    (alignment as u64)
                } else {
                    (::std::mem::align_of::<[u128; 2]>() as u64)
                } as usize);
            size = ((((size).wrapping_add(block_alignment)).wrapping_sub(1_usize))
                .wrapping_div(block_alignment))
            .wrapping_mul(block_alignment);
            let mut memory: *mut ::libc::c_void = std_pmr_memory_resource::allocate(
                LvalueRef::bind(&raw mut (*(*this).upstream_)),
                size,
                block_alignment,
            );
            (*this).blocks_ = (Box::leak(Box::new(std_pmr_monotonic_buffer_resource_Block {
                next: (*this).blocks_,
                memory: memory,
                size: size,
                alignment: block_alignment,
            })) as *mut std_pmr_monotonic_buffer_resource_Block);
            (*this).position_ = memory;
            (*this).available_ = size;
            (*this).next_size_ = (size).wrapping_add((size).wrapping_div(2_usize));
            padding = 0_usize;
        }
        let mut allocated: *mut ::libc::c_void =
            (((*this).position_ as *mut u8).offset((padding) as isize) as *mut ::libc::c_void);
        (*this).position_ =
            ((allocated as *mut u8).offset((bytes) as isize) as *mut ::libc::c_void);
        (*this).available_ = ((*this).available_).wrapping_sub((padding).wrapping_add(bytes));
        return allocated;
    }
    unsafe fn do_deallocate(
        this: LvalueRef<Self>,
        mut _a0: *mut ::libc::c_void,
        mut _a1: usize,
        mut _a2: usize,
    ) {
        let this = (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource);
    }
    unsafe fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_pmr_monotonic_buffer_resource);
        let other = (other.as_ptr() as *const std_pmr_memory_resource);
        return ((&(*this).__base as *const std_pmr_memory_resource) == (other));
    }
    unsafe fn __padding(this: LvalueRef<Const<Self>>, mut alignment: usize) -> usize {
        let this = (this.as_ptr() as *const std_pmr_monotonic_buffer_resource);
        let mut over: usize =
            ((((*this).position_ as usize) as u64).wrapping_rem((alignment as u64)) as usize);
        return if ((over) == (0_usize)) {
            0_usize
        } else {
            (alignment).wrapping_sub(over)
        };
    }
}
impl Destructible for std_pmr_monotonic_buffer_resource {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_pmr_monotonic_buffer_resource);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr_monotonic_buffer_resource::__VTABLE_0));
        std_pmr_monotonic_buffer_resource::release(LvalueRef::bind(this));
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_pmr_pool_options {
    pub max_blocks_per_chunk: usize,
    pub largest_required_pool_block: usize,
}
impl std_pmr_pool_options {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_pmr_pool_options {
    fn default() -> Self {
        unsafe {
            std_pmr_pool_options {
                max_blocks_per_chunk: 0_usize,
                largest_required_pool_block: 0_usize,
            }
        }
    }
}
static mut __max_pools_126: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { 20_usize });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
struct std_pmr_unsynchronized_pool_resource_Chunk {
    pub next: *mut std_pmr_unsynchronized_pool_resource_Chunk,
    pub memory: *mut ::libc::c_void,
    pub size: usize,
    pub alignment: usize,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
struct std_pmr_unsynchronized_pool_resource_Free {
    pub next: *mut std_pmr_unsynchronized_pool_resource_Free,
    pub memory: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
struct std_pmr_unsynchronized_pool_resource_Pool {
    pub chunks: *mut std_pmr_unsynchronized_pool_resource_Chunk,
    pub free: *mut std_pmr_unsynchronized_pool_resource_Free,
    pub position: *mut u8,
    pub left: usize,
    pub next_count: usize,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_pmr_unsynchronized_pool_resource {
    pub __base: std_pmr_memory_resource,
    options_: std_pmr_pool_options,
    upstream_: *mut std_pmr_memory_resource,
    pool_count_: usize,
    pools_: [std_pmr_unsynchronized_pool_resource_Pool; 20],
    large_: *mut std_pmr_unsynchronized_pool_resource_Chunk,
}
impl std_pmr_unsynchronized_pool_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr_unsynchronized_pool_resource>(
            c"NSt3pmr28unsynchronized_pool_resourceE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_pmr_unsynchronized_pool_resource, __base)
                as *mut std_pmr_unsynchronized_pool_resource);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_unsynchronized_pool_resource>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return (base_ptr!(__p, __base) as *mut std_pmr_memory_resource).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr_unsynchronized_pool_resource, __base)
                as *mut std_pmr_unsynchronized_pool_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr_unsynchronized_pool_resource, __base)
                as *mut std_pmr_unsynchronized_pool_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| unsafe {
            std_pmr_unsynchronized_pool_resource::do_allocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr_unsynchronized_pool_resource,
                        __base
                    ) as *mut std_pmr_unsynchronized_pool_resource),
                ),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| unsafe {
            std_pmr_unsynchronized_pool_resource::do_deallocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr_unsynchronized_pool_resource,
                        __base
                    ) as *mut std_pmr_unsynchronized_pool_resource),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| unsafe {
            std_pmr_unsynchronized_pool_resource::do_is_equal(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_pmr_memory_resource),
                        std_pmr_unsynchronized_pool_resource,
                        __base
                    ) as *const std_pmr_unsynchronized_pool_resource),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn do_allocate_virtual(
        this: LvalueRef<std_pmr_unsynchronized_pool_resource>,
        __a0: usize,
        __a1: usize,
    ) -> *mut ::libc::c_void {
        std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr_unsynchronized_pool_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn do_deallocate_virtual(
        this: LvalueRef<std_pmr_unsynchronized_pool_resource>,
        __a0: *mut ::libc::c_void,
        __a1: usize,
        __a2: usize,
    ) {
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr_unsynchronized_pool_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr_unsynchronized_pool_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std_pmr_unsynchronized_pool_resource),
                    __base
                ) as *const std_pmr_memory_resource),
            ),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for std_pmr_unsynchronized_pool_resource {
    unsafe fn upcast(
        __p: *mut std_pmr_unsynchronized_pool_resource,
    ) -> *mut std_pmr_memory_resource {
        (base_ptr!(__p, __base) as *mut std_pmr_memory_resource)
    }
}
impl Downcast<std_pmr_unsynchronized_pool_resource> for std_pmr_memory_resource {
    unsafe fn downcast(
        __p: *mut std_pmr_memory_resource,
    ) -> *mut std_pmr_unsynchronized_pool_resource {
        (derived_ptr!(__p, std_pmr_unsynchronized_pool_resource, __base)
            as *mut std_pmr_unsynchronized_pool_resource)
    }
}
impl Polymorphic for std_pmr_unsynchronized_pool_resource {
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std_pmr_unsynchronized_pool_resource,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_pmr_unsynchronized_pool_resource {
    unsafe fn delete_virtual(__p: *mut std_pmr_unsynchronized_pool_resource) {
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_pmr_unsynchronized_pool_resource {
    unsafe fn destroy_virtual(this: LvalueRef<std_pmr_unsynchronized_pool_resource>) {
        let __p = (this.as_ptr() as *mut std_pmr_unsynchronized_pool_resource);
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_pmr_unsynchronized_pool_resource {
    pub unsafe fn constructor_1(
        this: *mut Self,
        options: LvalueRef<Const<std_pmr_pool_options>>,
        mut upstream: *mut std_pmr_memory_resource,
    ) {
        let options = (options.as_ptr() as *const std_pmr_pool_options);
        std_pmr_memory_resource::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr_unsynchronized_pool_resource::__VTABLE_0));
        (&raw mut (*this).options_).write((*options));
        (&raw mut (*this).upstream_).write(upstream);
        (&raw mut (*this).pool_count_).write(0_usize);
        (&raw mut (*this).pools_)
            .write([<std_pmr_unsynchronized_pool_resource_Pool>::default(); 20]);
        (&raw mut (*this).large_).write(std::ptr::null_mut());
        let mut largest: usize = (*options).largest_required_pool_block;
        if ((largest) == (0_usize)) {
            largest = 4096_usize;
        }
        (*this).pool_count_ = 1_usize;
        'loop_: while (((*this).pool_count_) < (20 as usize))
            && ((std_pmr_unsynchronized_pool_resource::__block_size(
                ((*this).pool_count_).wrapping_sub(1_usize),
            )) < (largest))
        {
            (*this).pool_count_.prefix_inc();
        }
        (*this).options_.largest_required_pool_block =
            std_pmr_unsynchronized_pool_resource::__block_size(
                ((*this).pool_count_).wrapping_sub(1_usize),
            );
        if (((*this).options_.max_blocks_per_chunk) == (0_usize))
            || (((*this).options_.max_blocks_per_chunk) > (1024_usize))
        {
            (*this).options_.max_blocks_per_chunk = 1024_usize;
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (20 as usize)) {
                'for_body: {
                    ({
                        let _pool: *mut std_pmr_unsynchronized_pool_resource_Pool =
                            &mut (*this).pools_[(i)];
                        std_pmr_unsynchronized_pool_resource::__clear(
                            LvalueRef::bind(this),
                            LvalueRef::bind(_pool),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        {
            temporary!(__tmp_43: std_pmr_pool_options = ZeroInitialization::zero_init());
            std_pmr_unsynchronized_pool_resource::constructor_1(
                this,
                LvalueRef::bind(temporary!(__tmp_43 = <std_pmr_pool_options>::default())),
                get_default_resource_85(),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, mut upstream: *mut std_pmr_memory_resource) {
        {
            temporary!(__tmp_44: std_pmr_pool_options = ZeroInitialization::zero_init());
            std_pmr_unsynchronized_pool_resource::constructor_1(
                this,
                LvalueRef::bind(temporary!(__tmp_44 = <std_pmr_pool_options>::default())),
                upstream,
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, options: LvalueRef<Const<std_pmr_pool_options>>) {
        let options = (options.as_ptr() as *const std_pmr_pool_options);
        std_pmr_unsynchronized_pool_resource::constructor_1(
            this,
            LvalueRef::bind(options),
            get_default_resource_85(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn release(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_pmr_unsynchronized_pool_resource);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).pool_count_)) {
                'for_body: {
                    'loop_: while !(((*this).pools_[(i)].free).is_null()) {
                        let mut next: *mut std_pmr_unsynchronized_pool_resource_Free =
                            (*(*this).pools_[(i)].free).next;
                        {
                            let __p = (*this).pools_[(i)].free;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        (*this).pools_[(i)].free = next;
                    }
                    ({
                        let _chunk: *mut std_pmr_unsynchronized_pool_resource_Chunk =
                            (*this).pools_[(i)].chunks;
                        std_pmr_unsynchronized_pool_resource::__release(
                            LvalueRef::bind(this),
                            _chunk,
                        )
                    });
                    ({
                        let _pool: *mut std_pmr_unsynchronized_pool_resource_Pool =
                            &mut (*this).pools_[(i)];
                        std_pmr_unsynchronized_pool_resource::__clear(
                            LvalueRef::bind(this),
                            LvalueRef::bind(_pool),
                        )
                    });
                }
                i.prefix_inc();
            }
        }
        ({
            let _chunk: *mut std_pmr_unsynchronized_pool_resource_Chunk = (*this).large_;
            std_pmr_unsynchronized_pool_resource::__release(LvalueRef::bind(this), _chunk)
        });
        (*this).large_ = std::ptr::null_mut();
    }
    pub unsafe fn upstream_resource(this: LvalueRef<Const<Self>>) -> *mut std_pmr_memory_resource {
        let this = (this.as_ptr() as *const std_pmr_unsynchronized_pool_resource);
        return (*this).upstream_;
    }
    pub unsafe fn options(this: LvalueRef<Const<Self>>) -> std_pmr_pool_options {
        let this = (this.as_ptr() as *const std_pmr_unsynchronized_pool_resource);
        return (*this).options_;
    }
    unsafe fn do_allocate(
        this: LvalueRef<Self>,
        mut bytes: usize,
        mut alignment: usize,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std_pmr_unsynchronized_pool_resource);
        let mut size: usize = if ((bytes) > (alignment)) {
            bytes
        } else {
            alignment
        };
        if ((size) > ((*this).options_.largest_required_pool_block)) {
            let mut memory: *mut ::libc::c_void = std_pmr_memory_resource::allocate(
                LvalueRef::bind(&raw mut (*(*this).upstream_)),
                bytes,
                alignment,
            );
            (*this).large_ = (Box::leak(Box::new(std_pmr_unsynchronized_pool_resource_Chunk {
                next: (*this).large_,
                memory: memory,
                size: bytes,
                alignment: alignment,
            })) as *mut std_pmr_unsynchronized_pool_resource_Chunk);
            return memory;
        }
        let mut index: usize = std_pmr_unsynchronized_pool_resource::__pool_of(size);
        let pool: *mut std_pmr_unsynchronized_pool_resource_Pool = &mut (*this).pools_[(index)];
        if !(((*pool).free).is_null()) {
            let mut free: *mut std_pmr_unsynchronized_pool_resource_Free = (*pool).free;
            let mut memory: *mut ::libc::c_void = (*free).memory;
            (*pool).free = (*free).next;
            {
                let __p = free;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            return memory;
        }
        let mut block_size: usize = std_pmr_unsynchronized_pool_resource::__block_size(index);
        if (((*pool).left) == (0_usize)) {
            let mut chunk_alignment: usize =
                (if ((block_size) < (::std::mem::align_of::<[u128; 2]>())) {
                    (::std::mem::align_of::<[u128; 2]>() as u64)
                } else {
                    (block_size as u64)
                } as usize);
            let mut chunk_size: usize = (block_size).wrapping_mul((*pool).next_count);
            let mut memory: *mut ::libc::c_void = std_pmr_memory_resource::allocate(
                LvalueRef::bind(&raw mut (*(*this).upstream_)),
                chunk_size,
                chunk_alignment,
            );
            (*pool).chunks = (Box::leak(Box::new(std_pmr_unsynchronized_pool_resource_Chunk {
                next: (*pool).chunks,
                memory: memory,
                size: chunk_size,
                alignment: chunk_alignment,
            })) as *mut std_pmr_unsynchronized_pool_resource_Chunk);
            (*pool).position = (memory as *mut u8);
            (*pool).left = (*pool).next_count;
            (*pool).next_count = ((*pool).next_count).wrapping_mul(2_usize);
            if (((*pool).next_count) > ((*this).options_.max_blocks_per_chunk)) {
                (*pool).next_count = (*this).options_.max_blocks_per_chunk;
            }
        }
        let mut memory: *mut ::libc::c_void = ((*pool).position as *mut ::libc::c_void);
        (*pool).position = ((*pool).position).wrapping_add(block_size as usize);
        (*pool).left.prefix_dec();
        return memory;
    }
    unsafe fn do_deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut ::libc::c_void,
        mut bytes: usize,
        mut alignment: usize,
    ) {
        let this = (this.as_ptr() as *mut std_pmr_unsynchronized_pool_resource);
        let mut size: usize = if ((bytes) > (alignment)) {
            bytes
        } else {
            alignment
        };
        if ((size) <= ((*this).options_.largest_required_pool_block)) {
            let pool: *mut std_pmr_unsynchronized_pool_resource_Pool =
                &mut (*this).pools_[(std_pmr_unsynchronized_pool_resource::__pool_of(size))];
            (*pool).free = (Box::leak(Box::new(std_pmr_unsynchronized_pool_resource_Free {
                next: (*pool).free,
                memory: memory,
            })) as *mut std_pmr_unsynchronized_pool_resource_Free);
            return;
        }
        {
            let mut link: *mut *mut std_pmr_unsynchronized_pool_resource_Chunk =
                (&mut (*this).large_ as *mut *mut std_pmr_unsynchronized_pool_resource_Chunk);
            'loop_: while !((*link).is_null()) {
                'for_body: {
                    if (((*(*link)).memory) == (memory)) {
                        let mut chunk: *mut std_pmr_unsynchronized_pool_resource_Chunk = (*link);
                        (*link) = (*chunk).next;
                        {
                            let __p = chunk;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        std_pmr_memory_resource::deallocate(
                            LvalueRef::bind(&raw mut (*(*this).upstream_)),
                            memory,
                            bytes,
                            alignment,
                        );
                        return;
                    }
                }
                link =
                    (&mut (*(*link)).next as *mut *mut std_pmr_unsynchronized_pool_resource_Chunk);
            }
        }
    }
    unsafe fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_pmr_unsynchronized_pool_resource);
        let other = (other.as_ptr() as *const std_pmr_memory_resource);
        return ((&(*this).__base as *const std_pmr_memory_resource) == (other));
    }
    unsafe fn __block_size(mut index: usize) -> usize {
        return ((8_usize) << (index));
    }
    unsafe fn __pool_of(mut size: usize) -> usize {
        let mut index: usize = 0_usize;
        'loop_: while ((std_pmr_unsynchronized_pool_resource::__block_size(index)) < (size)) {
            index.prefix_inc();
        }
        return index;
    }
    unsafe fn __clear(
        this: LvalueRef<Self>,
        pool: LvalueRef<std_pmr_unsynchronized_pool_resource_Pool>,
    ) {
        let this = (this.as_ptr() as *mut std_pmr_unsynchronized_pool_resource);
        let pool = (pool.as_ptr() as *mut std_pmr_unsynchronized_pool_resource_Pool);
        (*pool).chunks = std::ptr::null_mut();
        (*pool).free = std::ptr::null_mut();
        (*pool).position = std::ptr::null_mut();
        (*pool).left = 0_usize;
        (*pool).next_count = if (((*this).options_.max_blocks_per_chunk) < (16_usize)) {
            (*this).options_.max_blocks_per_chunk
        } else {
            16_usize
        };
    }
    unsafe fn __release(
        this: LvalueRef<Self>,
        mut chunk: *mut std_pmr_unsynchronized_pool_resource_Chunk,
    ) {
        let this = (this.as_ptr() as *mut std_pmr_unsynchronized_pool_resource);
        'loop_: while !((chunk).is_null()) {
            let mut next: *mut std_pmr_unsynchronized_pool_resource_Chunk = (*chunk).next;
            ({
                let _memory: *mut ::libc::c_void = (*chunk).memory;
                let _bytes: usize = (*chunk).size;
                let _alignment: usize = (*chunk).alignment;
                std_pmr_memory_resource::deallocate(
                    LvalueRef::bind(&raw mut (*(*this).upstream_)),
                    _memory,
                    _bytes,
                    _alignment,
                )
            });
            {
                let __p = chunk;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            chunk = next;
        }
    }
}
impl Destructible for std_pmr_unsynchronized_pool_resource {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_pmr_unsynchronized_pool_resource);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr_unsynchronized_pool_resource::__VTABLE_0));
        std_pmr_unsynchronized_pool_resource::release(LvalueRef::bind(this));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_pmr_synchronized_pool_resource {
    pub __base: std_pmr_memory_resource,
    mutex_: std_mutex,
    pools_: std_pmr_unsynchronized_pool_resource,
}
impl std_pmr_synchronized_pool_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr_synchronized_pool_resource>(
            c"NSt3pmr26synchronized_pool_resourceE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_pmr_synchronized_pool_resource, __base)
                as *mut std_pmr_synchronized_pool_resource);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_synchronized_pool_resource>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return (base_ptr!(__p, __base) as *mut std_pmr_memory_resource).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr_synchronized_pool_resource, __base)
                as *mut std_pmr_synchronized_pool_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_pmr_synchronized_pool_resource, __base)
                as *mut std_pmr_synchronized_pool_resource);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| unsafe {
            std_pmr_synchronized_pool_resource::do_allocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr_synchronized_pool_resource,
                        __base
                    ) as *mut std_pmr_synchronized_pool_resource),
                ),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| unsafe {
            std_pmr_synchronized_pool_resource::do_deallocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        std_pmr_synchronized_pool_resource,
                        __base
                    ) as *mut std_pmr_synchronized_pool_resource),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| unsafe {
            std_pmr_synchronized_pool_resource::do_is_equal(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_pmr_memory_resource),
                        std_pmr_synchronized_pool_resource,
                        __base
                    ) as *const std_pmr_synchronized_pool_resource),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn do_allocate_virtual(
        this: LvalueRef<std_pmr_synchronized_pool_resource>,
        __a0: usize,
        __a1: usize,
    ) -> *mut ::libc::c_void {
        std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr_synchronized_pool_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn do_deallocate_virtual(
        this: LvalueRef<std_pmr_synchronized_pool_resource>,
        __a0: *mut ::libc::c_void,
        __a1: usize,
        __a2: usize,
    ) {
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *mut std_pmr_synchronized_pool_resource),
                    __base
                ) as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr_synchronized_pool_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind(
                (base_ptr!(
                    (this.as_ptr() as *const std_pmr_synchronized_pool_resource),
                    __base
                ) as *const std_pmr_memory_resource),
            ),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for std_pmr_synchronized_pool_resource {
    unsafe fn upcast(__p: *mut std_pmr_synchronized_pool_resource) -> *mut std_pmr_memory_resource {
        (base_ptr!(__p, __base) as *mut std_pmr_memory_resource)
    }
}
impl Downcast<std_pmr_synchronized_pool_resource> for std_pmr_memory_resource {
    unsafe fn downcast(
        __p: *mut std_pmr_memory_resource,
    ) -> *mut std_pmr_synchronized_pool_resource {
        (derived_ptr!(__p, std_pmr_synchronized_pool_resource, __base)
            as *mut std_pmr_synchronized_pool_resource)
    }
}
impl Polymorphic for std_pmr_synchronized_pool_resource {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_pmr_synchronized_pool_resource) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_pmr_synchronized_pool_resource {
    unsafe fn delete_virtual(__p: *mut std_pmr_synchronized_pool_resource) {
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_pmr_synchronized_pool_resource {
    unsafe fn destroy_virtual(this: LvalueRef<std_pmr_synchronized_pool_resource>) {
        let __p = (this.as_ptr() as *mut std_pmr_synchronized_pool_resource);
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_pmr_synchronized_pool_resource {
    pub unsafe fn constructor_1(
        this: *mut Self,
        options: LvalueRef<Const<std_pmr_pool_options>>,
        mut upstream: *mut std_pmr_memory_resource,
    ) {
        let options = (options.as_ptr() as *const std_pmr_pool_options);
        std_pmr_memory_resource::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr_synchronized_pool_resource::__VTABLE_0));
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
            }
        });
        std_pmr_unsynchronized_pool_resource::constructor_1(
            &raw mut (*this).pools_,
            LvalueRef::bind(options),
            upstream,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pools_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        {
            temporary!(__tmp_45: std_pmr_pool_options = ZeroInitialization::zero_init());
            std_pmr_synchronized_pool_resource::constructor_1(
                this,
                LvalueRef::bind(temporary!(__tmp_45 = <std_pmr_pool_options>::default())),
                get_default_resource_85(),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, mut upstream: *mut std_pmr_memory_resource) {
        {
            temporary!(__tmp_46: std_pmr_pool_options = ZeroInitialization::zero_init());
            std_pmr_synchronized_pool_resource::constructor_1(
                this,
                LvalueRef::bind(temporary!(__tmp_46 = <std_pmr_pool_options>::default())),
                upstream,
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, options: LvalueRef<Const<std_pmr_pool_options>>) {
        let options = (options.as_ptr() as *const std_pmr_pool_options);
        std_pmr_synchronized_pool_resource::constructor_1(
            this,
            LvalueRef::bind(options),
            get_default_resource_85(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn release(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_pmr_synchronized_pool_resource);
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        std_pmr_unsynchronized_pool_resource::release(LvalueRef::bind(&raw mut (*this).pools_));
    }
    pub unsafe fn upstream_resource(this: LvalueRef<Const<Self>>) -> *mut std_pmr_memory_resource {
        let this = (this.as_ptr() as *const std_pmr_synchronized_pool_resource);
        return std_pmr_unsynchronized_pool_resource::upstream_resource(LvalueRef::bind(
            &raw const (*this).pools_,
        ));
    }
    pub unsafe fn options(this: LvalueRef<Const<Self>>) -> std_pmr_pool_options {
        let this = (this.as_ptr() as *const std_pmr_synchronized_pool_resource);
        return std_pmr_unsynchronized_pool_resource::options(LvalueRef::bind(
            &raw const (*this).pools_,
        ));
    }
    unsafe fn do_allocate(
        this: LvalueRef<Self>,
        mut bytes: usize,
        mut alignment: usize,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut std_pmr_synchronized_pool_resource);
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        return std_pmr_memory_resource::allocate(
            LvalueRef::bind(&raw mut (*this).pools_.__base),
            bytes,
            alignment,
        );
    }
    unsafe fn do_deallocate(
        this: LvalueRef<Self>,
        mut memory: *mut ::libc::c_void,
        mut bytes: usize,
        mut alignment: usize,
    ) {
        let this = (this.as_ptr() as *mut std_pmr_synchronized_pool_resource);
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        std_pmr_memory_resource::deallocate(
            LvalueRef::bind(&raw mut (*this).pools_.__base),
            memory,
            bytes,
            alignment,
        );
    }
    unsafe fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_pmr_synchronized_pool_resource);
        let other = (other.as_ptr() as *const std_pmr_memory_resource);
        return ((&(*this).__base as *const std_pmr_memory_resource) == (other));
    }
}
impl Destructible for std_pmr_synchronized_pool_resource {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_pmr_synchronized_pool_resource);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_pmr_synchronized_pool_resource::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).pools_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__ { pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ , }
impl Upcast<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_> for std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__ { unsafe fn upcast(__p: *mut std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__ ) -> *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ) } }
impl Downcast<std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__> for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_ ) -> *mut std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__  { (derived_ptr!(__p, std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__, __base) as *mut std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__ ) } }
impl std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__>>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *const std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__>,
    ) {
        let _a0 =
            (_a0.as_ptr() as *mut std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
    pub unsafe fn constructor_13(
        this: *mut Self,
        __a0: ParameterObject<CxxInitializerList<i32>>,
        __a1: LvalueRef<Const<std_pmr_polymorphic_allocator_int_>>,
    ) {
        let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<i32>);
        let __a1 = (__a1.as_ptr() as *const std_pmr_polymorphic_allocator_int_);
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , LvalueRef::bind(__a1 )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
    }
}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_link {
    pub next: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { pub unsafe fn constructor_3_1(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args_2: RvalueRef<std___cpp2rust_mapped >, args_3: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); let args_2 = (args_2.as_ptr() as *mut std___cpp2rust_mapped ); let args_3 = (args_3.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::make_6_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , ( * args_2 ) , RvalueRef ::bind ( args_3 ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { pub unsafe fn constructor_3_2(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: LvalueRef<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); let args = (args.as_ptr() as *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::make_4_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____int ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( args ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { pub unsafe fn constructor_3_3(this: *mut Self, mut _a0: std_allocator_arg_t , allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, args: RvalueRef<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) >, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); let args = (args.as_ptr() as *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); std___cpp2rust_using_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::make_5_class_std_pmr_polymorphic_allocator_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int____const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____int ( &raw mut (*this).value , LvalueRef ::bind ( allocator ) , RvalueRef ::bind ( args ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
        i32,
    ),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { unsafe fn upcast(__p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) -> *mut std___cpp2rust_hash_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link ) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__> for std___cpp2rust_hash_link { unsafe fn downcast(__p: *mut std___cpp2rust_hash_link ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  { (derived_ptr!(__p, std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).code).write(( * _a0 ) . code ); Constructor::construct((&raw mut (*this).value), ((& ( * _a0 ) . value ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).code).write(( * _a0 ) . code ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
pub unsafe fn __cpp2rust_next_bucket_count_127(mut n: usize) -> usize {
    if ((n) < (14_usize)) {
        return ((*libcc2rs::LazyStatic::get(&raw mut small_128))[(n)] as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (((*libcc2rs::LazyStatic::get(&raw mut primes_129))[((first).wrapping_add(half))]
            as usize)
            < (n))
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if ((first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize))))
    {
        ((*libcc2rs::LazyStatic::get(&raw mut primes_129))[(first)] as usize)
    } else {
        ((n) | (1_usize))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) > { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) ) . value as *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ ); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ = ( * this ) ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ; type Pointer = *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ; type Reference = LvalueRef<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ; type Pointer = *const (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ; type Reference = LvalueRef<Const<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) >>; type IteratorCategory = ForwardIteratorTag ; }
pub unsafe fn operator_eq_130(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ );
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ { head_ : *mut std___cpp2rust_hash_link , buckets_ : *mut *mut std___cpp2rust_hash_link , bucket_count_ : usize , size_ : usize , max_load_factor_ : f32 , next_resize_ : usize , hash_ : std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , equal_ : std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , allocator_ : std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ , }
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >>, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) { let hash = (hash.as_ptr() as *const std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); let equal = (equal.as_ptr() as *const std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); (&raw mut (*this).allocator_).write(( * allocator ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) { let allocator = (allocator.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); { temporary!(__tmp_47: std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ = ZeroInitialization::zero_init());temporary!(__tmp_48: std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ = ZeroInitialization::zero_init());std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::constructor_1(this, 0_usize , LvalueRef::bind(temporary!(__tmp_47 = <std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >::default() ) ), LvalueRef::bind(temporary!(__tmp_48 = <std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >::default() ) ), LvalueRef::bind(allocator )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(this)); } }); } pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(__cpp2rust_copied_57 ( LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(( * other ) . allocator_ ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); return ( * this ) . size_ ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); __cpp2rust_delete_41 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); if ( { let _a: *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = & ( * this ) . allocator_ ; let _b: *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_66 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_49: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_  = & position ; temporary!(__tmp_49 = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_130 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_49 ) , ) } ) ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_, bool)  = ZeroInitialization::zero_init(); ( { let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ) ) ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __v , _node , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) ) . value ) , ) ).as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let mut count : usize = __cpp2rust_next_bucket_count_127 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if ( ( ( ( * this ) . next_resize_ ) == ( 0_usize ) ) ) && ( ( ( size ) < ( 11_usize ) ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( ( size as f64 ) ) / ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ;
;
;
if ( ( needed ) >= ( ( ( * this ) . bucket_count_ as f64 ) ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ) ) { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let mut code : usize = std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__find_88_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(found , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__attach ( LvalueRef::bind(this ) , node , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( count ) ) { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); return __cpp2rust_new_node_23 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let args = (args.as_ptr() as *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ); return __cpp2rust_new_node_33 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let args = (args.as_ptr() as *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ); return __cpp2rust_new_node_34 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_88_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
( { let _allocator: *mut std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = & mut ( * this ) . allocator_ ; let _other: *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_83 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = & ( * this ) . allocator_ ; let _b: *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_72 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = & mut ( * this ) . allocator_ ; let _other: *mut std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_77 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_128: libcc2rs::LazyStatic<[u32; 14]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_129: libcc2rs::LazyStatic<[u32; 239]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        17_u32,
        19_u32,
        23_u32,
        29_u32,
        31_u32,
        37_u32,
        41_u32,
        43_u32,
        47_u32,
        53_u32,
        59_u32,
        61_u32,
        67_u32,
        71_u32,
        73_u32,
        79_u32,
        83_u32,
        89_u32,
        97_u32,
        103_u32,
        109_u32,
        113_u32,
        127_u32,
        137_u32,
        139_u32,
        149_u32,
        157_u32,
        167_u32,
        179_u32,
        193_u32,
        199_u32,
        211_u32,
        227_u32,
        241_u32,
        257_u32,
        277_u32,
        293_u32,
        313_u32,
        337_u32,
        359_u32,
        383_u32,
        409_u32,
        439_u32,
        467_u32,
        503_u32,
        541_u32,
        577_u32,
        619_u32,
        661_u32,
        709_u32,
        761_u32,
        823_u32,
        887_u32,
        953_u32,
        1031_u32,
        1109_u32,
        1193_u32,
        1289_u32,
        1381_u32,
        1493_u32,
        1613_u32,
        1741_u32,
        1879_u32,
        2029_u32,
        2179_u32,
        2357_u32,
        2549_u32,
        2753_u32,
        2971_u32,
        3209_u32,
        3469_u32,
        3739_u32,
        4027_u32,
        4349_u32,
        4703_u32,
        5087_u32,
        5503_u32,
        5953_u32,
        6427_u32,
        6949_u32,
        7517_u32,
        8123_u32,
        8783_u32,
        9497_u32,
        10273_u32,
        11113_u32,
        12011_u32,
        12983_u32,
        14033_u32,
        15173_u32,
        16411_u32,
        17749_u32,
        19183_u32,
        20753_u32,
        22447_u32,
        24281_u32,
        26267_u32,
        28411_u32,
        30727_u32,
        33223_u32,
        35933_u32,
        38873_u32,
        42043_u32,
        45481_u32,
        49201_u32,
        53201_u32,
        57557_u32,
        62233_u32,
        67307_u32,
        72817_u32,
        78779_u32,
        85229_u32,
        92203_u32,
        99733_u32,
        107897_u32,
        116731_u32,
        126271_u32,
        136607_u32,
        147793_u32,
        159871_u32,
        172933_u32,
        187091_u32,
        202409_u32,
        218971_u32,
        236897_u32,
        256279_u32,
        277261_u32,
        299951_u32,
        324503_u32,
        351061_u32,
        379787_u32,
        410857_u32,
        444487_u32,
        480881_u32,
        520241_u32,
        562841_u32,
        608903_u32,
        658753_u32,
        712697_u32,
        771049_u32,
        834181_u32,
        902483_u32,
        976369_u32,
        1056323_u32,
        1142821_u32,
        1236397_u32,
        1337629_u32,
        1447153_u32,
        1565659_u32,
        1693859_u32,
        1832561_u32,
        1982627_u32,
        2144977_u32,
        2320627_u32,
        2510653_u32,
        2716249_u32,
        2938679_u32,
        3179303_u32,
        3439651_u32,
        3721303_u32,
        4026031_u32,
        4355707_u32,
        4712381_u32,
        5098259_u32,
        5515729_u32,
        5967347_u32,
        6456007_u32,
        6984629_u32,
        7556579_u32,
        8175383_u32,
        8844859_u32,
        9569143_u32,
        10352717_u32,
        11200489_u32,
        12117689_u32,
        13109983_u32,
        14183539_u32,
        15345007_u32,
        16601593_u32,
        17961079_u32,
        19431899_u32,
        21023161_u32,
        22744717_u32,
        24607243_u32,
        26622317_u32,
        28802401_u32,
        31160981_u32,
        33712729_u32,
        36473443_u32,
        39460231_u32,
        42691603_u32,
        46187573_u32,
        49969847_u32,
        54061849_u32,
        58488943_u32,
        63278561_u32,
        68460391_u32,
        74066549_u32,
        80131819_u32,
        86693767_u32,
        93793069_u32,
        101473717_u32,
        109783337_u32,
        118773397_u32,
        128499677_u32,
        139022417_u32,
        150406843_u32,
        162723577_u32,
        176048909_u32,
        190465427_u32,
        206062531_u32,
        222936881_u32,
        241193053_u32,
        260944219_u32,
        282312799_u32,
        305431229_u32,
        330442829_u32,
        357502601_u32,
        386778277_u32,
        418451333_u32,
        452718089_u32,
        489790921_u32,
        529899637_u32,
        573292817_u32,
        620239453_u32,
        671030513_u32,
        725980837_u32,
        785430967_u32,
        849749479_u32,
        919334987_u32,
        994618837_u32,
        1076067617_u32,
        1164186217_u32,
        1259520799_u32,
        1362662261_u32,
        1474249943_u32,
        1594975441_u32,
        1725587117_u32,
        1866894511_u32,
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_> for std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { unsafe fn upcast(__p: *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ) -> *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ) } }
impl Downcast<std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_ ) -> *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___  { (derived_ptr!(__p, std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___, __base) as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ) } }
impl std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); let key = (key.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); let mut code : usize = std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__find_88_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_50: std___cpp2rust_mapped = ZeroInitialization::zero_init());node = ( { temporary!(__tmp_50 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_50 ) , RvalueRef ::bind ( key ) , ) } ) } ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_6(this: *mut Self, __a0: LvalueRef<Const<std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ >>, ) { let __a0 = (__a0.as_ptr() as *const std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(__a0 )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_char_ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ { }
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__ {}
impl std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct Counting {
    pub __base: std_pmr_memory_resource,
    pub live: i32,
    pub total: i32,
    pub bytes: usize,
    pub up: *mut std_pmr_memory_resource,
}
impl Counting {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<Counting>(c"8Counting"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, Counting, __base) as *mut Counting);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<Counting>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_pmr_memory_resource>() {
                return (base_ptr!(__p, __base) as *mut std_pmr_memory_resource).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, Counting, __base) as *mut Counting);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, Counting, __base) as *mut Counting);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| unsafe {
            Counting::do_allocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        Counting,
                        __base
                    ) as *mut Counting),
                ),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| unsafe {
            Counting::do_deallocate(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *mut std_pmr_memory_resource),
                        Counting,
                        __base
                    ) as *mut Counting),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| unsafe {
            Counting::do_is_equal(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const std_pmr_memory_resource),
                        Counting,
                        __base
                    ) as *const Counting),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn do_allocate_virtual(
        this: LvalueRef<Counting>,
        __a0: usize,
        __a1: usize,
    ) -> *mut ::libc::c_void {
        std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut Counting), __base)
                    as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
        )
    }
    pub unsafe fn do_deallocate_virtual(
        this: LvalueRef<Counting>,
        __a0: *mut ::libc::c_void,
        __a1: usize,
        __a2: usize,
    ) {
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut Counting), __base)
                    as *mut std_pmr_memory_resource),
            ),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn do_is_equal_virtual(
        this: LvalueRef<Const<Counting>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *const Counting), __base)
                    as *const std_pmr_memory_resource),
            ),
            __a0,
        )
    }
}
impl Upcast<std_pmr_memory_resource> for Counting {
    unsafe fn upcast(__p: *mut Counting) -> *mut std_pmr_memory_resource {
        (base_ptr!(__p, __base) as *mut std_pmr_memory_resource)
    }
}
impl Downcast<Counting> for std_pmr_memory_resource {
    unsafe fn downcast(__p: *mut std_pmr_memory_resource) -> *mut Counting {
        (derived_ptr!(__p, Counting, __base) as *mut Counting)
    }
}
impl Polymorphic for Counting {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut Counting) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl Counting {
    unsafe fn delete_virtual(__p: *mut Counting) {
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl Counting {
    unsafe fn destroy_virtual(this: LvalueRef<Counting>) {
        let __p = (this.as_ptr() as *mut Counting);
        let __p = (base_ptr!(__p, __base) as *mut std_pmr_memory_resource);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl Counting {
    pub unsafe fn do_allocate(
        this: LvalueRef<Self>,
        mut n: usize,
        mut a: usize,
    ) -> *mut ::libc::c_void {
        let this = (this.as_ptr() as *mut Counting);
        (*this).live.prefix_inc();
        (*this).total.prefix_inc();
        (*this).bytes = ((*this).bytes).wrapping_add(n);
        return std_pmr_memory_resource::allocate(LvalueRef::bind(&raw mut (*(*this).up)), n, a);
    }
    pub unsafe fn do_deallocate(
        this: LvalueRef<Self>,
        mut p: *mut ::libc::c_void,
        mut n: usize,
        mut a: usize,
    ) {
        let this = (this.as_ptr() as *mut Counting);
        (*this).live.prefix_dec();
        (*this).bytes = ((*this).bytes).wrapping_sub(n);
        std_pmr_memory_resource::deallocate(LvalueRef::bind(&raw mut (*(*this).up)), p, n, a);
    }
    pub unsafe fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = (this.as_ptr() as *const Counting);
        let o = (o.as_ptr() as *const std_pmr_memory_resource);
        return ((&(*this).__base as *const std_pmr_memory_resource) == (o));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Counting>>) {
        let _a0 = (_a0.as_ptr() as *const Counting);
        std_pmr_memory_resource::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Counting::__VTABLE_0));
        (&raw mut (*this).live).write((*_a0).live);
        (&raw mut (*this).total).write((*_a0).total);
        (&raw mut (*this).bytes).write((*_a0).bytes);
        (&raw mut (*this).up).write((*_a0).up);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Counting>) {
        let _a0 = (_a0.as_ptr() as *mut Counting);
        std_pmr_memory_resource::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Counting::__VTABLE_0));
        (&raw mut (*this).live).write((*_a0).live);
        (&raw mut (*this).total).write((*_a0).total);
        (&raw mut (*this).bytes).write((*_a0).bytes);
        (&raw mut (*this).up).write((*_a0).up);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_pmr_memory_resource::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&Counting::__VTABLE_0));
        (&raw mut (*this).live).write(0);
        (&raw mut (*this).total).write(0);
        (&raw mut (*this).bytes).write(0_usize);
        (&raw mut (*this).up).write(new_delete_resource_103());
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(c, Counting::constructor_1());
    {
        object!(
            v,
            (CxxVector<i32, std_pmr_polymorphic_allocator_int_>),
            |v| {
                temporary!(__tmp_51: std_pmr_polymorphic_allocator_int_ = ZeroInitialization::zero_init());
                Constructor::construct(
                    (v),
                    ((temporary!(
                        __tmp_51,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            &raw mut __tmp_51,
                            (&mut c.__base as *mut std_pmr_memory_resource)
                        )
                    ))
                    .bind_lvalue_const(),),
                )
            }
        );
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (20)) {
                'for_body: {
                    CxxVector::push_back((&mut v).bind_lvalue(), (&mut i).bind_lvalue_const());
                }
                i.postfix_inc();
            }
        }
        {
            temporary!(__tmp_53: std_pmr_polymorphic_allocator_int_ = ZeroInitialization::zero_init());
            {
                match (({
                    {
                        {
                            {
                                (*libcc2rs::cout_unsafe()).put((((v).size()) as u64));
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((c.live));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(((c.total) > (0)));
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_52,) => {
                        (*__tmp_52).put(
                            ((std_pmr_polymorphic_allocator_int_::resource(LvalueRef::bind(
                                &(*(temporary!(
                                    __tmp_53,
                                    Constructor::construct(
                                        (&raw mut __tmp_53),
                                        ((v).get_allocator(),)
                                    )
                                ))),
                            ))) == (&mut c.__base as *mut std_pmr_memory_resource)),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                }
            }
        };
        object!(
            w,
            (CxxVector<i32, std_pmr_polymorphic_allocator_int_>),
            |w| Constructor::construct((w), ((&mut v).bind_lvalue_const(),))
        );
        {
            temporary!(__tmp_56: std_pmr_polymorphic_allocator_int_ = ZeroInitialization::zero_init());
            {
                match (({
                    let mut __tmp_55 = {
                        ((std_pmr_polymorphic_allocator_int_::resource(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_56,
                                Constructor::construct((&raw mut __tmp_56), ((w).get_allocator(),))
                            ))),
                        ))) == (get_default_resource_85()))
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((__tmp_55));
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_54,) => {
                        (*__tmp_54).put((*(w).element((19_usize))));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                }
            }
        };
        object!(
            s,
            (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__),
            |s| {
                temporary!(__tmp_57: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
                std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(s, c"a string that is long enough to be allocated" .as_ptr() , LvalueRef::bind(temporary!(__tmp_57, std_pmr_polymorphic_allocator_char_::constructor_2(&raw mut __tmp_57, ( & mut c . __base as *mut std_pmr_memory_resource ) ) ) ))
            }
        );
        match ((match (((({
            let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
            operator_shl_92(LvalueRef::bind(_os), LvalueRef::bind(&s))
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_59,) => {
                (*__tmp_59).put((c.live));
                &raw mut (*__tmp_59)
            }
        } as *mut Stream),)
        {
            (__tmp_58,) => {
                (*__tmp_58).put(('\n' as libc::c_char));
            }
        };
        object!(l, (std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ ), |l| { temporary!(__tmp_60: std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ = ZeroInitialization::zero_init());std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_2(l, LvalueRef::bind(temporary!(__tmp_60, std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_2(&raw mut __tmp_60, ( & mut c . __base as *mut std_pmr_memory_resource ) ) ) ))  });
        std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::emplace_back_46_const_char__ref_arr47arr ( LvalueRef::bind(&raw mut l ) , & std::mem::transmute(*b"another string that is long enough to allocate\0") , ) ;
        std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::push_back_44 ( LvalueRef::bind(&raw mut l ) , LvalueRef ::bind ( & s ) , ) ;
        {
            temporary!(__tmp_64: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            temporary!(__tmp_65: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            temporary!(__tmp_66: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            {
                match ((match (({
                    let mut __tmp_63 = {
                        std_pmr_memory_resource::is_equal ( LvalueRef::bind(&raw const ( * ( std_pmr_polymorphic_allocator_char_::resource ( LvalueRef::bind(& ( * (temporary!(__tmp_64 = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind(&raw const ( * ((std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::front_36 ( LvalueRef::bind(&raw mut l ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ) , ) ) ) ) ) , ) ) .cast_const() ) ) , LvalueRef ::bind ( & c . __base ) , )
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((__tmp_63));
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_62,) => {
                        (( * __tmp_62 ) ).put((( std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::size ( LvalueRef::bind(&raw const ( * ((std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::back_38 ( LvalueRef::bind(&raw mut l ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ) , ) as u64 ) ));
                        &raw mut (*__tmp_62)
                    }
                } as *mut Stream),)
                {
                    (__tmp_61,) => {
                        (( * __tmp_61 ) ).put((( ( { temporary!(__tmp_65 = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind(&raw const ( * ((std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::back_38 ( LvalueRef::bind(&raw mut l ) , ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ) , ) ); temporary!(__tmp_66 = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind(&raw const s ) , ) ); operator_eq_59 ( LvalueRef ::bind ( & mut __tmp_65 ) , LvalueRef ::bind ( & mut __tmp_66 ) , ) } ) ) ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                }
            }
        };
        object!(m, (std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ ), |m| { temporary!(__tmp_67: std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ = ZeroInitialization::zero_init());std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::constructor_7(m, LvalueRef::bind(temporary!(__tmp_67, std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::constructor_2(&raw mut __tmp_67, ( & mut c . __base as *mut std_pmr_memory_resource ) ) ) ))  });
        {
            temporary!(__tmp_68: i32 = ZeroInitialization::zero_init());
            std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ :: operator_assign_19 ( LvalueRef::bind(&raw mut ( * ((( { temporary!(__tmp_68 = 1 ); std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ :: operator_index_4 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_68 ) , ) } ) ).as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ) ) ) , c"one" .as_ptr() , )
        };
        {
            temporary!(__tmp_69: i32 = ZeroInitialization::zero_init());
            {
                let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool)  = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_69 = 2);
                    std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::emplace_7_int_const_char__ref_arr4arr_0 ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_69 ) , & std::mem::transmute(*b"two\0") , )
                });
            }
        };
        {
            temporary!(__tmp_70: i32 = ZeroInitialization::zero_init());
            {
                let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool)  = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_70 = 3);
                    std_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::try_emplace_9_const_char__ref_arr6arr ( LvalueRef::bind(&raw mut m ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_70 ) , & std::mem::transmute(*b"three\0") , )
                });
            }
        };
        {
            temporary!(__tmp_72: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_74: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            temporary!(__tmp_73: std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ = ZeroInitialization::zero_init());
            temporary!(__tmp_71: (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) = ZeroInitialization::zero_init());
            {
                let mut __v: (std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_, bool)  = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_71,
                        ({
                            temporary!(__tmp_72 = 4);
                            temporary!(__tmp_73, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(&raw mut __tmp_73, c"four" .as_ptr() , LvalueRef::bind(temporary!(__tmp_74 = <std_pmr_polymorphic_allocator_char_ >::default() ) )) );
                            pair_construct_131(
                                &raw mut __tmp_71,
                                RvalueRef::bind(&mut __tmp_72),
                                RvalueRef::bind(&mut __tmp_73),
                            )
                        })
                    );
                    std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::insert_38 ( LvalueRef::bind(&raw mut m . __base ) , &raw mut __v , RvalueRef ::bind ( & mut __tmp_71 ) , )
                });
            }
        };
        {
            let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::begin_18 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
            let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ = std___cpp2rust_tree_int__std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std___cpp2rust_key_of_map_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char______true_::end_21 ( LvalueRef::bind(&raw mut m . __base ) , ) ;
            'loop_: while !({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_  = & __begin1 ;
                operator_eq_122(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
            }) {
                'for_body: {
                    let __decomp_132 : *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ) ) ;
                    let k: *const i32 = &mut *(*__decomp_132).get_mut::<0>();
                    let x : *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ = &mut *(( * __decomp_132 ) ).get_mut::<1>() ;
                    {
                        temporary!(__tmp_76: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
                        match (((({
                            let _os: *mut Stream = &mut (*{
                                (*libcc2rs::cout_unsafe()).put((*k));
                                &mut (*libcc2rs::cout_unsafe())
                            });
                            operator_shl_92(LvalueRef::bind(_os), LvalueRef::bind(&(*x)))
                        })
                        .as_ptr() as *mut Stream) as *mut Stream),)
                        {
                            (__tmp_75,) => {
                                (( * __tmp_75 ) ).put((( ( ( std_pmr_polymorphic_allocator_char_::resource ( LvalueRef::bind(& ( * (temporary!(__tmp_76 = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind(&raw const ( * x ) ) , ) ) ) ) ) , ) ) == ( ( & mut c . __base as *mut std_pmr_memory_resource ) ) ) ) ));
                            }
                        }
                    };
                }
                std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
            }
        }
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        };
        object!(u, (std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ ), |u| { temporary!(__tmp_77: std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ = ZeroInitialization::zero_init());std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::constructor_6(u, LvalueRef::bind(temporary!(__tmp_77, std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__::constructor_2(&raw mut __tmp_77, ( & mut c . __base as *mut std_pmr_memory_resource ) ) ) ))  });
        {
            temporary!(__tmp_79: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            temporary!(__tmp_78: std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ = ZeroInitialization::zero_init());
            ( * ((( { temporary!(__tmp_78, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(&raw mut __tmp_78, c"x" .as_ptr() , LvalueRef::bind(temporary!(__tmp_79 = <std_pmr_polymorphic_allocator_char_ >::default() ) )) ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ :: operator_index_3 ( LvalueRef::bind(&raw mut u ) , RvalueRef ::bind ( & mut __tmp_78 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 5
        };
        {
            temporary!(__tmp_81: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            temporary!(__tmp_80: std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ = ZeroInitialization::zero_init());
            ( * ((( { temporary!(__tmp_80, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(&raw mut __tmp_80, c"x" .as_ptr() , LvalueRef::bind(temporary!(__tmp_81 = <std_pmr_polymorphic_allocator_char_ >::default() ) )) ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ :: operator_index_3 ( LvalueRef::bind(&raw mut u ) , RvalueRef ::bind ( & mut __tmp_80 ) , ) } ) ).as_ptr() as *mut i32 ) ) .prefix_inc()
        };
        {
            temporary!(__tmp_86: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            temporary!(__tmp_85: std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ = ZeroInitialization::zero_init());
            temporary!(__tmp_88: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_87: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            {
                match ((match (({
                    let mut __tmp_84 = {
                        ( * ((( { temporary!(__tmp_85, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(&raw mut __tmp_85, c"x" .as_ptr() , LvalueRef::bind(temporary!(__tmp_86 = <std_pmr_polymorphic_allocator_char_ >::default() ) )) ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ :: operator_index_3 ( LvalueRef::bind(&raw mut u ) , RvalueRef ::bind ( & mut __tmp_85 ) , ) } ) ).as_ptr() as *mut i32 ) )
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((__tmp_84));
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_83,) => {
                        (( * __tmp_83 ) ).put((( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::size ( LvalueRef::bind(&raw const u . __base ) , ) as u64 ) ));
                        &raw mut (*__tmp_83)
                    }
                } as *mut Stream),)
                {
                    (__tmp_82,) => {
                        (( * __tmp_82 ) ).put((std_pmr_memory_resource::is_equal ( LvalueRef::bind(&raw const ( * ( std_pmr_polymorphic_allocator_char_::resource ( LvalueRef::bind(& ( * (temporary!(__tmp_87 = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind(&raw const (( * std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_88 = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int____true_::begin_21 ( LvalueRef::bind(&raw mut u . __base ) , ) ) ) ) ) , ) ) ).0 ) , ) ) ) ) ) , ) ) .cast_const() ) ) , LvalueRef ::bind ( & c . __base ) , ) ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                }
            }
        };
        object!(
            d,
            (std_deque_int__std_pmr_polymorphic_allocator_int__),
            |d| {
                temporary!(__tmp_90: [ i32 ; 3] = ZeroInitialization::zero_init());
                temporary!(__tmp_89: CxxInitializerList<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_91: std_pmr_polymorphic_allocator_int_ = ZeroInitialization::zero_init());
                std_deque_int__std_pmr_polymorphic_allocator_int__::constructor_6(
                    d,
                    ParameterObject::bind(temporary!(
                        __tmp_89 = CxxInitializerList::new(
                            (temporary!(__tmp_90 = [1, 2, 3,]) as *const i32),
                            3
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_91,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            &raw mut __tmp_91,
                            (&mut c.__base as *mut std_pmr_memory_resource)
                        )
                    )),
                )
            }
        );
        {
            temporary!(__tmp_92: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_92 = 0);
                std_deque_int__std_pmr_polymorphic_allocator_int__::push_front_49(
                    LvalueRef::bind(&raw mut d),
                    RvalueRef::bind(&mut __tmp_92),
                )
            })
        };
        {
            match (({
                let mut __tmp_94 = {
                    (std_deque_int__std_pmr_polymorphic_allocator_int__::size(LvalueRef::bind(
                        &raw const d,
                    )) as u64)
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_94));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_93,) => {
                    (*__tmp_93).put(
                        (*((std_deque_int__std_pmr_polymorphic_allocator_int__::operator_index_37(
                            LvalueRef::bind(&raw mut d),
                            3_usize,
                        ))
                        .as_ptr() as *mut i32)),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
        object!(
            t,
            (std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__),
            |t| {
                temporary!(__tmp_96: [ i32 ; 3] = ZeroInitialization::zero_init());
                temporary!(__tmp_95: CxxInitializerList<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_97: std_pmr_polymorphic_allocator_int_ = ZeroInitialization::zero_init());
                std_set_int__std_less_int___std_pmr_polymorphic_allocator_int__::constructor_13(
                    t,
                    ParameterObject::bind(temporary!(
                        __tmp_95 = CxxInitializerList::new(
                            (temporary!(__tmp_96 = [3, 1, 2,]) as *const i32),
                            3
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_97,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            &raw mut __tmp_97,
                            (&mut c.__base as *mut std_pmr_memory_resource)
                        )
                    )),
                )
            }
        );
        {
            temporary!(__tmp_100: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());
            {
                match (({
                    let mut __tmp_99 = {
                        ( * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_100 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut t . __base ) , ) ) ) ) ) , ) ).as_ptr() as *const i32 ) )
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((__tmp_99));
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_98,) => {
                        (( * __tmp_98 ) ).put((( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_pmr_polymorphic_allocator_int___true_::size ( LvalueRef::bind(&raw const t . __base ) , ) as u64 ) ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                }
            }
        };
        object!(
            f,
            (std_forward_list_int__std_pmr_polymorphic_allocator_int__),
            |f| {
                temporary!(__tmp_102: [ i32 ; 2] = ZeroInitialization::zero_init());
                temporary!(__tmp_101: CxxInitializerList<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_103: std_pmr_polymorphic_allocator_int_ = ZeroInitialization::zero_init());
                std_forward_list_int__std_pmr_polymorphic_allocator_int__::constructor_6(
                    f,
                    ParameterObject::bind(temporary!(
                        __tmp_101 = CxxInitializerList::new(
                            (temporary!(__tmp_102 = [3, 1,]) as *const i32),
                            2
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_103,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            &raw mut __tmp_103,
                            (&mut c.__base as *mut std_pmr_memory_resource)
                        )
                    )),
                )
            }
        );
        {
            {
                let mut __tmp_104 = {
                    (*((std_forward_list_int__std_pmr_polymorphic_allocator_int__::front_30(
                        LvalueRef::bind(&raw mut f),
                    ))
                    .as_ptr() as *mut i32))
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_104));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
        object!(vs, (CxxVector<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___> ), |vs| { temporary!(__tmp_105: std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ = ZeroInitialization::zero_init());Constructor::construct((vs), ((temporary!(__tmp_105, std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::constructor_2(&raw mut __tmp_105, ( & mut c . __base as *mut std_pmr_memory_resource ) ) )).bind_lvalue_const(),))  });
        &mut *CxxVector::emplace_back(
            (&mut vs).bind_lvalue(),
            ((c"in a vector, a string that is long"
                .as_ptr()
                .cast::<[libc::c_char; 35]>() as *const [libc::c_char; 35]),),
        );
        {
            temporary!(__tmp_107: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            temporary!(__tmp_106: std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ = ZeroInitialization::zero_init());
            CxxVector::push_back((& mut vs ).bind_lvalue(), (temporary!(__tmp_106, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_10(&raw mut __tmp_106, c"x" .as_ptr() , LvalueRef::bind(temporary!(__tmp_107 = <std_pmr_polymorphic_allocator_char_ >::default() ) )) )).bind_rvalue())
        };
        {
            temporary!(__tmp_111: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            temporary!(__tmp_112: std_pmr_polymorphic_allocator_char_ = ZeroInitialization::zero_init());
            match ((((( { let _os: *mut Stream  = & mut (*match (({ let mut __tmp_110 = { ( ( ( std_pmr_polymorphic_allocator_char_::resource ( LvalueRef::bind(& ( * (temporary!(__tmp_111 = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind(&raw const (*(vs ).element((0_usize ))) ) , ) ) ) ) ) , ) ) == ( ( & mut c . __base as *mut std_pmr_memory_resource ) ) ) )  }; {((*libcc2rs::cout_unsafe()) ).put((__tmp_110 ));&raw mut ((*libcc2rs::cout_unsafe()) )} }  as *mut Stream ),) { (__tmp_109,) => { {(( * __tmp_109 ) ).put((( ( ( std_pmr_polymorphic_allocator_char_::resource ( LvalueRef::bind(& ( * (temporary!(__tmp_112 = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::get_allocator ( LvalueRef::bind(&raw const (*(vs ).element((1_usize ))) ) , ) ) ) ) ) , ) ) == ( ( & mut c . __base as *mut std_pmr_memory_resource ) ) ) ) ));&mut (( * __tmp_109 ) )} } }) ; let _s: *const std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__  = & (*(vs ).element((0_usize ))) ; operator_shl_92 ( LvalueRef ::bind ( _os ) , LvalueRef ::bind ( _s ) , ) } ) ).as_ptr() as *mut Stream )  as *mut Stream ),) { (__tmp_108,) => { {(( * __tmp_108 ) ).put((( '\n' as libc::c_char ) ));} } }
        };
        object!(
            l1,
            (std_list_int__std_pmr_polymorphic_allocator_int__),
            |l1| {
                temporary!(__tmp_114: [ i32 ; 2] = ZeroInitialization::zero_init());
                temporary!(__tmp_113: CxxInitializerList<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_115: std_pmr_polymorphic_allocator_int_ = ZeroInitialization::zero_init());
                std_list_int__std_pmr_polymorphic_allocator_int__::constructor_6(
                    l1,
                    ParameterObject::bind(temporary!(
                        __tmp_113 = CxxInitializerList::new(
                            (temporary!(__tmp_114 = [1, 2,]) as *const i32),
                            2
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_115,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            &raw mut __tmp_115,
                            (&mut c.__base as *mut std_pmr_memory_resource)
                        )
                    )),
                )
            }
        );
        object!(
            l2,
            (std_list_int__std_pmr_polymorphic_allocator_int__),
            |l2| {
                temporary!(__tmp_117: [ i32 ; 1] = ZeroInitialization::zero_init());
                temporary!(__tmp_116: CxxInitializerList<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_118: std_pmr_polymorphic_allocator_int_ = ZeroInitialization::zero_init());
                std_list_int__std_pmr_polymorphic_allocator_int__::constructor_6(
                    l2,
                    ParameterObject::bind(temporary!(
                        __tmp_116 = CxxInitializerList::new(
                            (temporary!(__tmp_117 = [3,]) as *const i32),
                            1
                        )
                    )),
                    LvalueRef::bind(temporary!(
                        __tmp_118 = <std_pmr_polymorphic_allocator_int_>::default()
                    )),
                )
            }
        );
        assign!(l2 = RvalueRef(l1));
        {
            temporary!(__tmp_121: std_pmr_polymorphic_allocator_int_ = ZeroInitialization::zero_init());
            {
                match (({
                    let mut __tmp_120 = {
                        (std_list_int__std_pmr_polymorphic_allocator_int__::size(LvalueRef::bind(
                            &raw const l2,
                        )) as u64)
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((__tmp_120));
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_119,) => {
                        (( * __tmp_119 ) ).put((( ( ( std_pmr_polymorphic_allocator_int_::resource ( LvalueRef::bind(& ( * (temporary!(__tmp_121 = std_list_int__std_pmr_polymorphic_allocator_int__::get_allocator ( LvalueRef::bind(&raw const l2 ) , ) ) ) ) ) , ) ) == ( ( & mut c . __base as *mut std_pmr_memory_resource ) ) ) ) ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                }
            }
        };
    }
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put((c.live));
            };
            {
                (*libcc2rs::cout_unsafe()).put((c.bytes as u64));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut buf: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    object!(
        mono,
        std_pmr_monotonic_buffer_resource::constructor_3(
            (buf.as_mut_ptr() as *mut ::libc::c_void),
            ::std::mem::size_of::<[libc::c_char; 512]>(),
            null_memory_resource_105()
        )
    );
    {
        object!(
            v,
            (CxxVector<i32, std_pmr_polymorphic_allocator_int_>),
            |v| {
                temporary!(__tmp_122: std_pmr_polymorphic_allocator_int_ = ZeroInitialization::zero_init());
                Constructor::construct(
                    (v),
                    ((temporary!(
                        __tmp_122,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            &raw mut __tmp_122,
                            (&mut mono.__base as *mut std_pmr_memory_resource)
                        )
                    ))
                    .bind_lvalue_const(),),
                )
            }
        );
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (10)) {
                'for_body: {
                    CxxVector::push_back((&mut v).bind_lvalue(), (&mut ((i) * (i))).bind_rvalue());
                }
                i.postfix_inc();
            }
        }
        {
            {
                let mut __tmp_123 = { (*(v).element((9_usize))) };
                (*libcc2rs::cout_unsafe()).put((__tmp_123));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
        match ::libcc2rs::catch::<()>(&["St9bad_alloc"], || unsafe {
            throwing_vector_reserve_133(LvalueRef::bind(&mut v), 1000_usize);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<*mut std_bad_alloc>("St9bad_alloc") {
                    {
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((c"bad\n".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    };
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
    }
    {
        object!(
            m2,
            std_pmr_monotonic_buffer_resource::constructor_1(
                (&mut c.__base as *mut std_pmr_memory_resource)
            )
        );
        object!(
            l,
            (std_list_int__std_pmr_polymorphic_allocator_int__),
            |l| {
                temporary!(__tmp_124: std_pmr_polymorphic_allocator_int_ = ZeroInitialization::zero_init());
                std_list_int__std_pmr_polymorphic_allocator_int__::constructor_2(
                    l,
                    LvalueRef::bind(temporary!(
                        __tmp_124,
                        std_pmr_polymorphic_allocator_int_::constructor_2(
                            &raw mut __tmp_124,
                            (&mut m2.__base as *mut std_pmr_memory_resource)
                        )
                    )),
                )
            }
        );
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (100)) {
                'for_body: {
                    std_list_int__std_pmr_polymorphic_allocator_int__::push_back_44(
                        LvalueRef::bind(&raw mut l),
                        LvalueRef::bind(&i),
                    );
                }
                i.postfix_inc();
            }
        }
        {
            {
                {
                    let mut __tmp_125 = {
                        (std_list_int__std_pmr_polymorphic_allocator_int__::size(LvalueRef::bind(
                            &raw const l,
                        )) as u64)
                    };
                    (*libcc2rs::cout_unsafe()).put((__tmp_125));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((c.live) > (0)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put((c.live));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        object!(
            pool,
            std_pmr_unsynchronized_pool_resource::constructor_3(
                (&mut c.__base as *mut std_pmr_memory_resource)
            )
        );
        let mut p: *mut ::libc::c_void = std_pmr_memory_resource::allocate(
            LvalueRef::bind(&raw mut pool.__base),
            24_usize,
            ::std::mem::align_of::<[u128; 2]>(),
        );
        let mut q: *mut ::libc::c_void = std_pmr_memory_resource::allocate(
            LvalueRef::bind(&raw mut pool.__base),
            10000_usize,
            ::std::mem::align_of::<[u128; 2]>(),
        );
        object!(m, (std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ ), |m| { temporary!(__tmp_126: std_pmr_polymorphic_allocator_std_pair_const_int__int__ = ZeroInitialization::zero_init());std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___::constructor_7(m, LvalueRef::bind(temporary!(__tmp_126, std_pmr_polymorphic_allocator_std_pair_const_int__int__::constructor_2(&raw mut __tmp_126, ( & mut pool . __base as *mut std_pmr_memory_resource ) ) ) ))  });
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (100)) {
                'for_body: {
                    ( * ((std_map_int__int__std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(&raw mut m ) , LvalueRef ::bind ( & i ) , ) ).as_ptr() as *mut i32 ) ) = i ;
                }
                i.postfix_inc();
            }
        }
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_pmr_polymorphic_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut m . __base ) , ) ;
        std_pmr_memory_resource::deallocate(
            LvalueRef::bind(&raw mut pool.__base),
            p,
            24_usize,
            ::std::mem::align_of::<[u128; 2]>(),
        );
        std_pmr_memory_resource::deallocate(
            LvalueRef::bind(&raw mut pool.__base),
            q,
            10000_usize,
            ::std::mem::align_of::<[u128; 2]>(),
        );
        {
            {
                (*libcc2rs::cout_unsafe()).put(((c.live) > (0)));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
        std_pmr_unsynchronized_pool_resource::release(LvalueRef::bind(&raw mut pool));
        {
            {
                (*libcc2rs::cout_unsafe()).put((c.live));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    {
        object!(pool, std_pmr_synchronized_pool_resource::constructor_2());
        object!(
            a,
            std_pmr_polymorphic_allocator_int_::constructor_2(
                (&mut pool.__base as *mut std_pmr_memory_resource)
            )
        );
        let mut p: *mut i32 =
            std_pmr_polymorphic_allocator_int_::allocate(LvalueRef::bind(&raw mut a), 3_usize);
        {
            temporary!(__tmp_127: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_127 = 7);
                std_pmr_polymorphic_allocator_int_::construct_14_int_int(
                    LvalueRef::bind(&raw mut a),
                    p,
                    RvalueRef::bind(&mut __tmp_127),
                )
            })
        };
        {
            {
                (*libcc2rs::cout_unsafe()).put((*p));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
        std_pmr_polymorphic_allocator_int_::deallocate(LvalueRef::bind(&raw mut a), p, 3_usize);
    }
    let mut old: *mut std_pmr_memory_resource =
        set_default_resource_109((&mut c.__base as *mut std_pmr_memory_resource));
    {
        object!(
            v,
            (CxxVector<libc::c_char, std_pmr_polymorphic_allocator_char_>),
            |v| Constructor::construct((v), ((100_usize),))
        );
        {
            {
                (*libcc2rs::cout_unsafe()).put((c.live));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    set_default_resource_109(old);
    {
        {
            (*libcc2rs::cout_unsafe()).put((c.live));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    0
}pub unsafe fn allocator_traits_allocate_1 ( allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >, mut size : usize , ) -> *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___{
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    return std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::allocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , size , ) ;
}pub unsafe fn allocator_traits_allocate_3 ( allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >, mut size : usize , ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____{
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ );
    return std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::allocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , size , ) ;
}pub unsafe fn allocator_traits_allocate_5 ( allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >, mut size : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__{
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ );
    return std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::allocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , size , ) ;
}
pub unsafe fn allocator_traits_allocate_7(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_int_>,
    mut size: usize,
) -> *mut i32 {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_int_);
    return std_pmr_polymorphic_allocator_int_::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_9(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__>,
    mut size: usize,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator =
        (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__);
    return std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_11(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__>,
    mut size: usize,
) -> *mut std___cpp2rust_forward_node_int_ {
    let allocator = (allocator.as_ptr()
        as *mut std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__);
    return std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_13(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__>,
    mut size: usize,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator =
        (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__);
    return std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_allocate_15(
    allocator: LvalueRef<
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___,
    >,
    mut size: usize,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = (allocator.as_ptr()
        as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___);
    return std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___::allocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , size , ) ;
}
pub unsafe fn allocator_traits_allocate_96(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut size: usize,
) -> *mut libc::c_char {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    return std_pmr_polymorphic_allocator_char_::allocate(
        LvalueRef::bind(&raw mut (*allocator)),
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_2(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
    mut pointer : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::deallocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , pointer , size , ) ;
}
pub unsafe fn allocator_traits_deallocate_4(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >,
    mut pointer : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ );
    std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::deallocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , pointer , size , ) ;
}
pub unsafe fn allocator_traits_deallocate_6(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >,
    mut pointer : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ );
    std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::deallocate ( LvalueRef::bind(&raw mut ( * allocator ) ) , pointer , size , ) ;
}
pub unsafe fn allocator_traits_deallocate_8(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_int_>,
    mut pointer: *mut i32,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_int_);
    std_pmr_polymorphic_allocator_int_::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_10(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__>,
    mut pointer: *mut std___cpp2rust_tree_node_int_,
    mut size: usize,
) {
    let allocator =
        (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__);
    std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_12(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__>,
    mut pointer: *mut std___cpp2rust_forward_node_int_,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr()
        as *mut std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__);
    std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_14(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__>,
    mut pointer: *mut std___cpp2rust_list_node_int_,
    mut size: usize,
) {
    let allocator =
        (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__);
    std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_16(
    allocator: LvalueRef<
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___,
    >,
    mut pointer: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr()
        as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___);
    std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn allocator_traits_deallocate_98(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut pointer: *mut libc::c_char,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    std_pmr_polymorphic_allocator_char_::deallocate(
        LvalueRef::bind(&raw mut (*allocator)),
        pointer,
        size,
    );
}
pub unsafe fn __allocator_construct_134(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut object: *mut libc::c_char,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    std_pmr_polymorphic_allocator_char_::construct_14_char(
        LvalueRef::bind(&raw mut (*allocator)),
        object,
    );
}
pub unsafe fn allocator_traits_construct_97(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_char_>,
    mut object: *mut libc::c_char,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_char_);
    __allocator_construct_134(0, LvalueRef::bind(allocator), object);
}
pub unsafe fn __allocator_destroy_135(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
    mut object : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::destroy_15_struct_std___cpp2rust_list_node_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____ ( LvalueRef::bind(&raw mut ( * allocator ) ) , object , ) ;
}
pub unsafe fn __allocator_destroy_136(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ );
    std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____::destroy_15_struct_std___cpp2rust_tree_node_struct_std_pair_const_int__class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_______ ( LvalueRef::bind(&raw mut ( * allocator ) ) , object , ) ;
}
pub unsafe fn __allocator_destroy_137(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >,
    mut object : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ );
    std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___::destroy_15_struct_std___cpp2rust_hash_node_struct_std_pair_const_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char_____int___ ( LvalueRef::bind(&raw mut ( * allocator ) ) , object , ) ;
}
pub unsafe fn __allocator_destroy_138(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_int_>,
    mut object: *mut i32,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_int_);
    std_pmr_polymorphic_allocator_int_::destroy_15_int(
        LvalueRef::bind(&raw mut (*allocator)),
        object,
    );
}
pub unsafe fn __allocator_destroy_139(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__>,
    mut object: *mut std___cpp2rust_tree_node_int_,
) {
    let allocator =
        (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__);
    std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__::destroy_15_struct_std___cpp2rust_tree_node_int_ ( LvalueRef::bind(&raw mut ( * allocator ) ) , object , ) ;
}
pub unsafe fn __allocator_destroy_140(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__>,
    mut object: *mut std___cpp2rust_forward_node_int_,
) {
    let allocator = (allocator.as_ptr()
        as *mut std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__);
    std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__::destroy_15_struct_std___cpp2rust_forward_node_int_ ( LvalueRef::bind(&raw mut ( * allocator ) ) , object , ) ;
}
pub unsafe fn __allocator_destroy_141(
    mut _a0: i32,
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__>,
    mut object: *mut std___cpp2rust_list_node_int_,
) {
    let allocator =
        (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__);
    std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__::destroy_15_struct_std___cpp2rust_list_node_int_ ( LvalueRef::bind(&raw mut ( * allocator ) ) , object , ) ;
}
pub unsafe fn __allocator_destroy_142(
    mut _a0: i32,
    allocator: LvalueRef<
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___,
    >,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
) {
    let allocator = (allocator.as_ptr()
        as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___);
    std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___::destroy_15_struct_std___cpp2rust_tree_node_struct_std_pair_const_int__int___ ( LvalueRef::bind(&raw mut ( * allocator ) ) , object , ) ;
}
pub unsafe fn allocator_traits_destroy_38(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ >,
    mut object : *mut std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ );
    __allocator_destroy_135(0, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_40(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ >,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____ );
    __allocator_destroy_136(0, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_42(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ >,
    mut object : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___ );
    __allocator_destroy_137(0, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_44(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_int_>,
    mut object: *mut i32,
) {
    let allocator = (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_int_);
    __allocator_destroy_138(0, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_46(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__>,
    mut object: *mut std___cpp2rust_tree_node_int_,
) {
    let allocator =
        (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_int__);
    __allocator_destroy_139(0, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_48(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__>,
    mut object: *mut std___cpp2rust_forward_node_int_,
) {
    let allocator = (allocator.as_ptr()
        as *mut std_pmr_polymorphic_allocator_std___cpp2rust_forward_node_int__);
    __allocator_destroy_140(0, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_50(
    allocator: LvalueRef<std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__>,
    mut object: *mut std___cpp2rust_list_node_int_,
) {
    let allocator =
        (allocator.as_ptr() as *mut std_pmr_polymorphic_allocator_std___cpp2rust_list_node_int__);
    __allocator_destroy_141(0, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_52(
    allocator: LvalueRef<
        std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___,
    >,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
) {
    let allocator = (allocator.as_ptr()
        as *mut std_pmr_polymorphic_allocator_std___cpp2rust_tree_node_std_pair_const_int__int___);
    __allocator_destroy_142(0, LvalueRef::bind(allocator), object);
}
pub unsafe fn throwing___throw_length_error_99(mut what: *const libc::c_char) {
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
                Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
            }),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn throwing___throw_out_of_range_95(mut what: *const libc::c_char) {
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
                Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
            }),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn pair_construct_131(
    __return: *mut (
        i32,
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
    ),
    first: RvalueRef<i32>,
    second: RvalueRef<
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__,
    >,
) {
    let first = (first.as_ptr() as *mut i32);
    let second = (second.as_ptr()
        as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__);
    {
        (&raw mut (*__return).0).write((*first));
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(&raw mut (*__return).1, RvalueRef::bind(second )) ;
    };
    return;
}
pub unsafe fn char_traits_eq_94(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    return (((*a) as i32) == ((*b) as i32));
}
pub unsafe fn char_traits_lt_87(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = (a.as_ptr() as *const libc::c_char);
    let b = (b.as_ptr() as *const libc::c_char);
    {
        return ((((*a) as u8) as i32) < (((*b) as u8) as i32));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn throwing_vector_reserve_133(
    self_: LvalueRef<CxxVector<i32, std_pmr_polymorphic_allocator_int_>>,
    mut n: usize,
) {
    let self_ = (self_.as_ptr() as *mut CxxVector<i32, std_pmr_polymorphic_allocator_int_>);
    if ((n) > ((*self_).max_size())) {
        throwing___throw_length_error_99(c"vector::reserve".as_ptr());
    }
    CxxVector::reserve((self_).bind_lvalue(), (n));
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ , (*const [ libc::c_char ; 35] ,), OrphanRuleMarker> for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ { unsafe fn emplace_construct ( a: LvalueRef<std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ >, p: *mut Self , __args: (*const [ libc::c_char ; 35] ,) ) { let (args,) = __args; let a = (a.as_ptr() as *mut std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ ); & ( std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___::construct_14_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____const_char__ref_arr35arr ( LvalueRef::bind(&raw mut ( * a ) ) , p , args , ) ) ;
} }
impl Cpp17Allocator for std_pmr_polymorphic_allocator_char_ {
    type ValueType = libc::c_char;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut libc::c_char {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut libc::c_char, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        __return.write(Self::select_on_container_copy_construction(
            LvalueRef::bind(&raw const (*a)),
        ));
    }
}
impl Cpp17Allocator for std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { type ValueType = (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = FalseType ; type PropagateOnContainerMoveAssignment = FalseType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = FalseType ; unsafe fn allocate ( a: LvalueRef<Self >, n: usize , ) -> *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) { let a = (a.as_ptr() as *mut Self ); Self::allocate ( LvalueRef::bind(&raw mut ( * a ) ) , n , ) } unsafe fn deallocate ( a: LvalueRef<Self >, p: *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) , n: usize , ) { let a = (a.as_ptr() as *mut Self ); & ( Self::deallocate ( LvalueRef::bind(&raw mut ( * a ) ) , p , n , ) ) ;
} unsafe fn select_on_container_copy_construction ( __return: *mut Self , a: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); __return .write ( Self::select_on_container_copy_construction ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ;
} }
impl Cpp17Allocator for std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
    type ValueType = (i32, i32);
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut (i32, i32) {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut (i32, i32), n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        __return.write(Self::select_on_container_copy_construction(
            LvalueRef::bind(&raw const (*a)),
        ));
    }
}
impl Cpp17Allocator for std_pmr_polymorphic_allocator_int_ {
    type ValueType = i32;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    unsafe fn allocate(a: LvalueRef<Self>, n: usize) -> *mut i32 {
        let a = (a.as_ptr() as *mut Self);
        Self::allocate(LvalueRef::bind(&raw mut (*a)), n)
    }
    unsafe fn deallocate(a: LvalueRef<Self>, p: *mut i32, n: usize) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::deallocate(LvalueRef::bind(&raw mut (*a)), p, n));
    }
    unsafe fn select_on_container_copy_construction(
        __return: *mut Self,
        a: LvalueRef<Const<Self>>,
    ) {
        let a = (a.as_ptr() as *const Self);
        __return.write(Self::select_on_container_copy_construction(
            LvalueRef::bind(&raw const (*a)),
        ));
    }
}
impl Cpp17Allocator for std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { type ValueType = (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = FalseType ; type PropagateOnContainerMoveAssignment = FalseType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = FalseType ; unsafe fn allocate ( a: LvalueRef<Self >, n: usize , ) -> *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) { let a = (a.as_ptr() as *mut Self ); Self::allocate ( LvalueRef::bind(&raw mut ( * a ) ) , n , ) } unsafe fn deallocate ( a: LvalueRef<Self >, p: *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) , n: usize , ) { let a = (a.as_ptr() as *mut Self ); & ( Self::deallocate ( LvalueRef::bind(&raw mut ( * a ) ) , p , n , ) ) ;
} unsafe fn select_on_container_copy_construction ( __return: *mut Self , a: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); __return .write ( Self::select_on_container_copy_construction ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { type IndirectionResult = LvalueRef<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (i32, std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_forward_iterator_int__false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_forward_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Cpp17AllocatorDestroy<i32> for std_pmr_polymorphic_allocator_int_ {
    unsafe fn destroy(a: LvalueRef<Self>, p: *mut i32) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::destroy_15_int(LvalueRef::bind(&raw mut (*a)), p));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(__return, LvalueRef::bind(args )) ;
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(__return, RvalueRef::bind(args )) ;
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)>
    for std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_3(__return, LvalueRef::bind(args )) ;
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_hash_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_equal_to_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_pmr_polymorphic_allocator_int_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Cpp17AllocatorConstruct<i32, (LvalueRef<Const<i32>>,)> for std_pmr_polymorphic_allocator_int_ {
    unsafe fn construct(a: LvalueRef<Self>, p: *mut i32, __args: (LvalueRef<Const<i32>>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *const i32);
        &(Self::construct_14_int_const_int_ref(
            LvalueRef::bind(&raw mut (*a)),
            p,
            LvalueRef::bind(args),
        ));
    }
    unsafe fn construct_at(
        __return: *mut i32,
        a: LvalueRef<Self>,
        __args: (LvalueRef<Const<i32>>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *const i32);
        __return.write((*args));
    }
}
impl Cpp17AllocatorDestroy<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ > for std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn destroy ( a: LvalueRef<Self >, p: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , ) { let a = (a.as_ptr() as *mut Self ); & ( Self::destroy_15_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(&raw mut ( * a ) ) , p , ) ) ;
} }
impl Cpp17Allocator for std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { type ValueType = std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ; type DifferenceType = isize ; type SizeType = usize ; type PropagateOnContainerCopyAssignment = FalseType ; type PropagateOnContainerMoveAssignment = FalseType ; type PropagateOnContainerSwap = FalseType ; type IsAlwaysEqual = FalseType ; unsafe fn allocate ( a: LvalueRef<Self >, n: usize , ) -> *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ { let a = (a.as_ptr() as *mut Self ); Self::allocate ( LvalueRef::bind(&raw mut ( * a ) ) , n , ) } unsafe fn deallocate ( a: LvalueRef<Self >, p: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , n: usize , ) { let a = (a.as_ptr() as *mut Self ); & ( Self::deallocate ( LvalueRef::bind(&raw mut ( * a ) ) , p , n , ) ) ;
} unsafe fn select_on_container_copy_construction ( __return: *mut Self , a: LvalueRef<Const<Self >>, ) { let a = (a.as_ptr() as *const Self ); __return .write ( Self::select_on_container_copy_construction ( LvalueRef::bind(&raw const ( * a ) ) , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Cpp17AllocatorConstruct<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , (RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >,)> for std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn construct ( a: LvalueRef<Self >, p: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , __args: (RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >,) ) { let (args,) = __args; let a = (a.as_ptr() as *mut Self ); let args = (args.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); & ( Self::construct_14_class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char____class_std_basic_string_char__struct_std_char_traits_char___class_std_pmr_polymorphic_allocator_char___ ( LvalueRef::bind(&raw mut ( * a ) ) , p , RvalueRef ::bind ( args ) , ) ) ;
} unsafe fn construct_at ( __return: *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ , a: LvalueRef<Self >, __args: (RvalueRef<std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ >,) ) { let (args,) = __args; let a = (a.as_ptr() as *mut Self ); let args = (args.as_ptr() as *mut std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__ ); std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char__::constructor_4(__return, RvalueRef::bind(args )) ;
} }
impl Cpp17AllocatorConstruct<i32, (RvalueRef<i32>,)> for std_pmr_polymorphic_allocator_int_ {
    unsafe fn construct(a: LvalueRef<Self>, p: *mut i32, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        &(Self::construct_14_int_int(LvalueRef::bind(&raw mut (*a)), p, RvalueRef::bind(args)));
    }
    unsafe fn construct_at(__return: *mut i32, a: LvalueRef<Self>, __args: (RvalueRef<i32>,)) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut Self);
        let args = (args.as_ptr() as *mut i32);
        __return.write((*args));
    }
}
impl Cpp17AllocatorDestroy<libc::c_char> for std_pmr_polymorphic_allocator_char_ {
    unsafe fn destroy(a: LvalueRef<Self>, p: *mut libc::c_char) {
        let a = (a.as_ptr() as *mut Self);
        &(Self::destroy_15_char(LvalueRef::bind(&raw mut (*a)), p));
    }
}
impl Cpp17AllocatorConstruct<libc::c_char, ()> for std_pmr_polymorphic_allocator_char_ {
    unsafe fn construct(a: LvalueRef<Self>, p: *mut libc::c_char, __args: ()) {
        let () = __args;
        let a = (a.as_ptr() as *mut Self);
        &(Self::construct_14_char(LvalueRef::bind(&raw mut (*a)), p));
    }
    unsafe fn construct_at(__return: *mut libc::c_char, a: LvalueRef<Self>, __args: ()) {
        let () = __args;
        let a = (a.as_ptr() as *mut Self);
        __return.write((0 as libc::c_char));
    }
}
impl Constructor<()> for std_pmr_polymorphic_allocator_char_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_pmr_polymorphic_allocator_char_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_pmr_polymorphic_allocator_std_pair_const_int__int__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_forward_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_pmr_polymorphic_allocator_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char___ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_pmr_polymorphic_allocator_char_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_pmr_polymorphic_allocator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_pmr_polymorphic_allocator_std_pair_const_int__int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_pmr_polymorphic_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int__ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_int__std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_forward_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl CopyAssignable for std_deque_int__std_pmr_polymorphic_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_int__std_pmr_polymorphic_allocator_int__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_deque_int__std_pmr_polymorphic_allocator_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_int__std_pmr_polymorphic_allocator_int__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_forward_list_int__std_pmr_polymorphic_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_forward_list_int__std_pmr_polymorphic_allocator_int__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_forward_list_int__std_pmr_polymorphic_allocator_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_forward_list_int__std_pmr_polymorphic_allocator_int__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_list_int__std_pmr_polymorphic_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_int__std_pmr_polymorphic_allocator_int__::copy_assign is never defined"
        )
    }
}
impl CopyAssignable for std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_list_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____std_pmr_polymorphic_allocator_std_basic_string_char__std_char_traits_char___std_pmr_polymorphic_allocator_char____::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut allocator_arg_0);
    libcc2rs::LazyStatic::get(&raw mut npos_90);
    libcc2rs::LazyStatic::get(&raw mut memory_order_seq_cst_100);
    libcc2rs::LazyStatic::get(&raw mut __max_pools_126);
}
