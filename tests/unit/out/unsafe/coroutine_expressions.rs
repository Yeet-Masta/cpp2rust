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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { type DifferenceType = i64 ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { type DifferenceType = i64 ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub unsafe fn __invoke_0(f: RvalueRef<FnPtr<fn()>>) {
    let f = f.as_ptr() as *mut FnPtr<fn()>;
    {
        (*f).call();
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: EmptyObject,
}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr()
            as *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return libcc2rs::is_lt(StrongOrdering::from((*a).compare_chars((*b).chars())));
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_typeid {
    pub __base: std_exception,
}
impl std_bad_typeid {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_typeid>(c"St10bad_typeid"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_typeid>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_typeid::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_typeid,
                __base
            ) as *const std_bad_typeid))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_typeid>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_typeid,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_typeid {
    unsafe fn delete_virtual(__p: *mut std_bad_typeid) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_typeid {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_typeid>) {
        let __p = this.as_ptr() as *mut std_bad_typeid;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_typeid {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_typeid;
        return c"std::bad_typeid".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_typeid>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_typeid;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_typeid>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_typeid;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_typeid::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_function_call {
    pub __base: std_exception,
}
impl std_bad_function_call {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_function_call>(c"St17bad_function_call"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_function_call>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_function_call::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_function_call,
                __base
            )
                as *const std_bad_function_call))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_function_call>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_function_call,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_function_call {
    unsafe fn delete_virtual(__p: *mut std_bad_function_call) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_function_call {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_function_call>) {
        let __p = this.as_ptr() as *mut std_bad_function_call;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_function_call {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_function_call;
        return c"bad_function_call".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_function_call>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_function_call;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_function_call>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_function_call;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_function_call::__VTABLE_0));
    }
}
impl std_function_int__int__ {
    pub unsafe fn constructor_5_1(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        (&raw mut (*this).callable_).write(
            std_function_int__int__::make_17_class__lambda_at_coroutine_expressions_cpp_91_32_(
                RvalueRef::bind(f),
            ),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_int__int__ {
    callable_: *mut std___cpp2rust_callable_base_int__int_,
}
impl std_function_int__int__ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.as_ptr() as *const std_function_int__int__;
        if ((*this).callable_).is_null() {
            throwing___throw_bad_function_call_1();
        }
        return std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
    }
    unsafe fn make_17_class__lambda_at_coroutine_expressions_cpp_91_32_(
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        {}
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::constructor_2(__p, RvalueRef::bind(f )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
}
impl Destructible for std_function_int__int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_int__int__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_int__int_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_callable_base_int__int_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_int__int_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_int__int_>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_int__int_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_int__int_) {
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        let __p = __p as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_ {
    pub __base: std___cpp2rust_callable_base_int__int_,
    f_: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_,
            >(c"St19__cpp2rust_callableIZ5exprsvE3$_0iJiEE"),
            __cast: |__this, __type| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  ;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>() { return __p.cast(); }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| unsafe {
                std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_, __base) as *mut std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  ), __a0,)
            },
            clone: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  ), )
            },
            type_: |__this| unsafe {
                std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_int__int_  , std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_, __base) as *const std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  ), )
            },
        };
    pub unsafe fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  , __base) as *mut std___cpp2rust_callable_base_int__int_  ), __a0,)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>,
        >,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  , __base) as *const std___cpp2rust_callable_base_int__int_  ), )
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  , __base) as *const std___cpp2rust_callable_base_int__int_  ), )
    }
}
impl std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_int__int_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_ {
    pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>) {
        let f = f.as_ptr() as *const FnPtr<fn(i32) -> i32>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).copy_from());
    }
    pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
        std___cpp2rust_callable_base_int__int_::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*f).move_from());
    }
    pub unsafe fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_;
        {
            return (*this).f_.call(args);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_callable_base_int__int_ {
        let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  ;
        return base_ptr!(
            {
                let __p: *mut std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_ >::zero_init()));
                std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
                __p
            },
            __base
        ) as *mut std___cpp2rust_callable_base_int__int_;
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  ;
        return LvalueRef::bind(
            (type_info_of_2(c"Z5exprsvE3$_0".as_ptr())).as_ptr() as *const std_type_info
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_>,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_  ;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_;
        std___cpp2rust_callable_base_int__int_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_coroutine_expressions_cpp_91_32___int__int_::__VTABLE_0));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple__ {
    __empty: EmptyObject,
}
impl std_tuple__ {
    pub unsafe fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_ptr() as *mut std_tuple__;
        let _a0 = _a0.as_ptr() as *mut std_tuple__;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}pub unsafe fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_2_1(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_4 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_5 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_6(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_7(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_8(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_9(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_10(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_11(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value =  value.as_ptr() as *const (Vec<libc::c_char>, i32)  ; return LvalueRef ::bind ( & (  * value   ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, i32)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = ( * this ) . __node_ ; __cpp2rust_delete_6 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_coroutine_handle_void_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: *mut ::libc::c_void) {
        (&raw mut (*this).address_).write(std::ptr::null_mut());
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        mut _a0: *mut ::libc::c_void,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_ptr() as *mut std_coroutine_handle_void_;
        (*this).address_ = std::ptr::null_mut();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn address(this: LvalueRef<Const<Self>>) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return (*this).address_;
    }
    pub unsafe fn from_address(mut address: *mut ::libc::c_void) -> std_coroutine_handle_void_ {
        let mut result: std_coroutine_handle_void_ = <std_coroutine_handle_void_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return !(((*this).address_).is_null());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        return libcc2rs::coroutine::done((*this).address_);
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::resume((*this).address_);
    }
    pub unsafe fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_coroutine_handle_void_;
        libcc2rs::coroutine::destroy((*this).address_);
    }
}
impl Default for std_coroutine_handle_void_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_void_ {
                address_: std::ptr::null_mut(),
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
pub struct std_coroutine_handle_Job_promise_type_ {
    address_: *mut ::libc::c_void,
}
impl std_coroutine_handle_Job_promise_type_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn from_address(
        mut address: *mut ::libc::c_void,
    ) -> std_coroutine_handle_Job_promise_type_ {
        let mut result: std_coroutine_handle_Job_promise_type_ =
            <std_coroutine_handle_Job_promise_type_>::default();
        result.address_ = address;
        return result;
    }
    pub unsafe fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_ptr() as *const std_coroutine_handle_Job_promise_type_;
        return std_coroutine_handle_void_::from_address((*this).address_);
    }
}
impl Default for std_coroutine_handle_Job_promise_type_ {
    fn default() -> Self {
        unsafe {
            std_coroutine_handle_Job_promise_type_ {
                address_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_suspend_never {
    __empty: EmptyObject,
}
impl std_suspend_never {
    pub unsafe fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_suspend_never;
        return true;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *const std_suspend_never;
    }
    pub unsafe fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_suspend_never;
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
            LvalueRef::bind((generic_category_13()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_13()).as_ptr() as *const std_error_category),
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
            LvalueRef::bind((system_category_14()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_14()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_15(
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
            temporary!(__tmp_0: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_0 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_15(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(condition))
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
            let mut __tmp_1 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_1,
                (0..).take_while(|&i| *(__tmp_1).add(i) != 0).count() + 1,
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
            let mut __tmp_2 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_2,
                (0..).take_while(|&i| *(__tmp_2).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_13()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_13() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_16);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_16)).__base);
}
pub unsafe fn system_category_14() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_17);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_17)).__base);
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
            temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_3,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_3,)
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
            temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_4 = {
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
                                __tmp_5,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_5,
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
            temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_6 = std::slice::from_raw_parts(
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
            temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_7 = std::slice::from_raw_parts(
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
static mut category_16: libcc2rs::LazyStatic<std___cpp2rust_generic_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_16,
                )))
            });
            __static
        }
    });
static mut category_17: libcc2rs::LazyStatic<std___cpp2rust_system_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_17,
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) { let args =  args.as_ptr() as *const (Vec<libc::c_char>, i32)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( &raw mut (*this).value , ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i32) >, ) { let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); move_keyed_pair( &raw mut (*this).value , (args ).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<libc::c_char> >, ) { let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace( &mut ( * key )  , vec![0]) ) ;
(&raw mut (*&raw mut (*this).value).1).write(0_i32 ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, i32),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); move_keyed_pair( &raw mut (*this).value , (& mut ( * _a0 ) . value ).bind_rvalue()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
pub unsafe fn __cpp2rust_tree_next_18(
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
    'loop_: while (link) == ((*parent).right) {
        link = parent;
        parent = (*parent).parent;
    }
    return if ((*link).right) != (parent) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_19(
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
    'loop_: while (link) == ((*parent).left) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_20(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if (parent) == (header) {
        (*header).parent = to;
    } else if (from) == ((*parent).left) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_21(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_20(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_22(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_20(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_23(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if (parent) == (header) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if (parent) == ((*header).left) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if (parent) == ((*header).right) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = (parent) == ((*grandparent).left);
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
            if (link) == ((*parent).right) {
                __cpp2rust_tree_rotate_left_21(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_22(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_22(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_21(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, i32) > { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, i32) { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; return   & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value as *mut (Vec<libc::c_char>, i32)   ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; ( * this ) . __link_ = __cpp2rust_tree_next_18 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ =   * this   ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_18 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_24(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    allocator_: CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_7 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; __cpp2rust_delete_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_8 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = & position ; temporary!(__tmp_8 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_24 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_8 ) , ) }   ) } { 'for_body: { { temporary!(__tmp_9: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_9 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_19 ( parent , ) ;
} return if std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_23 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; { return { temporary!(__tmp_10: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_10, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_10 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Vec<libc::c_char>  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_11 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_10 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___int__value_compare {
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ , }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; return LvalueRef ::bind ( { temporary!(__tmp_11: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_11, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::try_emplace_11 ( LvalueRef::bind(this ) , &raw mut __tmp_11 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_11 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::__try_emplace_18_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_18_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_12: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  =   { temporary!(__tmp_12 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_12 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {
    __empty: EmptyObject,
}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: *mut std___cpp2rust_thread_main,
    ) {
        let this = this.as_ptr() as *const std_default_delete_std___cpp2rust_thread_main_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_thread_main>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_thread_main;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_V_ {
    __empty: EmptyObject,
}
impl std_default_delete_V_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut V) {
        let this = this.as_ptr() as *const std_default_delete_V_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<V>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = __p as *mut V;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_W_ {
    __empty: EmptyObject,
}
impl std_default_delete_W_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut W) {
        let this = this.as_ptr() as *const std_default_delete_W_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<W>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut V;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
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
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    pub pointer_: *mut std___cpp2rust_thread_main,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub unsafe fn constructor_2(this: *mut Self, mut p: *mut std___cpp2rust_thread_main , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut std___cpp2rust_thread_main , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_  ; let mut deleter : std_default_delete_std___cpp2rust_thread_main_ = <std_default_delete_std___cpp2rust_thread_main_ >::default() ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_W_ptr__std_default_delete_W___true_ {
    pub pointer_: *mut W,
}
impl std___unique_ptr_data_W_ptr__std_default_delete_W___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut W) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut W) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_W_ptr__std_default_delete_W___true_;
        let mut deleter: std_default_delete_W_ = <std_default_delete_W_>::default();
        std_default_delete_W_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std___unique_ptr_data_V_ptr__std_default_delete_V___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut V,
        _a1: LvalueRef<std___unique_ptr_data_W_ptr__std_default_delete_W___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = _a1.as_ptr() as *mut std___unique_ptr_data_W_ptr__std_default_delete_W___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_V_ptr__std_default_delete_V___true_ {
    pub pointer_: *mut V,
}
impl std___unique_ptr_data_V_ptr__std_default_delete_V___true_ {
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut V) {
        let this = this.as_ptr() as *mut std___unique_ptr_data_V_ptr__std_default_delete_V___true_;
        let mut deleter: std_default_delete_V_ = <std_default_delete_V_>::default();
        std_default_delete_V_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_thread_main) {
        std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        let mut p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =  this.as_ptr() as *mut std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut std___cpp2rust_thread_main = (*this).data_.pointer_;
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_V__std_default_delete_V__ {
    pub unsafe fn constructor_7_1(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_W__std_default_delete_W__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_W__std_default_delete_W__;
        std___unique_ptr_data_V_ptr__std_default_delete_V___true_::constructor_4_1(
            &raw mut (*this).data_,
            base_ptr!(
                std_unique_ptr_W__std_default_delete_W__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base
            ) as *mut V,
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_V__std_default_delete_V__ {
    data_: std___unique_ptr_data_V_ptr__std_default_delete_V___true_,
}
impl std_unique_ptr_V__std_default_delete_V__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut V {
        let this = this.as_ptr() as *const std_unique_ptr_V__std_default_delete_V__;
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_V__std_default_delete_V__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_V__std_default_delete_V__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut V = (*this).data_.pointer_;
                std___unique_ptr_data_V_ptr__std_default_delete_V___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_W__std_default_delete_W__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut W) {
        std___unique_ptr_data_W_ptr__std_default_delete_W___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_W__std_default_delete_W__ {
    data_: std___unique_ptr_data_W_ptr__std_default_delete_W___true_,
}
impl std_unique_ptr_W__std_default_delete_W__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut W {
        let this = this.as_ptr() as *mut std_unique_ptr_W__std_default_delete_W__;
        let mut p: *mut W = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_W__std_default_delete_W__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_W__std_default_delete_W__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut W = (*this).data_.pointer_;
                std___unique_ptr_data_W_ptr__std_default_delete_W___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn make_unique_25(__return: *mut std_unique_ptr_W__std_default_delete_W__) {
    std_unique_ptr_W__std_default_delete_W__::constructor_3_1(__return, {
        let __p: *mut W = Box::leak(Box::new(<W>::zero_init()));
        W::constructor_1(__p);
        __p
    });
    return;
}
pub unsafe fn make_unique_26(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
impl std_shared_ptr_Loc_ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut Loc_27) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_)
            .write(std_shared_ptr_Loc_::__new_block_40_struct_Loc(p, FalseType));
        std_shared_ptr_Loc_::__share_this_44_struct_Loc(LvalueRef::bind(this), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_shared_ptr_Loc_ {
    pointer_: *mut Loc_27,
    block_: *mut std___control_block,
}
impl std_shared_ptr_Loc_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_Loc_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_Loc_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std_shared_ptr_Loc_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_Loc_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_Loc_>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Loc_;
        let other = other.as_ptr() as *mut std_shared_ptr_Loc_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Loc_27 {
        let this = this.as_ptr() as *const std_shared_ptr_Loc_;
        return (*this).pointer_;
    }
    unsafe fn __new_block_40_struct_Loc(
        mut p: *mut Loc_27,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<Loc_27>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_Loc_ =
                        Box::leak(Box::new(<std___pointer_block_Loc_>::zero_init()));
                    std___pointer_block_Loc_::constructor_1(__p, p);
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
    unsafe fn __share_43_struct_Loc_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut Loc_27,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_Loc_;
    }
    unsafe fn __share_this_44_struct_Loc(this: LvalueRef<Self>, mut p: *mut Loc_27) {
        let this = this.as_ptr() as *mut std_shared_ptr_Loc_;
        std_shared_ptr_Loc_::__share_43_struct_Loc_struct_std_integral_constant__Bool__false_(
            LvalueRef::bind(this),
            p,
            FalseType,
            0_i64,
        );
    }
}
impl Destructible for std_shared_ptr_Loc_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_Loc_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_Loc_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_Loc_>>,
    ) -> LvalueRef<std_shared_ptr_Loc_> {
        let this = this.as_ptr() as *mut std_shared_ptr_Loc_;
        let other = other.as_ptr() as *const std_shared_ptr_Loc_;
        {
            temporary!(__tmp_13: std_shared_ptr_Loc_ = ZeroInitialization::zero_init());
            std_shared_ptr_Loc_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_13,
                        std_shared_ptr_Loc_::constructor_10(
                            &raw mut __tmp_13,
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
impl MoveAssignable for std_shared_ptr_Loc_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_Loc_>,
    ) -> LvalueRef<std_shared_ptr_Loc_> {
        let this = this.as_ptr() as *mut std_shared_ptr_Loc_;
        let other = other.as_ptr() as *mut std_shared_ptr_Loc_;
        {
            temporary!(__tmp_14: std_shared_ptr_Loc_ = ZeroInitialization::zero_init());
            std_shared_ptr_Loc_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_14,
                        std_shared_ptr_Loc_::constructor_12(
                            &raw mut __tmp_14,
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
impl Default for std_shared_ptr_Loc_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_Loc_ {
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
pub struct std___pointer_block_Loc_ {
    pub __base: std___control_block,
    pointer_: *mut Loc_27,
}
impl std___pointer_block_Loc_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_Loc_>(c"St15__pointer_blockIZ5exprsvE3LocE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Loc_, __base)
                as *mut std___pointer_block_Loc_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_Loc_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Loc_, __base)
                as *mut std___pointer_block_Loc_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___pointer_block_Loc_, __base)
                as *mut std___pointer_block_Loc_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_Loc_::dispose(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *mut std___control_block,
                std___pointer_block_Loc_,
                __base
            )
                as *mut std___pointer_block_Loc_))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___pointer_block_Loc_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_Loc_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_Loc_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_Loc_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_Loc_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___pointer_block_Loc_>) {
        let __p = this.as_ptr() as *mut std___pointer_block_Loc_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_Loc_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut Loc_27) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Loc_::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_Loc_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___pointer_block_Loc_>>) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_Loc_;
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Loc_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___pointer_block_Loc_>) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_Loc_;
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_Loc_::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_Loc_ {}
pub unsafe fn make_shared_28(
    __return: *mut std_shared_ptr_Loc_,
    args_0: RvalueRef<i32>,
    args_1: RvalueRef<i32>,
) {
    let args_0 = args_0.as_ptr() as *mut i32;
    let args_1 = args_1.as_ptr() as *mut i32;
    let mut p: *mut Loc_27 = {
        let __p: *mut Loc_27 = Box::leak(Box::new(<Loc_27>::zero_init()));
        Loc_27::constructor_1(__p, *args_0, *args_1);
        __p
    };
    std_shared_ptr_Loc_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn __cpp2rust_check_thread_29(mut error: i32) {
    if (error) != (0) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind((generic_category_13()).as_ptr() as *const std_error_category),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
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
    __empty: EmptyObject,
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
        let this = this.as_ptr() as *mut std_mutex;
        __cpp2rust_check_thread_29(libc::pthread_mutex_lock(
            &mut (*this).mutex_ as *mut ::libc::pthread_mutex_t,
        ));
    }
    pub unsafe fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std_mutex;
        return (libc::pthread_mutex_trylock(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t))
            == (0);
    }
    pub unsafe fn unlock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        libc::pthread_mutex_unlock(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_mutex_t {
        let this = this.as_ptr() as *mut std_mutex;
        return &mut (*this).mutex_ as *mut ::libc::pthread_mutex_t;
    }
}
impl Destructible for std_mutex {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_mutex;
        libc::pthread_mutex_destroy(&mut (*this).mutex_ as *mut ::libc::pthread_mutex_t);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_lock_guard_std_mutex_ {
    mutex_: *mut std_mutex,
}
impl std_lock_guard_std_mutex_ {
    pub unsafe fn constructor_1(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_ptr() as *mut std_mutex;
        (&raw mut (*this).mutex_).write(mutex);
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_lock_guard_std_mutex_;
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_thread_main {
    pub __vptr: VPtr<std___cpp2rust_thread_main_VTable>,
}
pub struct std___cpp2rust_thread_main_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_thread_main, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_thread_main),
    pub __destroy: unsafe fn(*mut std___cpp2rust_thread_main),
    pub run: unsafe fn(LvalueRef<std___cpp2rust_thread_main>),
}
impl std___cpp2rust_thread_main {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_main>(c"St22__cpp2rust_thread_main"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this| pure_virtual_call(),
    };
    pub unsafe fn run_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_thread_main))
            .__vptr
            .get()
            .run;
        __f(this)
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_thread_main) {
        let __p = __p as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_thread_main;
        let __p = __p as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_thread_main>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_thread_main;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
impl std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ {
    pub unsafe fn constructor_1_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        std___cpp2rust_thread_main::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*f).move_from());
        (&raw mut (*this).args_).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ {
    pub __base: std___cpp2rust_thread_main,
    f_: FnPtr<fn()>,
    args_: std_tuple__,
}
impl std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {__type: TypeInfo::of::<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>(c"St22__cpp2rust_thread_callIZN8OnThread13await_suspendESt16coroutine_handleIvEEUlvE_JEE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__, __base) as *mut std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__, __base) as *mut std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__  ;  ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__, __base) as *mut std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },run: |__this, | unsafe { std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__::run(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_thread_main  , std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__, __base) as *mut std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__  ), ) },};
    pub unsafe fn run_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>,
    ) {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *mut std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__,
            __base
        )
            as *mut std___cpp2rust_thread_main))
    }
}
impl std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>,
    ) {
        let __p = this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_thread_main;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ {
    pub unsafe fn run(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__;
        std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__::call_3(
            LvalueRef::bind(this),
            <std___cpp2rust_indices__>::default(),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.copy_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__;
        std___cpp2rust_thread_main::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__::__VTABLE_0,
        ));
        (&raw mut (*this).f_).write((*_a0).f_.move_from());
        (&raw mut (*this).args_).write((*_a0).args_);
    }
    unsafe fn call_3(this: LvalueRef<Self>, mut _a0: std___cpp2rust_indices__) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__;
        __invoke_0(RvalueRef::bind(&mut (*this).f_));
    }
}
pub unsafe fn __cpp2rust_run_thread_30(mut main: *mut ::libc::c_void) -> *mut ::libc::c_void {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(  main as *mut std___cpp2rust_thread_main   ));
    std___cpp2rust_thread_main::run_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(&raw const owner ) , ) ) ) , ) ;
    return std::ptr::null_mut();
}
impl std_thread {
    pub unsafe fn constructor_2_1(this: *mut Self, f: RvalueRef<FnPtr<fn()>>) {
        let f = f.as_ptr() as *mut FnPtr<fn()>;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        object!(main, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1( base_ptr!({ let __p: *mut std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__  = Box::leak(Box::new(<std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__ >::zero_init())); std___cpp2rust_thread_call__lambda_at_coroutine_expressions_cpp_116_21__::constructor_1_1(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_thread_main   ));
        __cpp2rust_check_thread_29 ( libcc2rs::c_pthread_create_unsafe(   & mut ( * this ) . id_ . thread_ as *mut u64    ,  std::ptr::null()  ,  Some(__cpp2rust_run_thread_30 as unsafe fn(*mut ::libc::c_void ,) -> *mut ::libc::c_void )  ,    std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::get ( LvalueRef::bind(&raw const main ) , ) as *mut ::libc::c_void    ) , ) ;
        std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::release ( LvalueRef::bind(&raw mut main ) , ) ;
    }
}
pub unsafe fn operator_eq_31(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_) == (b.thread_);
}
pub unsafe fn operator_cmp_32(
    mut a: std_thread_id,
    mut b: std_thread_id,
) -> libcc2rs::StrongOrdering {
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.thread_), &(b.thread_)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_thread_id {
    thread_: u64,
}
impl std_thread_id {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut thread: u64) {
        (&raw mut (*this).thread_).write(thread);
    }
}
impl Default for std_thread_id {
    fn default() -> Self {
        unsafe { std_thread_id { thread_: 0_u64 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_thread {
    id_: std_thread_id,
}
impl std_thread {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_thread>) {
        let other = other.as_ptr() as *mut std_thread;
        (&raw mut (*this).id_).write(<std_thread_id>::default());
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = this.as_ptr() as *mut std_thread;
        let other = other.as_ptr() as *mut std_thread;
        swap(
            (&mut (*this).id_).bind_lvalue(),
            (&mut (*other).id_).bind_lvalue(),
        );
    }
    pub unsafe fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_thread;
        return !({
            let _a: std_thread_id = (*this).id_;
            operator_eq_31(_a, <std_thread_id>::default())
        });
    }
    pub unsafe fn join(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_29(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_join((*this).id_.thread_, std::ptr::null_mut())
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn detach(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_29(
            if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
                libc::pthread_detach((*this).id_.thread_)
            } else {
                libc::EINVAL
            },
        );
        (*this).id_ = <std_thread_id>::default();
    }
    pub unsafe fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.as_ptr() as *const std_thread;
        return (*this).id_;
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr() as *mut std_thread;
        return (*this).id_.thread_;
    }
    pub unsafe fn hardware_concurrency() -> u32 {
        return (libc::sysconf((84_u32) as i32)) as u32;
    }
}
impl Destructible for std_thread {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_thread>,
    ) -> LvalueRef<std_thread> {
        let this = this.as_ptr() as *mut std_thread;
        let other = other.as_ptr() as *mut std_thread;
        if std_thread::joinable(LvalueRef::bind((this).cast_const())) {
            libcc2rs::terminate();
        }
        std_thread::swap(LvalueRef::bind(this), LvalueRef::bind(other));
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_thread {
    fn default() -> Self {
        unsafe {
            std_thread {
                id_: <std_thread_id>::default(),
            }
        }
    }
}
pub static mut ready_33: libcc2rs::LazyStatic<CxxVector<std_coroutine_handle_void_>> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: CxxVector<std_coroutine_handle_void_> = {
                let mut __v: CxxVector<std_coroutine_handle_void_> =
                    ZeroInitialization::zero_init();
                Constructor::construct(&raw mut __v, ());
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut ready_33,
                )))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Later_int_ {
    pub v: i32,
}
impl Later_int_ {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Later_int_;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut Later_int_;
        CxxVector::push_back(
            (&mut (*libcc2rs::LazyStatic::get(&raw mut ready_33))).bind_lvalue(),
            h,
        );
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Later_int_;
        return (*this).v;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub v: Vec<libc::c_char>,
}
impl Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr()
            as *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_ptr()
            as *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        CxxVector::push_back(
            (&mut (*libcc2rs::LazyStatic::get(&raw mut ready_33))).bind_lvalue(),
            h,
        );
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        __return.write(std::mem::replace(&mut (*this).v, vec![0]));
        return;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<Later_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        (&raw mut (*this).v).write(std::mem::replace(&mut (*_a0).v, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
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
pub struct Later_P_ {
    pub v: P,
}
impl Later_P_ {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Later_P_;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut Later_P_;
        CxxVector::push_back(
            (&mut (*libcc2rs::LazyStatic::get(&raw mut ready_33))).bind_lvalue(),
            h,
        );
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>, __return: *mut P) {
        let this = this.as_ptr() as *mut Later_P_;
        P::constructor_3(__return, RvalueRef::bind(&mut (*this).v));
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        P::constructor_1(&raw mut (*this).v);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Later_P_>) {
        let _a0 = _a0.as_ptr() as *mut Later_P_;
        P::constructor_3(&raw mut (*this).v, RvalueRef::bind(&mut (*_a0).v));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Later_std_unique_ptr_int__std_default_delete_int___ {
    pub v: std_unique_ptr_int__std_default_delete_int__,
}
impl Later_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Later_std_unique_ptr_int__std_default_delete_int___;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut Later_std_unique_ptr_int__std_default_delete_int___;
        CxxVector::push_back(
            (&mut (*libcc2rs::LazyStatic::get(&raw mut ready_33))).bind_lvalue(),
            h,
        );
    }
    pub unsafe fn await_resume(
        this: LvalueRef<Self>,
        __return: *mut std_unique_ptr_int__std_default_delete_int__,
    ) {
        let this = this.as_ptr() as *mut Later_std_unique_ptr_int__std_default_delete_int___;
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __return,
            RvalueRef::bind(&mut (*this).v),
        );
        return;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<Later_std_unique_ptr_int__std_default_delete_int___>,
    ) {
        let _a0 = _a0.as_ptr() as *mut Later_std_unique_ptr_int__std_default_delete_int___;
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_int__std_default_delete_int__::construct_1(&raw mut (*this).v);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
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
pub struct Later_std_vector_int__std_allocator_int___ {
    pub v: CxxVector<i32>,
}
impl Later_std_vector_int__std_allocator_int___ {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Later_std_vector_int__std_allocator_int___;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut Later_std_vector_int__std_allocator_int___;
        CxxVector::push_back(
            (&mut (*libcc2rs::LazyStatic::get(&raw mut ready_33))).bind_lvalue(),
            h,
        );
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>, __return: *mut CxxVector<i32>) {
        let this = this.as_ptr() as *mut Later_std_vector_int__std_allocator_int___;
        Constructor::construct(__return, ((&mut (*this).v).bind_rvalue(),));
        return;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<Later_std_vector_int__std_allocator_int___>,
    ) {
        let _a0 = _a0.as_ptr() as *mut Later_std_vector_int__std_allocator_int___;
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).v, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Later_bool_ {
    pub v: bool,
}
impl Later_bool_ {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Later_bool_;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut Later_bool_;
        CxxVector::push_back(
            (&mut (*libcc2rs::LazyStatic::get(&raw mut ready_33))).bind_lvalue(),
            h,
        );
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Later_bool_;
        return (*this).v;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Later_std_shared_ptr_Loc__ {
    pub v: std_shared_ptr_Loc_,
}
impl Later_std_shared_ptr_Loc__ {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut Later_std_shared_ptr_Loc__;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut Later_std_shared_ptr_Loc__;
        CxxVector::push_back(
            (&mut (*libcc2rs::LazyStatic::get(&raw mut ready_33))).bind_lvalue(),
            h,
        );
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>, __return: *mut std_shared_ptr_Loc_) {
        let this = this.as_ptr() as *mut Later_std_shared_ptr_Loc__;
        std_shared_ptr_Loc_::constructor_12(__return, RvalueRef::bind(&mut (*this).v));
        return;
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<Later_std_shared_ptr_Loc__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const Later_std_shared_ptr_Loc__;
        std_shared_ptr_Loc_::constructor_10(&raw mut (*this).v, LvalueRef::bind(&(*_a0).v));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Later_std_shared_ptr_Loc__>) {
        let _a0 = _a0.as_ptr() as *mut Later_std_shared_ptr_Loc__;
        std_shared_ptr_Loc_::constructor_12(&raw mut (*this).v, RvalueRef::bind(&mut (*_a0).v));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Later_std_shared_ptr_Loc__ {
    fn default() -> Self {
        unsafe {
            Later_std_shared_ptr_Loc__ {
                v: <std_shared_ptr_Loc_>::default(),
            }
        }
    }
}
pub unsafe fn later_34(mut v: i32) -> Later_int_ {
    return Later_int_ { v: v };
}
pub unsafe fn later_35(
    __return: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    v: ParameterObject<Vec<libc::c_char>>,
) {
    let v = v.as_ptr() as *mut Vec<libc::c_char>;
    __return.write(
        Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
            v: std::mem::replace(&mut (*v), vec![0]),
        },
    );
    return;
}
pub unsafe fn later_36(__return: *mut Later_P_, v: ParameterObject<P>) {
    let v = v.as_ptr() as *mut P;
    {
        P::constructor_3(&raw mut (*__return).v, RvalueRef::bind(v));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __field = &raw mut (*__return).v;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
            }
        });
    };
    return;
}
pub unsafe fn later_37(
    __return: *mut Later_std_unique_ptr_int__std_default_delete_int___,
    v: ParameterObject<std_unique_ptr_int__std_default_delete_int__>,
) {
    let v = v.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*__return).v,
            RvalueRef::bind(v),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __field = &raw mut (*__return).v;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
            }
        });
    };
    return;
}
pub unsafe fn later_38(
    __return: *mut Later_std_vector_int__std_allocator_int___,
    v: ParameterObject<CxxVector<i32>>,
) {
    let v = v.as_ptr() as *mut CxxVector<i32>;
    {
        Constructor::construct(&raw mut (*__return).v, ((v).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __field = &raw mut (*__return).v;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
            }
        });
    };
    return;
}
pub unsafe fn later_39(mut v: bool) -> Later_bool_ {
    return Later_bool_ { v: v };
}
pub unsafe fn later_40(
    __return: *mut Later_std_shared_ptr_Loc__,
    v: ParameterObject<std_shared_ptr_Loc_>,
) {
    let v = v.as_ptr() as *mut std_shared_ptr_Loc_;
    {
        std_shared_ptr_Loc_::constructor_12(&raw mut (*__return).v, RvalueRef::bind(v));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let __field = &raw mut (*__return).v;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
            }
        });
    };
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Job_promise_type {
    __empty: EmptyObject,
}
impl Job_promise_type {
    pub unsafe fn get_return_object(this: LvalueRef<Self>) -> Job {
        let this = this.as_ptr() as *mut Job_promise_type;
        return <Job>::default();
    }
    pub unsafe fn initial_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Job_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn final_suspend(this: LvalueRef<Self>) -> std_suspend_never {
        let this = this.as_ptr() as *mut Job_promise_type;
        return <std_suspend_never>::default();
    }
    pub unsafe fn return_void(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Job_promise_type;
    }
    pub unsafe fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Job_promise_type;
        libcc2rs::terminate();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Job {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct P {
    pub x: i32,
    pub s: Vec<libc::c_char>,
}
impl P {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_ptr() as *mut P;
        (&raw mut (*this).x).write((*_a0).x);
        (&raw mut (*this).s).write(std::mem::replace(&mut (*_a0).s, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x).write(0_i32);
        (&raw mut (*this).s).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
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
pub struct V {
    pub __vptr: VPtr<V_VTable>,
}
pub struct V_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut V, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut V),
    pub __destroy: unsafe fn(*mut V),
    pub f: unsafe fn(LvalueRef<V>, i32, ParameterObject<Vec<libc::c_char>>) -> i32,
}
impl V {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<V>(c"1V"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this, __a0, __a1| unsafe {
            V::f(LvalueRef::bind(__this.as_ptr() as *mut V), __a0, __a1)
        },
    };
    pub unsafe fn f_virtual(
        this: LvalueRef<V>,
        __a0: i32,
        __a1: ParameterObject<Vec<libc::c_char>>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut V)).__vptr.get().f;
        __f(this, __a0, __a1)
    }
}
impl V {
    unsafe fn delete_virtual(__p: *mut V) {
        let __p = __p as *mut V;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl V {
    unsafe fn destroy_virtual(this: LvalueRef<V>) {
        let __p = this.as_ptr() as *mut V;
        let __p = __p as *mut V;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl V {
    pub unsafe fn f(
        this: LvalueRef<Self>,
        mut a: i32,
        b: ParameterObject<Vec<libc::c_char>>,
    ) -> i32 {
        let b = b.as_ptr() as *mut Vec<libc::c_char>;
        let this = this.as_ptr() as *mut V;
        return (a) + (((*b).len() - 1) as i32);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<V>>) {
        let _a0 = _a0.as_ptr() as *const V;
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&V::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct W {
    pub __base: V,
}
impl W {
    const __VTABLE_0: V_VTable = V_VTable {
        __type: TypeInfo::of::<W>(c"1W"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, W, __base) as *mut W;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<W>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, W, __base) as *mut W;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, W, __base) as *mut W;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        f: |__this, __a0, __a1| unsafe {
            W::f(
                LvalueRef::bind(derived_ptr!(__this.as_ptr() as *mut V, W, __base) as *mut W),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn f_virtual(
        this: LvalueRef<W>,
        __a0: i32,
        __a1: ParameterObject<Vec<libc::c_char>>,
    ) -> i32 {
        V::f_virtual(
            LvalueRef::bind(base_ptr!(this.as_ptr() as *mut W, __base) as *mut V),
            __a0,
            __a1,
        )
    }
}
impl W {
    unsafe fn delete_virtual(__p: *mut W) {
        let __p = base_ptr!(__p, __base) as *mut V;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl W {
    unsafe fn destroy_virtual(this: LvalueRef<W>) {
        let __p = this.as_ptr() as *mut W;
        let __p = base_ptr!(__p, __base) as *mut V;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl W {
    pub unsafe fn f(
        this: LvalueRef<Self>,
        mut a: i32,
        b: ParameterObject<Vec<libc::c_char>>,
    ) -> i32 {
        let b = b.as_ptr() as *mut Vec<libc::c_char>;
        let this = this.as_ptr() as *mut W;
        return (a) * (((*b).len() - 1) as i32);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W>>) {
        let _a0 = _a0.as_ptr() as *const W;
        V::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&W::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_ptr() as *mut W;
        V::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&W::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        V::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&W::__VTABLE_0));
    }
}
pub unsafe fn three_41(mut a: i32, mut b: i32, mut c: i32) -> i32 {
    return (((a) * (100)) + ((b) * (10))) + (c);
}
pub unsafe fn exprs_42() -> Job {
    let __promise = Box::leak(Box::<Job_promise_type>::new(<Job_promise_type>::default()))
        as *mut Job_promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Job_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_15: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_0: *mut std_suspend_never = temporary!(
                            __tmp_15 = Job_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_0),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_16: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_0 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_16 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_0)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { object!(v,  CxxVector<i32>  , |v| Constructor::construct( v , ()) ); ;
;
{ temporary!(__tmp_18: Later_int_ = ZeroInitialization::zero_init());{ let mut __tmp_17 = { { let __awaiter_1: *mut Later_int_  = temporary!(__tmp_18 = later_34 ( 3 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_1 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_19: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_1 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_19 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_1 ) ) , ) }  }; CxxVector::push_back((& mut v ).bind_lvalue(),  __tmp_17  ) } } ;
CxxVector::push_back((& mut v ).bind_lvalue(),  4  ) ;
{ temporary!(__tmp_21: Later_int_ = ZeroInitialization::zero_init());(*match ({ ( { let __awaiter_2: *mut Later_int_  = temporary!(__tmp_21 = later_34 ( 1 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_2 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_22: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_2 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_22 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_2 ) ) , ) } as usize )  },) { (mut __tmp_20,) => { &mut *(v ).element( __tmp_20  ) } }) = 5 } ;
{ temporary!(__tmp_23: Later_int_ = ZeroInitialization::zero_init());(*(v ).element( 0_usize  )) += { let __awaiter_3: *mut Later_int_  = temporary!(__tmp_23 = later_34 ( 10 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_3 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_24: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_3 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_24 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_3 ) ) , ) } } ;
libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,    *(v ).element( 0_usize  )    ,    *(v ).element( 1_usize  )    , ) ;
object!(m, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1()); ;
;
{ temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_26: Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_29: Later_int_ = ZeroInitialization::zero_init());( * ((  { let __object = &raw mut m ; temporary!(__tmp_25, { let __awaiter_4: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___  = temporary!(__tmp_26,   { temporary!(__tmp_27 = std::slice::from_raw_parts( c"k" .as_ptr()  , (0..).take_while(|&i| *(c"k" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); later_35 ( &raw mut __tmp_26 , ParameterObject::bind(& mut __tmp_27) , ) }   ) ;if !(Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_4 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_28: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_4 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_28 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_4 ) ) , &raw mut __tmp_25 , ) } ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_25 ) , ) }   ).as_ptr() as *mut i32 ) ) = { let __awaiter_5: *mut Later_int_  = temporary!(__tmp_29 = later_34 ( 6 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_5 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_30: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_5 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_30 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_5 ) ) , ) } } ;
{ temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());( * ((  { temporary!(__tmp_31 = std::slice::from_raw_parts( c"k" .as_ptr()  , (0..).take_while(|&i| *(c"k" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_5 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_31 ) , ) }   ).as_ptr() as *mut i32 ) ) .postfix_inc() } ;
{ temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_39: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_38: Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());temporary!(__tmp_37: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_44: P = ZeroInitialization::zero_init());temporary!(__tmp_43: Later_P_ = ZeroInitialization::zero_init());temporary!(__tmp_42: P = ZeroInitialization::zero_init());{ match ( match ( { { let mut __tmp_34 = {   * ((  { temporary!(__tmp_35 = std::slice::from_raw_parts( c"k" .as_ptr()  , (0..).take_while(|&i| *(c"k" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_5 ( LvalueRef::bind(&raw mut m ) , RvalueRef ::bind ( & mut __tmp_35 ) , ) }   ).as_ptr() as *mut i32 )    }; ( *libcc2rs::cout_unsafe()  ).put( __tmp_34  ); } ;
 {( *libcc2rs::cout_unsafe()  ).put(   ' ' as libc::c_char    );&raw mut ( *libcc2rs::cout_unsafe()  )} }  as *mut Stream  ,  temporary!(__tmp_37, { let __awaiter_6: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___  = temporary!(__tmp_38,   { temporary!(__tmp_39 = std::slice::from_raw_parts( c"str" .as_ptr()  , (0..).take_while(|&i| *(c"str" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); later_35 ( &raw mut __tmp_38 , ParameterObject::bind(& mut __tmp_39) , ) }   ) ;if !(Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_6 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_40: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_6 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_40 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_6 ) ) , &raw mut __tmp_37 , ) } ) as *const Vec<libc::c_char>  ,) { (__tmp_33, __tmp_36,) => { {(  * __tmp_33   ).put_str(&string_bytes( &( * __tmp_36 )  ));&raw mut (  * __tmp_33   )} } }  as *mut Stream  ,  & mut (*temporary!(__tmp_42, { let __awaiter_7: *mut Later_P_  = temporary!(__tmp_43,   { temporary!(__tmp_44 = P { x : 1 , s : std::slice::from_raw_parts( c"ps" .as_ptr()  , (0..).take_while(|&i| *(c"ps" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , } ); later_36 ( &raw mut __tmp_43 , ParameterObject::bind(& mut __tmp_44) , ) }   ) ;if !(Later_P_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_7 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_45: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_P_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_7 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_45 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_P_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_7 ) ) , &raw mut __tmp_42 , ) } ) ) . s  as *const Vec<libc::c_char>  ,) { (__tmp_32, __tmp_41,) => { {(  * __tmp_32   ).put_str(&string_bytes( &( * __tmp_41 )  ));} } } ;
 {( *libcc2rs::cout_unsafe()  ).put(   '\n' as libc::c_char    );} } } ;
{ temporary!(__tmp_49: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_48: Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());temporary!(__tmp_47: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_51: Later_int_ = ZeroInitialization::zero_init());temporary!(__tmp_53: Later_int_ = ZeroInitialization::zero_init());libc:: printf ( c"%s %d\n" .as_ptr() as *const libc::c_char ,   match ( temporary!(__tmp_47, { let __awaiter_8: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___  = temporary!(__tmp_48,   { temporary!(__tmp_49 = std::slice::from_raw_parts( c"cstr" .as_ptr()  , (0..).take_while(|&i| *(c"cstr" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); later_35 ( &raw mut __tmp_48 , ParameterObject::bind(& mut __tmp_49) , ) }   ) ;if !(Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_8 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_50: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_8 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_50 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_8 ) ) , &raw mut __tmp_47 , ) } ) as *const Vec<libc::c_char>  ,) { (__tmp_46,) => { (  * __tmp_46   ).as_ptr() } }   ,     { let _b: i32  = { let __awaiter_9: *mut Later_int_  = temporary!(__tmp_51 = later_34 ( 2 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_9 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_52: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_9 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_52 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_9 ) ) , ) } ; let _c: i32  = { let __awaiter_10: *mut Later_int_  = temporary!(__tmp_53 = later_34 ( 3 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_10 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_54: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_10 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_54 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_10 ) ) , ) } ; three_41 ( 1 , _b , _c , ) }     , ) } ;
object!(p,  P  , |p| { temporary!(__tmp_55: Later_int_ = ZeroInitialization::zero_init());temporary!(__tmp_58: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_57: Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());{ (&raw mut (*p).x).write({ let __awaiter_11: *mut Later_int_  = temporary!(__tmp_55 = later_34 ( 8 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_11 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_56: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_11 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_56 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_11 ) ) , ) } ) ;
{ let __awaiter_12: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___  = temporary!(__tmp_57,   { temporary!(__tmp_58 = std::slice::from_raw_parts( c"agg" .as_ptr()  , (0..).take_while(|&i| *(c"agg" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); later_35 ( &raw mut __tmp_57 , ParameterObject::bind(& mut __tmp_58) , ) }   ) ;if !(Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_12 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_59: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_12 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_59 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_12 ) ) , &raw mut (*p).s , ) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let __field = &raw mut (*p).s; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0))); } }); }  }); ;
;
{ temporary!(__tmp_60: Later_int_ = ZeroInitialization::zero_init());p . x =   ( { let __awaiter_13: *mut Later_int_  = temporary!(__tmp_60 = later_34 ( 9 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_13 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_61: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_13 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_61 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_13 ) ) , ) } ) + ( p . x )   } ;
{ temporary!(__tmp_65: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_64: Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());temporary!(__tmp_63: Vec<libc::c_char> = ZeroInitialization::zero_init());match ( temporary!(__tmp_63, { let __awaiter_14: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___  = temporary!(__tmp_64,   { temporary!(__tmp_65 = std::slice::from_raw_parts( c"+" .as_ptr()  , (0..).take_while(|&i| *(c"+" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); later_35 ( &raw mut __tmp_64 , ParameterObject::bind(& mut __tmp_65) , ) }   ) ;if !(Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_14 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_66: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_14 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_66 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_14 ) ) , &raw mut __tmp_63 , ) } ) as *const Vec<libc::c_char>  ,) { (__tmp_62,) => { {(p . s ).append_chars((  * __tmp_62   ).chars());} } } } ;
libc:: printf ( c"%d %s\n" .as_ptr() as *const libc::c_char ,   p . x   ,   (p . s ).as_ptr()   , ) ;
object!(w,  std_unique_ptr_V__std_default_delete_V__  , |w| { temporary!(__tmp_67: std_unique_ptr_W__std_default_delete_W__ = ZeroInitialization::zero_init());std_unique_ptr_V__std_default_delete_V__::constructor_7_1(w, RvalueRef::bind(temporary!(__tmp_67, make_unique_25 ( &raw mut __tmp_67 , ) ) ))  }); ;
;
{ temporary!(__tmp_68: Later_int_ = ZeroInitialization::zero_init());temporary!(__tmp_72: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_71: Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     { let __object = &raw mut ( * std_unique_ptr_V__std_default_delete_V__ :: operator_arrow ( LvalueRef::bind(&raw const w ) , ) ) ; let _a: i32  = { let __awaiter_15: *mut Later_int_  = temporary!(__tmp_68 = later_34 ( 7 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_15 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_69: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_15 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_69 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_15 ) ) , ) } ; temporary!(__tmp_70, { let __awaiter_16: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___  = temporary!(__tmp_71,   { temporary!(__tmp_72 = std::slice::from_raw_parts( c"four" .as_ptr()  , (0..).take_while(|&i| *(c"four" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); later_35 ( &raw mut __tmp_71 , ParameterObject::bind(& mut __tmp_72) , ) }   ) ;if !(Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_16 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_73: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_16 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_73 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_16 ) ) , &raw mut __tmp_70 , ) } ); V::f_virtual ( LvalueRef::bind(__object) , _a , ParameterObject::bind(& mut __tmp_70) , ) }     , ) } ;
object!(up,  std_unique_ptr_int__std_default_delete_int__  , |up| { temporary!(__tmp_76: i32 = ZeroInitialization::zero_init());temporary!(__tmp_75: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());temporary!(__tmp_74: Later_std_unique_ptr_int__std_default_delete_int___ = ZeroInitialization::zero_init());{ let __awaiter_17: *mut Later_std_unique_ptr_int__std_default_delete_int___  = temporary!(__tmp_74,   { temporary!(__tmp_75,   { temporary!(__tmp_76 = 11 ); make_unique_26 ( &raw mut __tmp_75 , RvalueRef ::bind ( & mut __tmp_76 ) , ) }   ); later_37 ( &raw mut __tmp_74 , ParameterObject::bind(& mut __tmp_75) , ) }   ) ;if !(Later_std_unique_ptr_int__std_default_delete_int___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_17 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_77: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_unique_ptr_int__std_default_delete_int___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_17 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_77 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_unique_ptr_int__std_default_delete_int___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_17 ) ) , up , ) }  }); ;
;
{ temporary!(__tmp_78: Later_int_ = ZeroInitialization::zero_init());( * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const up ) , ) ).as_ptr() as *mut i32 ) ) += { let __awaiter_18: *mut Later_int_  = temporary!(__tmp_78 = later_34 ( 1 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_18 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_79: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_18 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_79 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_18 ) ) , ) } } ;
libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,     * ((std_unique_ptr_int__std_default_delete_int__ :: operator_deref ( LvalueRef::bind(&raw const up ) , ) ).as_ptr() as *mut i32 )     , ) ;
let mut arr : [ i32 ; 3] = { temporary!(__tmp_80: Later_int_ = ZeroInitialization::zero_init());temporary!(__tmp_82: Later_int_ = ZeroInitialization::zero_init());[ { let __awaiter_19: *mut Later_int_  = temporary!(__tmp_80 = later_34 ( 1 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_19 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_81: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_19 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_81 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_19 ) ) , ) } , 2 , { let __awaiter_20: *mut Later_int_  = temporary!(__tmp_82 = later_34 ( 3 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_20 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_83: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_20 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_83 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_20 ) ) , ) } , ] } ;
;
;
let mut q : *mut i32 = arr .as_mut_ptr() ;
;
;
{ temporary!(__tmp_84: Later_int_ = ZeroInitialization::zero_init());( * q .postfix_inc() ) = { let __awaiter_21: *mut Later_int_  = temporary!(__tmp_84 = later_34 ( 20 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_21 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_85: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_21 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_85 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_21 ) ) , ) } } ;
libc:: printf ( c"%d %d %d %d\n" .as_ptr() as *const libc::c_char ,   arr [ ( 0 ) as usize ]   ,   arr [ ( 1 ) as usize ]   ,   arr [ ( 2 ) as usize ]   ,     ( ( ( q as usize ) . wrapping_sub ( arr .as_mut_ptr() as usize ) .cast_signed() / ::std::mem::size_of::<i32>() .cast_signed() ) as i64 ) as i32     , ) ;
{ let mut i : i32 = { temporary!(__tmp_86: Later_int_ = ZeroInitialization::zero_init());{ let __awaiter_22: *mut Later_int_  = temporary!(__tmp_86 = later_34 ( 0 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_22 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_87: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_22 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_87 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_22 ) ) , ) } } ;
;
;
'loop_: while { temporary!(__tmp_88: Later_int_ = ZeroInitialization::zero_init());  ( i ) < ( { let __awaiter_23: *mut Later_int_  = temporary!(__tmp_88 = later_34 ( 2 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_23 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_89: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_23 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_89 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_23 ) ) , ) } )   } { 'for_body: { libc:: printf ( c"i%d " .as_ptr() as *const libc::c_char ,   i   , ) ;
} { temporary!(__tmp_90: Later_int_ = ZeroInitialization::zero_init());i += { let __awaiter_24: *mut Later_int_  = temporary!(__tmp_90 = later_34 ( 1 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_24 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_91: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_24 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_91 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_24 ) ) , ) } } ;
} } { temporary!(__tmp_92: CxxVector<i32> = ZeroInitialization::zero_init()); let __range1 : *mut CxxVector<i32> = { temporary!(__tmp_96: [ i32 ; 3] = ZeroInitialization::zero_init());temporary!(__tmp_95: CxxInitializerList<i32> = ZeroInitialization::zero_init());temporary!(__tmp_94: CxxVector<i32> = ZeroInitialization::zero_init());temporary!(__tmp_93: Later_std_vector_int__std_allocator_int___ = ZeroInitialization::zero_init());temporary!(__tmp_92, { let __awaiter_25: *mut Later_std_vector_int__std_allocator_int___  = temporary!(__tmp_93,   { temporary!(__tmp_94, Constructor::construct( &raw mut __tmp_94 , ((temporary!(__tmp_95 = CxxInitializerList::new(  temporary!(__tmp_96 = [ 1 , 2 , 3 , ] )  as *const i32   , 3) )).bind_parameter_object(),)) ); later_38 ( &raw mut __tmp_93 , ParameterObject::bind(& mut __tmp_94) , ) }   ) ;if !(Later_std_vector_int__std_allocator_int___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_25 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_97: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_vector_int__std_allocator_int___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_25 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_97 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_vector_int__std_allocator_int___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_25 ) ) , &raw mut __tmp_92 , ) } ) } ;
;
;
let mut __begin1 : RandomAccessIterator<i32> = (  * __range1   ).begin() ;
;
;
let mut __end1 : RandomAccessIterator<i32> = (  * __range1   ).end() ;
;
;
'loop_: for _ in Iterator::new( (& mut __begin1 ).bind_lvalue() , (& mut __end1 ).bind_lvalue_const() ) { let x : *mut i32 = & mut ( * ((Indirection::indirection((& mut __begin1 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ;
;
;
{ temporary!(__tmp_98: Later_int_ = ZeroInitialization::zero_init());libc:: printf ( c"x%d " .as_ptr() as *const libc::c_char ,     (   * x   ) + ( { let __awaiter_26: *mut Later_int_  = temporary!(__tmp_98 = later_34 ( 1 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_26 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_99: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_26 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_99 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_26 ) ) , ) } )     , ) } ;
} } libc::puts( c"" .as_ptr()  ) ;
{ let mut k : i32 = { temporary!(__tmp_100: Later_int_ = ZeroInitialization::zero_init());{ let __awaiter_27: *mut Later_int_  = temporary!(__tmp_100 = later_34 ( 5 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_27 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_101: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_27 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_101 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_27 ) ) , ) } } ;
;
;
if   ( k ) > ( 4 )   { libc:: printf ( c"k %d\n" .as_ptr() as *const libc::c_char ,   k   , ) ;
} } { object!(t,  Vec<libc::c_char>  , |t| { temporary!(__tmp_103: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_102: Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());{ let __awaiter_28: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___  = temporary!(__tmp_102,   { temporary!(__tmp_103 = std::slice::from_raw_parts( c"t" .as_ptr()  , (0..).take_while(|&i| *(c"t" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); later_35 ( &raw mut __tmp_102 , ParameterObject::bind(& mut __tmp_103) , ) }   ) ;if !(Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_28 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_104: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_28 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_104 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_28 ) ) , t , ) }  }); ;
;
if { temporary!(__tmp_108: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_107: Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());temporary!(__tmp_106: Vec<libc::c_char> = ZeroInitialization::zero_init());match ( temporary!(__tmp_106, { let __awaiter_29: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___  = temporary!(__tmp_107,   { temporary!(__tmp_108 = std::slice::from_raw_parts( c"t" .as_ptr()  , (0..).take_while(|&i| *(c"t" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); later_35 ( &raw mut __tmp_107 , ParameterObject::bind(& mut __tmp_108) , ) }   ) ;if !(Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_29 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_109: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_29 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_109 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_29 ) ) , &raw mut __tmp_106 , ) } ) as *const Vec<libc::c_char>  ,) { (__tmp_105,) => { (&t ) == (&( * __tmp_105 ) ) } } } { libc::puts( c"same" .as_ptr()  ) ;
} } let mut joined : Vec<libc::c_char> = { temporary!(__tmp_115: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_114: Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());temporary!(__tmp_113: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_111: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_120: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_119: Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());temporary!(__tmp_118: Vec<libc::c_char> = ZeroInitialization::zero_init());match ( temporary!(__tmp_111 = match ( temporary!(__tmp_113, { let __awaiter_30: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___  = temporary!(__tmp_114,   { temporary!(__tmp_115 = std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); later_35 ( &raw mut __tmp_114 , ParameterObject::bind(& mut __tmp_115) , ) }   ) ;if !(Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_30 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_116: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_30 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_116 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_30 ) ) , &raw mut __tmp_113 , ) } ) as *mut Vec<libc::c_char>  ,) { (__tmp_112,) => { {let mut __tmp2 =  std::mem::replace( &mut ( * __tmp_112 )  , vec![0])  ; __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts(  c"b" .as_ptr()  , (0..).position(|i| *(c"b" .as_ptr() ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2} } } ) as *mut Vec<libc::c_char>  ,  temporary!(__tmp_118, { let __awaiter_31: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___  = temporary!(__tmp_119,   { temporary!(__tmp_120 = std::slice::from_raw_parts( c"c" .as_ptr()  , (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); later_35 ( &raw mut __tmp_119 , ParameterObject::bind(& mut __tmp_120) , ) }   ) ;if !(Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_31 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_121: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_31 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_121 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_31 ) ) , &raw mut __tmp_118 , ) } ) as *mut Vec<libc::c_char>  ,) { (__tmp_110, __tmp_117,) => { {let mut __s =  std::mem::replace( &mut ( * __tmp_110 )  , vec![0])  ; __s.append_chars((  * __tmp_117   ).chars()); __s} } } } ;
;
let _dtor_joined = DestroyGuard::new(&raw mut joined) ;
;
libc::puts( (joined ).as_ptr()  ) ;
let mut fn_ : FnPtr<fn(i32 ,) -> i32 > = { temporary!(__tmp_122: Later_int_ = ZeroInitialization::zero_init());lambda! ( { let a : i32 = { let __awaiter_32: *mut Later_int_  = temporary!(__tmp_122 = later_34 ( 2 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_32 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_123: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_32 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_123 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_32 ) ) , ) } ;
} , | mut b : i32 , | -> i32 { return   ( a ) * ( b )   ;
} ) } ;
;
;
{ temporary!(__tmp_124: Later_int_ = ZeroInitialization::zero_init());libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,   fn_ .call ( { let __awaiter_33: *mut Later_int_  = temporary!(__tmp_124 = later_34 ( 21 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_33 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_125: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_33 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_125 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_33 ) ) , ) } , )   , ) } ;
let mut raw_ : *mut P = { temporary!(__tmp_126: Later_int_ = ZeroInitialization::zero_init()); Box::leak(Box::new(P { x : { let __awaiter_34: *mut Later_int_  = temporary!(__tmp_126 = later_34 ( 1 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_34 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_127: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_34 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_127 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_34 ) ) , ) } , s : std::slice::from_raw_parts( c"heap" .as_ptr()  , (0..).take_while(|&i| *(c"heap" .as_ptr() ).add(i) != 0).count() + 1).to_vec() , } )) as *mut P   } ;
;
;
{ temporary!(__tmp_128: Later_int_ = ZeroInitialization::zero_init());( * raw_ ) . x <<= { let __awaiter_35: *mut Later_int_  = temporary!(__tmp_128 = later_34 ( 3 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_35 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_129: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_35 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_129 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_35 ) ) , ) } } ;
libc:: printf ( c"%d %s\n" .as_ptr() as *const libc::c_char ,   ( * raw_ ) . x   ,   (( * raw_ ) . s ).as_ptr()   , ) ;
{ let __p = raw_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
object!(sf,  std_function_int__int__  , |sf| { temporary!(__tmp_130: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());std_function_int__int__::constructor_5_1(sf, RvalueRef::bind(temporary!(__tmp_130 = lambda! ( { let v : *mut CxxVector<i32> = & mut v ;
} , | mut z : i32 , | -> i32 { return   ( z ) + (  *(  * v   ).element( 0_usize  )  )   ;
} ) ) ))  }); ;
;
{ temporary!(__tmp_131: Later_int_ = ZeroInitialization::zero_init());libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char ,   std_function_int__int__ :: operator_call ( LvalueRef::bind(&raw const sf ) , { let __awaiter_36: *mut Later_int_  = temporary!(__tmp_131 = later_34 ( 1 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_36 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_132: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_36 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_132 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_36 ) ) , ) } , )   , ) } ;
{ temporary!(__tmp_133: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_134: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_136: Later_int_ = ZeroInitialization::zero_init());temporary!(__tmp_135: i32 = ZeroInitialization::zero_init());libc:: printf ( c"%zu\n" .as_ptr() as *const libc::c_char ,     { temporary!(__tmp_133 = (v ).begin() ); temporary!(__tmp_134 = (v ).end() ); temporary!(__tmp_135 = { let __awaiter_37: *mut Later_int_  = temporary!(__tmp_136 = later_34 ( 13 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_37 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_137: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_37 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_137 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_37 ) ) , ) } ); count_43 ( ParameterObject::bind(& mut __tmp_133) , ParameterObject::bind(& mut __tmp_134) , LvalueRef ::bind ( & mut __tmp_135 ) , ) }     , ) } ;
let mut b : bool = { temporary!(__tmp_138: Later_bool_ = ZeroInitialization::zero_init());temporary!(__tmp_140: Later_bool_ = ZeroInitialization::zero_init());( { let __awaiter_38: *mut Later_bool_  = temporary!(__tmp_138 = later_39 ( false , ) ) ;if !(Later_bool_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_38 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_139: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_bool_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_38 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_139 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_bool_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_38 ) ) , ) } ) || ( { let __awaiter_39: *mut Later_bool_  = temporary!(__tmp_140 = later_39 ( true , ) ) ;if !(Later_bool_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_39 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_141: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_bool_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_39 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_141 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_bool_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_39 ) ) , ) } ) } ;
;
;
let mut c : bool = { temporary!(__tmp_142: Later_bool_ = ZeroInitialization::zero_init());temporary!(__tmp_144: Later_bool_ = ZeroInitialization::zero_init());( { let __awaiter_40: *mut Later_bool_  = temporary!(__tmp_142 = later_39 ( false , ) ) ;if !(Later_bool_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_40 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_143: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_bool_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_40 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_143 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_bool_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_40 ) ) , ) } ) && ( { let __awaiter_41: *mut Later_bool_  = temporary!(__tmp_144 = later_39 ( true , ) ) ;if !(Later_bool_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_41 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_145: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_bool_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_41 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_145 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_bool_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_41 ) ) , ) } ) } ;
;
;
{ temporary!(__tmp_146: Later_int_ = ZeroInitialization::zero_init());temporary!(__tmp_148: Later_int_ = ZeroInitialization::zero_init());libc:: printf ( c"%d %d %d\n" .as_ptr() as *const libc::c_char ,     b as i32     ,     c as i32     ,   { { let __awaiter_42: *mut Later_int_  = temporary!(__tmp_146 = later_34 ( 1 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_42 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_147: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_42 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_147 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_42 ) ) , ) } ;
{ let __awaiter_43: *mut Later_int_  = temporary!(__tmp_148 = later_34 ( 2 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_43 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_149: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_43 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_149 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_43 ) ) , ) } }   , ) } ;
temporary!(__tmp_150: Vec<libc::c_char> = ZeroInitialization::zero_init()); let ref_ : *const Vec<libc::c_char> = { temporary!(__tmp_152: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_151: Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());temporary!(__tmp_150, { let __awaiter_44: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___  = temporary!(__tmp_151,   { temporary!(__tmp_152 = std::slice::from_raw_parts( c"extended" .as_ptr()  , (0..).take_while(|&i| *(c"extended" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); later_35 ( &raw mut __tmp_151 , ParameterObject::bind(& mut __tmp_152) , ) }   ) ;if !(Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_44 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_153: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_44 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_153 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_44 ) ) , &raw mut __tmp_150 , ) } ) } ;
;
;
{ temporary!(__tmp_154: Later_int_ = ZeroInitialization::zero_init());{ let __awaiter_45: *mut Later_int_  = temporary!(__tmp_154 = later_34 ( 0 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_45 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_155: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_45 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_155 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_45 ) ) , ) } } ;
libc::puts( (  * ref_   ).as_ptr()  ) ;
let mut ps : *mut Vec<libc::c_char> =   & mut joined as *mut Vec<libc::c_char>   ;
;
;
{ temporary!(__tmp_159: Vec<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_158: Later_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());temporary!(__tmp_157: Vec<libc::c_char> = ZeroInitialization::zero_init());{ match ( temporary!(__tmp_157, { let __awaiter_46: *mut Later_std_basic_string_char__std_char_traits_char___std_allocator_char___  = temporary!(__tmp_158,   { temporary!(__tmp_159 = std::slice::from_raw_parts( c"!" .as_ptr()  , (0..).take_while(|&i| *(c"!" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); later_35 ( &raw mut __tmp_158 , ParameterObject::bind(& mut __tmp_159) , ) }   ) ;if !(Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_46 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_160: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_46 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_160 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_basic_string_char__std_char_traits_char___std_allocator_char___::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_46 ) ) , &raw mut __tmp_157 , ) } ) as *const Vec<libc::c_char>  ,) { (__tmp_156,) => { {(  * ps   ).append_chars((  * __tmp_156   ).chars());} } } ;
 {let __s = ::std::slice::from_raw_parts( c"?" .as_ptr()  , libc::strlen( c"?" .as_ptr()  )).to_vec(); (  * ps   ).append_chars(&__s);} } } ;
libc::puts( (  * ( ps ) .cast_const()   ).as_ptr()  ) ;
{ temporary!(__tmp_164: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_165: Later_int_ = ZeroInitialization::zero_init());temporary!(__tmp_163: Vec<libc::c_char> = ZeroInitialization::zero_init());{ let mut __tmp_161 = { match ( temporary!(__tmp_163,   { temporary!(__tmp_164 = CxxAllocator::zero_init() ); throwing_basic_string_construct_44 ( &raw mut __tmp_163 ,   { let __awaiter_47: *mut Later_int_  = temporary!(__tmp_165 = later_34 ( 3 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_47 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_166: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_47 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_166 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_47 ) ) , ) } as usize   ,   'z' as libc::c_char   , LvalueRef ::bind ( & mut __tmp_164 ) , ) }   ) as *const Vec<libc::c_char>  ,) { (__tmp_162,) => { (  * __tmp_162   ).as_ptr() } }  }; libc::puts( __tmp_161  ) } } ;
object!(loc,  Loc_27  , |loc| { temporary!(__tmp_167: Later_int_ = ZeroInitialization::zero_init());temporary!(__tmp_169: Later_int_ = ZeroInitialization::zero_init());Loc_27::constructor_1(loc, { let __awaiter_48: *mut Later_int_  = temporary!(__tmp_167 = later_34 ( 4 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_48 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_168: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_48 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_168 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_48 ) ) , ) } , { let __awaiter_49: *mut Later_int_  = temporary!(__tmp_169 = later_34 ( 5 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_49 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_170: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_49 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_170 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_49 ) ) , ) } )  }); ;
;
{ temporary!(__tmp_174: i32 = ZeroInitialization::zero_init());temporary!(__tmp_175: i32 = ZeroInitialization::zero_init());temporary!(__tmp_173: std_shared_ptr_Loc_ = ZeroInitialization::zero_init());temporary!(__tmp_172: Later_std_shared_ptr_Loc__ = ZeroInitialization::zero_init());temporary!(__tmp_171: std_shared_ptr_Loc_ = ZeroInitialization::zero_init());temporary!(__tmp_177: Later_int_ = ZeroInitialization::zero_init());( * std_shared_ptr_Loc_ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_171, { let __awaiter_50: *mut Later_std_shared_ptr_Loc__  = temporary!(__tmp_172,   { temporary!(__tmp_173,   { temporary!(__tmp_174 = 6 ); temporary!(__tmp_175 = 7 ); make_shared_28 ( &raw mut __tmp_173 , RvalueRef ::bind ( & mut __tmp_174 ) , RvalueRef ::bind ( & mut __tmp_175 ) , ) }   ); later_40 ( &raw mut __tmp_172 , ParameterObject::bind(& mut __tmp_173) , ) }   ) ;if !(Later_std_shared_ptr_Loc__::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_50 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_176: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_std_shared_ptr_Loc__::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_50 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_176 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_std_shared_ptr_Loc__::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_50 ) ) , &raw mut __tmp_171 , ) } ) ) ) ) , ) ) . a = { let __awaiter_51: *mut Later_int_  = temporary!(__tmp_177 = later_34 ( 9 , ) ) ;if !(Later_int_::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_51 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_178: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());Later_int_::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_51 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_178 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } Later_int_::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_51 ) ) , ) } } ;
} Job_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Job_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_179: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_52: *mut std_suspend_never = temporary!(
                            __tmp_179 = Job_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_52),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_180: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_52 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_180 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_52)))
                    }
                };
            }
        }
    });
    __object
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Loc_27 {
    pub a: i32,
    pub b: i32,
}
impl Loc_27 {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32, mut b: i32) {
        (&raw mut (*this).a).write(a);
        (&raw mut (*this).b).write(b);
    }
}
impl Destructible for Loc_27 {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Loc_27;
        libc::printf(
            c"~%d%d\n".as_ptr() as *const libc::c_char,
            (*this).a,
            (*this).b,
        );
    }
}
pub static mut mu_45: libcc2rs::LazyStatic<std_mutex> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let __static: std_mutex = {
            let mut __v: std_mutex = ZeroInitialization::zero_init();
            std_mutex::constructor_1(&raw mut __v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                &raw mut mu_45,
            )))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct OnThread {
    pub ts: *mut CxxVector<std_thread>,
}
impl OnThread {
    pub unsafe fn await_ready(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut OnThread;
        return false;
    }
    pub unsafe fn await_suspend(this: LvalueRef<Self>, mut h: std_coroutine_handle_void_) {
        let this = this.as_ptr() as *mut OnThread;
        &mut *CxxVector::emplace_back(
            ((*this).ts).bind_lvalue(),
            (<RvalueRef<FnPtr<fn()>>>::bind(
                &mut (lambda!(
                    {
                        let h: std_coroutine_handle_void_ = h;
                    },
                    || {
                        std_coroutine_handle_void_::resume(LvalueRef::bind(&raw const h));
                    }
                )),
            ),),
        );
    }
    pub unsafe fn await_resume(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut OnThread;
    }
}
pub unsafe fn hop_46(
    ts: LvalueRef<CxxVector<std_thread>>,
    out: LvalueRef<i32>,
    s: ParameterObject<Vec<libc::c_char>>,
) -> Job {
    let s = s.as_ptr() as *mut Vec<libc::c_char>;
    let ts = ts.as_ptr() as *mut CxxVector<std_thread>;
    let out = out.as_ptr() as *mut i32;
    let s = Box::leak(Box::new(std::mem::replace(&mut (*s), vec![0]))) as *mut Vec<libc::c_char>;
    let __promise = Box::leak(Box::<Job_promise_type>::new(<Job_promise_type>::default()))
        as *mut Job_promise_type;
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise) as *mut ::libc::c_void);
    let __object = Job_promise_type::get_return_object(LvalueRef::bind(&raw mut (*__promise)));
    ::libcc2rs::coroutine::start(&__frame, {
        async move {
            unsafe {
                let _owned_s = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = s;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                let _ = &ts;
                let _ = &out;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    move || unsafe {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_181: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_53: *mut std_suspend_never = temporary!(
                            __tmp_181 = Job_promise_type::initial_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_53),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_182: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_53 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_182 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_53)))
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { unsafe { { let mut n : i32 = 5 ;
;
;
{ temporary!(__tmp_183: OnThread = ZeroInitialization::zero_init());{ let __awaiter_54: *mut OnThread  = temporary!(__tmp_183 = OnThread { ts : ts , } ) ;if !(OnThread::await_ready ( LvalueRef::bind(&raw mut ( * __awaiter_54 ) ) , ) ){ let __await_suspend = {  move || unsafe { { temporary!(__tmp_184: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());OnThread::await_suspend ( LvalueRef::bind(&raw mut ( * __awaiter_54 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_184 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } OnThread::await_resume ( LvalueRef::bind(&raw mut ( * __awaiter_54 ) ) , ) } } ;
{ object!(l, std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(& mut (*libcc2rs::LazyStatic::get(&raw mut mu_45)) ))); ;
;
( * out ) +=   ( n ) + (   (  (  * s   ).len() - 1  ) as i32   )   ;
} } Job_promise_type::return_void ( LvalueRef::bind(&raw mut ( * __promise ) ) , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || unsafe {
                        Job_promise_type::unhandled_exception(LvalueRef::bind(
                            &raw mut (*__promise),
                        ));
                    })
                    .await;
                }
                {
                    temporary!(__tmp_185: std_suspend_never = ZeroInitialization::zero_init());
                    {
                        let __awaiter_55: *mut std_suspend_never = temporary!(
                            __tmp_185 = Job_promise_type::final_suspend(LvalueRef::bind(
                                &raw mut (*__promise)
                            ),)
                        );
                        if !(std_suspend_never::await_ready(LvalueRef::bind(
                            &raw const (*__awaiter_55),
                        ))) {
                            let __await_suspend = {
                                move || unsafe {
                                    {
                                        temporary!(__tmp_186: std_coroutine_handle_Job_promise_type_ = ZeroInitialization::zero_init());
                                        std_suspend_never::await_suspend ( LvalueRef::bind(&raw const ( * __awaiter_55 ) ) , std_coroutine_handle_Job_promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(& ( * (temporary!(__tmp_186 = std_coroutine_handle_Job_promise_type_::from_address ( __frame , ) ) ) ) ) , ) , )
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        std_suspend_never::await_resume(LvalueRef::bind(&raw const (*__awaiter_55)))
                    }
                };
            }
        }
    });
    __object
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    exprs_42();
    'loop_: while !((*libcc2rs::LazyStatic::get(&raw mut ready_33)).empty()) {
        let mut h: std_coroutine_handle_void_ =
            *(*libcc2rs::LazyStatic::get(&raw mut ready_33)).back();
        CxxVector::pop_back((&mut (*libcc2rs::LazyStatic::get(&raw mut ready_33))).bind_lvalue());
        std_coroutine_handle_void_::resume(LvalueRef::bind(&raw const h));
    }
    object!(ts, CxxVector<std_thread>, |ts| Constructor::construct(
        ts,
        ()
    ));
    let mut out: i32 = 0;
    {
        temporary!(__tmp_187: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_187 = std::slice::from_raw_parts(
                    c"abc".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            hop_46(
                LvalueRef::bind(&mut ts),
                LvalueRef::bind(&mut out),
                ParameterObject::bind(&mut __tmp_187),
            )
        }
    };
    std_thread::join(LvalueRef::bind(&raw mut (*(ts).element(0_usize))));
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, out);
    0
}
pub unsafe fn count_43(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let value = value.as_ptr() as *const i32;
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
                == (*value)
            {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn current_new_handler_47() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*libcc2rs::LazyStatic::get(&raw mut handler_48)));
}
pub unsafe fn get_new_handler_49() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_47()).as_ptr() as *mut Option<unsafe fn()>);
}
static mut handler_48: libcc2rs::LazyStatic<Option<unsafe fn()>> =
    libcc2rs::LazyStatic::new(|| unsafe { None });
pub unsafe fn throwing_allocator_allocate_50(
    self_: LvalueRef<CxxAllocator<std_thread>>,
    mut n: usize,
) -> *mut std_thread {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_thread>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<std_thread>() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<std_thread>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_51();
    }
    return <CxxAllocator<std_thread> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_52(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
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
        throwing___throw_bad_alloc_51();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_53(
    self_: LvalueRef<CxxAllocator<std_coroutine_handle_void_>>,
    mut n: usize,
) -> *mut std_coroutine_handle_void_ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_coroutine_handle_void_>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<std_coroutine_handle_void_>() as u64)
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
        > ((((1_usize) << (47)) as u64)
            .wrapping_div(::std::mem::size_of::<std_coroutine_handle_void_>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_51();
    }
    return <CxxAllocator<std_coroutine_handle_void_> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn type_info_of_2(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        throwing___throw_bad_typeid_56();
    }
    {
        let mut node: *mut Node_54 = *libcc2rs::LazyStatic::get(&raw mut first_55);
        'loop_: while !((node).is_null()) {
            'for_body: {
                if (libc::strcmp(
                    std_type_info::name(LvalueRef::bind(&raw const (*node).info)),
                    name,
                )) == (0)
                {
                    return LvalueRef::bind(&(*node).info);
                }
            }
            node = (*node).next;
        }
    }
    (*libcc2rs::LazyStatic::get(&raw mut first_55)) = {
        let __p: *mut Node_54 = Box::leak(Box::new(<Node_54>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*libcc2rs::LazyStatic::get(&raw mut first_55));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_55))).info);
}
pub unsafe fn throwing___throw_length_error_57(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_51() {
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
pub unsafe fn throwing_operator_New_58(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_49();
        if (handler).is_none() {
            throwing___throw_bad_alloc_51();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn throwing___throw_bad_typeid_56() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_typeid = Box::leak(Box::new(<std_bad_typeid>::zero_init()));
            std_bad_typeid::constructor_1(__p);
            __p
        },
        "std::bad_typeid",
        [
            ("St10bad_typeid", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_function_call_1() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_function_call =
                Box::leak(Box::new(<std_bad_function_call>::zero_init()));
            std_bad_function_call::constructor_1(__p);
            __p
        },
        "std::bad_function_call",
        [
            ("St17bad_function_call", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn allocator_operator_EqualEqual_59(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn check_memory_of_string_60(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_51();
    }
}
pub unsafe fn throwing_basic_string_construct_44(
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
        throwing___throw_length_error_57(c"basic_string::_M_create".as_ptr());
    }
    check_memory_of_string_60(n);
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_54 {
    pub info: std_type_info,
    pub next: *mut Node_54,
}
static mut first_55: libcc2rs::LazyStatic<*mut Node_54> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<FnPtr<fn()>>,), OrphanRuleMarker>
    for std_thread
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<FnPtr<fn()>>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut FnPtr<fn()>;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            std_thread::constructor_2_1(__p, RvalueRef::bind(args));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, i32) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_coroutine_handle_void_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_thread::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_coroutine_handle_void_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_Loc_ {
    __empty: EmptyObject,
}
impl CopyAssignable for std_function_int__int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_V__std_default_delete_V__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_V__std_default_delete_V__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_W__std_default_delete_W__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_W__std_default_delete_W__::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut ready_33);
    libcc2rs::LazyStatic::get(&raw mut mu_45);
}
