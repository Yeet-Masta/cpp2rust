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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Op) ; type Pointer = *mut (Vec<libc::c_char>, Op) ; type Reference = LvalueRef<(Vec<libc::c_char>, Op) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Op) ; type Pointer = *const (Vec<libc::c_char>, Op) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Op) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false__ { type DifferenceType = isize ; type ValueType = (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Pointer = *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Reference = LvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true__ { type DifferenceType = isize ; type ValueType = (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Pointer = *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Reference = LvalueRef<Const<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_type_info);
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_type_info);
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while (((*c) as i32) != (0)) {
                'for_body: {
                    hash = ((((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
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
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0));
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ((((*a) as u8) as i32) - (((*b) as u8) as i32));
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
            let __p = (derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_typeid>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_bad_typeid, __base) as *mut std_bad_typeid);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_typeid::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_typeid,
                    __base
                ) as *const std_bad_typeid),
            ))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_typeid>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_typeid), __base) as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_typeid {
    unsafe fn upcast(__p: *mut std_bad_typeid) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_typeid> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_typeid {
        (derived_ptr!(__p, std_bad_typeid, __base) as *mut std_bad_typeid)
    }
}
impl Polymorphic for std_bad_typeid {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_typeid) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_typeid {
    unsafe fn delete_virtual(__p: *mut std_bad_typeid) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_typeid {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_typeid>) {
        let __p = (this.as_ptr() as *mut std_bad_typeid);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_typeid {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_typeid);
        return c"std::bad_typeid".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_typeid>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_typeid);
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
        let _a0 = (_a0.as_ptr() as *mut std_bad_typeid);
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_plus_void_ {
    __empty: u8,
}
impl std_plus_void_ {
    pub unsafe fn operator_call_1_long_ref_long_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i64>,
        b: LvalueRef<i64>,
    ) -> i64 {
        let this = (this.as_ptr() as *const std_plus_void_);
        let a = (a.as_ptr() as *mut i64);
        let b = (b.as_ptr() as *mut i64);
        return ((*a) + (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_minus_void_ {
    __empty: u8,
}
impl std_minus_void_ {
    pub unsafe fn operator_call_1_long_ref_long_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i64>,
        b: LvalueRef<i64>,
    ) -> i64 {
        let this = (this.as_ptr() as *const std_minus_void_);
        let a = (a.as_ptr() as *mut i64);
        let b = (b.as_ptr() as *mut i64);
        return ((*a) - (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_multiplies_void_ {
    __empty: u8,
}
impl std_multiplies_void_ {
    pub unsafe fn operator_call_1_long_ref_long_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i64>,
        b: LvalueRef<i64>,
    ) -> i64 {
        let this = (this.as_ptr() as *const std_multiplies_void_);
        let a = (a.as_ptr() as *mut i64);
        let b = (b.as_ptr() as *mut i64);
        return ((*a) * (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: u8,
}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr()
            as *const std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return libcc2rs::is_lt((StrongOrdering::from((*a).compare_chars((*b).chars()))));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_type_index_ {
    __empty: u8,
}
impl std_less_std_type_index_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_type_index>>,
        b: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_type_index_);
        let a = (a.as_ptr() as *const std_type_index);
        let b = (b.as_ptr() as *const std_type_index);
        return std_type_index::operator_lt(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}pub unsafe fn __cpp2rust_new_node_0 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__::constructor_2_1(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_1 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_2_1(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_2 ( allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_type_index >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut std_type_index);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____::constructor_2_1(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)> >>, args: LvalueRef<Const<(Vec<libc::c_char>, Op) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>);
    let args = (args.as_ptr() as *const (Vec<libc::c_char>, Op));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_4 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)> >>, args: RvalueRef<(Vec<libc::c_char>, Op) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>);
    let args = (args.as_ptr() as *mut (Vec<libc::c_char>, Op));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_5 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_6 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_7 ( allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>, args: LvalueRef<Const<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
    let args = (args.as_ptr() as *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) );
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>, args: RvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____{
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
    let args = (args.as_ptr() as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) );
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_9(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>);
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
pub unsafe fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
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
pub unsafe fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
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
pub unsafe fn __cpp2rust_copied_12(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, Op)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_13(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_14(
    __return: *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>,
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_15(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_16(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_17(
    a: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
    b: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
    let b = (b.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_18(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_19(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_20(
    a: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
    b: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
    let b = (b.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_21(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Op)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Op)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Op)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Op)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_22(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_23(
    allocator: LvalueRef<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >,
    other: LvalueRef<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
    let other = (other.as_ptr() as *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_24(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Op)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Op)>);
    let other = (other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_25(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>);
    let other = (other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_26(
    allocator: LvalueRef<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >,
    other: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
    let other = (other.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> );
    {}
}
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
pub struct std_invalid_argument {
    pub __base: std_logic_error,
}
impl std_invalid_argument {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_invalid_argument>(c"St16invalid_argument"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_invalid_argument>() {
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
            let __p = (derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument);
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
impl Upcast<std_logic_error> for std_invalid_argument {
    unsafe fn upcast(__p: *mut std_invalid_argument) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_invalid_argument> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_invalid_argument {
        (derived_ptr!(__p, std_invalid_argument, __base) as *mut std_invalid_argument)
    }
}
impl Upcast<std_exception> for std_invalid_argument {
    unsafe fn upcast(__p: *mut std_invalid_argument) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_invalid_argument> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_invalid_argument {
        (derived_ptr!(__p, std_invalid_argument, __base.__base) as *mut std_invalid_argument)
    }
}
impl Polymorphic for std_invalid_argument {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_invalid_argument) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_invalid_argument {
    unsafe fn delete_virtual(__p: *mut std_invalid_argument) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_invalid_argument {
    unsafe fn destroy_virtual(this: LvalueRef<std_invalid_argument>) {
        let __p = (this.as_ptr() as *mut std_invalid_argument);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_invalid_argument {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_invalid_argument>>) {
        let _a0 = (_a0.as_ptr() as *const std_invalid_argument);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_invalid_argument>) {
        let _a0 = (_a0.as_ptr() as *mut std_invalid_argument);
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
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
static mut kWords_27: libcc2rs::LazyStatic<usize> = libcc2rs::LazyStatic::new(|| unsafe {
    (if ((8_u64) == (0_u64)) {
        1_u64
    } else {
        (((8_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
    } as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct std_bitset_8__reference {
    set_: *mut std_bitset_8_,
    pos_: usize,
}
impl std_bitset_8__reference {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_bitset_8_ {
    words_: [u64; 1],
}
impl std_bitset_8_ {
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        (&raw mut (*this).words_).write([if ((8_u64) < (64_u64)) {
            ((value)
                & ((((1_u64) << ((8_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64)))
        } else {
            value
        }]);
    }
    pub unsafe fn to_string(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let this = (this.as_ptr() as *const std_bitset_8_);
        let mut str: Vec<libc::c_char> = vec![(zero); (8_u64 as usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_str = DestroyGuard::new(&raw mut str);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (8_u64 as usize)) {
                'for_body: {
                    if std_bitset_8_::__get(LvalueRef::bind(this), i) {
                        str[(((8_u64 as u64).wrapping_sub(1_u64) as u64).wrapping_sub((i as u64)))
                            as usize] = one;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write(std::mem::replace((&mut str), vec![0]));
        return;
    }
    pub unsafe fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = (this.as_ptr() as *const std_bitset_8_);
        return (((((*this).words_[((pos).wrapping_div(64_usize))])
            >> ((pos).wrapping_rem(64_usize)))
            & (1_u64))
            != (0_u64));
    }
}
pub unsafe fn operator_shl_28(
    os: LvalueRef<Stream>,
    set: LvalueRef<Const<std_bitset_8_>>,
) -> LvalueRef<Stream> {
    let os = (os.as_ptr() as *mut Stream);
    let set = (set.as_ptr() as *const std_bitset_8_);
    return LvalueRef::bind({
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        &mut (*{
            (*os).put_str(&string_bytes(
                (&(*temporary!(
                    __tmp_0,
                    std_bitset_8_::to_string(
                        LvalueRef::bind(&raw const (*set)),
                        &raw mut __tmp_0,
                        ('0' as libc::c_char),
                        ('1' as libc::c_char),
                    )
                ))),
            ));
            &mut (*os)
        })
    });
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
                (derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_function_call>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return (base_ptr!(__p, __base) as *mut std_exception).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_bad_function_call, __base) as *mut std_bad_function_call);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_function_call::what(LvalueRef::bind(
                (derived_ptr!(
                    (__this.as_ptr() as *const std_exception),
                    std_bad_function_call,
                    __base
                ) as *const std_bad_function_call),
            ))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_function_call>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(
            (base_ptr!((this.as_ptr() as *const std_bad_function_call), __base)
                as *const std_exception),
        ))
    }
}
impl Upcast<std_exception> for std_bad_function_call {
    unsafe fn upcast(__p: *mut std_bad_function_call) -> *mut std_exception {
        (base_ptr!(__p, __base) as *mut std_exception)
    }
}
impl Downcast<std_bad_function_call> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_bad_function_call {
        (derived_ptr!(__p, std_bad_function_call, __base) as *mut std_bad_function_call)
    }
}
impl Polymorphic for std_bad_function_call {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_bad_function_call) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_bad_function_call {
    unsafe fn delete_virtual(__p: *mut std_bad_function_call) {
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_function_call {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_function_call>) {
        let __p = (this.as_ptr() as *mut std_bad_function_call);
        let __p = (base_ptr!(__p, __base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_function_call {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_bad_function_call);
        return c"bad_function_call".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_function_call>>) {
        let _a0 = (_a0.as_ptr() as *const std_bad_function_call);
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
        let _a0 = (_a0.as_ptr() as *mut std_bad_function_call);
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { callable_ : *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , }
impl std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ >>, ) { let other = (other.as_ptr() as *const std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ ); (&raw mut (*this).callable_).write(std::ptr::null_mut() ); if ! ( ( ( * other ) . callable_ ).is_null() ) { ( * this ) . callable_ = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone_virtual ( LvalueRef::bind(&raw const ( * ( ( * other ) . callable_ ) .cast_const() ) ) , ) ;
} } pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ >, ) { let other = (other.as_ptr() as *mut std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ ); (&raw mut (*this).callable_).write(( * other ) . callable_ ); ( * other ) . callable_ = std::ptr::null_mut() ;
} pub unsafe fn operator_call ( this: LvalueRef<Const<Self>> , __return: *mut Vec<libc::c_char> , mut args : *const ::libc::c_void , ) { let this = (this.as_ptr() as *const std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ ); if ( ( * this ) . callable_ ).is_null() { throwing___throw_bad_function_call_29 ( ) ;
} std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call_virtual ( LvalueRef::bind(&raw mut ( * ( * this ) . callable_ ) ) , __return , args , ) ;
return ;
;
} pub unsafe fn operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0 ( this: LvalueRef<Self> , f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >, ) -> LvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ > { let this = (this.as_ptr() as *mut std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ ); let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> ); let mut callable : *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ = std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::make_17_class__lambda_at_program_virtual_machine_cpp_160_21_ ( RvalueRef ::bind ( f ) , ) ;
;
;
{ let __p = ( * this ) . callable_ ; if !__p.is_null() { let __p = (__p as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
( * this ) . callable_ = callable ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0_2 ( this: LvalueRef<Self> , f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >, ) -> LvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ > { let this = (this.as_ptr() as *mut std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ ); let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> ); let mut callable : *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ = std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::make_17_class__lambda_at_program_virtual_machine_cpp_160_21__2 ( RvalueRef ::bind ( f ) , ) ;
;
;
{ let __p = ( * this ) . callable_ ; if !__p.is_null() { let __p = (__p as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
( * this ) . callable_ = callable ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} unsafe fn make_17_class__lambda_at_program_virtual_machine_cpp_160_21_ ( f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >, ) -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> ); ;
;
{ } return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >::zero_init())); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) ;
} unsafe fn make_17_class__lambda_at_program_virtual_machine_cpp_160_21__2 ( f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >, ) -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> ); ;
;
{ } return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >::zero_init())); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::constructor_2(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) ;
} }
impl Destructible for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ ); { let __p = ( * this ) . callable_ ; if !__p.is_null() { let __p = (__p as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} }
impl Default for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn default() -> Self { unsafe { std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { callable_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { pub __vptr: VPtr<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable>, }
pub struct std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable { pub __type: TypeInfo, pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , ::std::any::TypeId) -> *mut (), pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>, *mut Vec<libc::c_char> ,*const ::libc::c_void ) , pub clone: unsafe fn(LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , pub type_: unsafe fn(LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> LvalueRef<Const<std_type_info >>, }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { const __VTABLE_0: std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(c"St24__cpp2rust_callable_baseINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEJPKvEE"),__cast: |__this, __type| unsafe { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),call: |__this, __a0,__a1,| pure_virtual_call(),clone: |__this, | pure_virtual_call(),type_: |__this, | pure_virtual_call(),}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>, __a0: *mut Vec<libc::c_char> ,__a1: *const ::libc::c_void ,) { let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )).__vptr.get().call; __f(this, __a0,__a1,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )).__vptr.get().clone; __f(this, ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> LvalueRef<Const<std_type_info >> { let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )).__vptr.get().type_; __f(this, ) } }
impl Polymorphic for std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (__p as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) { let __p = (__p as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __p = (__p as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); } }
impl Destructible for std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); } unsafe fn delete_object(this: *mut Self) { Self::delete_virtual(this) } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { pub __base : std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , f_ : FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> , }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { const __VTABLE_0: std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(c"St19__cpp2rust_callableIZN8Registry3regIiZ4mainE3$_0EERS0_T0_EUlPKvE_NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEJS6_EE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,__a1,| unsafe { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )), __a0,__a1,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>, __a0: *mut Vec<libc::c_char> ,__a1: *const ::libc::c_void ,) { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )), __a0,__a1,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), __base) as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), __base) as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )), ) } }
impl Upcast<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_> for std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn upcast(__p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) } }
impl Downcast<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_> for std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn downcast(__p: *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) -> *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  { (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >>, ) { let f = (f.as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> ); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> ); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , __return: *mut Vec<libc::c_char> , mut args : *const ::libc::c_void , ) { let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); { ( * this ) . f_ .call ( __return , args , ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >::zero_init())); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); return LvalueRef ::bind ( ((type_info_of_30 ( c"ZN8Registry3regIiZ4mainE3$_0EERS_T0_EUlPKvE_" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { pub __base : std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , f_ : FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> , }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { const __VTABLE_0: std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(c"St19__cpp2rust_callableIZN8Registry3regINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEZ4mainE3$_0EERS0_T0_EUlPKvE_S7_JSC_EE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,__a1,| unsafe { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 )), __a0,__a1,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 )), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>, __a0: *mut Vec<libc::c_char> ,__a1: *const ::libc::c_void ,) { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ), __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )), __a0,__a1,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>>, )  -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ), __base) as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ), __base) as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )), ) } }
impl Upcast<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_> for std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { unsafe fn upcast(__p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ) -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) } }
impl Downcast<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2> for std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn downcast(__p: *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) -> *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  { (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>) { let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >>, ) { let f = (f.as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> ); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >, ) { let f = (f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> ); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , __return: *mut Vec<libc::c_char> , mut args : *const ::libc::c_void , ) { let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ); { ( * this ) . f_ .call ( __return , args , ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ); return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >::zero_init())); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ); return LvalueRef ::bind ( ((type_info_of_30 ( c"ZN8Registry3regINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEZ4mainE3$_0EERS_T0_EUlPKvE_" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ); std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, Op) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value = (value.as_ptr() as *const (Vec<libc::c_char>, Op) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___ { pub unsafe fn key ( value: LvalueRef<Const<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >>, ) -> LvalueRef<Const<std_type_index >> { let value = (value.as_ptr() as *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, Op)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, Op)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, Op)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  = ( * this ) . __node_ ; __cpp2rust_delete_9 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, i32)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ = ( * this ) . __node_ ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = ( * this ) . __node_ ; __cpp2rust_delete_10 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ , pub __allocator_ : *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  = ( * this ) . __node_ ; __cpp2rust_delete_11 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, Op) >>, ) { let args = (args.as_ptr() as *const (Vec<libc::c_char>, Op) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, Op) >, ) { let args = (args.as_ptr() as *mut (Vec<libc::c_char>, Op) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<libc::c_char> >, ) { let key = (key.as_ptr() as *mut Vec<libc::c_char> ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace((&mut ( * key ) ), vec![0]) ) ;
(&raw mut (*&raw mut (*this).value).1).write(0_u8 ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, Op),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ ) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) { let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i32) >, ) { let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<libc::c_char> >, ) { let key = (key.as_ptr() as *mut Vec<libc::c_char> ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace((&mut ( * key ) ), vec![0]) ) ;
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
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >>, ) { let args = (args.as_ptr() as *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >, ) { let args = (args.as_ptr() as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_type_index >, ) { let key = (key.as_ptr() as *mut std_type_index ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(( * key ) ) ;
(&raw mut (*&raw mut (*this).value).1).write(<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ >::default() ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub __base : std___cpp2rust_tree_link , pub value : (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) , }
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& ( * _a0 ) . value ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
pub unsafe fn __cpp2rust_tree_next_31(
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
pub unsafe fn __cpp2rust_tree_previous_32(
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
pub unsafe fn __cpp2rust_tree_replace_33(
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
pub unsafe fn __cpp2rust_tree_rotate_left_34(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_33(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_35(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_33(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_36(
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
                __cpp2rust_tree_rotate_left_34(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_35(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_35(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_34(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, Op) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, Op) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ ) ) . value as *mut (Vec<libc::c_char>, Op) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_31 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_31 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Op) ; type Pointer = *mut (Vec<libc::c_char>, Op) ; type Reference = LvalueRef<(Vec<libc::c_char>, Op) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Op) ; type Pointer = *const (Vec<libc::c_char>, Op) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Op) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, i32) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, i32) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value as *mut (Vec<libc::c_char>, i32) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_31 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_31 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) ) . value as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_31 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_31 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type DifferenceType = isize ; type ValueType = (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Pointer = *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Reference = LvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ ); return ( ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) ) . value as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ) ) .cast_const() ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { type DifferenceType = isize ; type ValueType = (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Pointer = *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Reference = LvalueRef<Const<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_37(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_38(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_39(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_40(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ );
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    allocator_: CxxAllocator<(Vec<libc::c_char>, Op)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_12 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__find_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); __cpp2rust_delete_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, Op)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Op)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = & position ; temporary!(__tmp_1 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_37 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_1 ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_2: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_2 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___enum_Op_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Op) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_32 ( parent , ) ;
} return if std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_36 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); { return { temporary!(__tmp_3: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_3, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_3 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___enum_Op__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_0 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___enum_Op__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, Op) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, Op) ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___enum_Op_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, Op) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, Op) ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Op)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, Op)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_24 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, Op)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Op)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Op)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, Op)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_21 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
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
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_13 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); __cpp2rust_delete_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = & position ; temporary!(__tmp_4 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_4 ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_5 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_32 ( parent , ) ;
} return if std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_36 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); { return { temporary!(__tmp_6: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_6, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_6 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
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
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_1 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32) ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32) ); return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_25 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_22 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { header_ : *mut std___cpp2rust_tree_link , size_ : usize , compare_ : std_less_std_type_index_ , allocator_ : CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> , }
impl std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_type_index_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_14 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_55 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let key = (key.as_ptr() as *const std_type_index ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__find_81_class_std_type_index ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_type_index >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let key = (key.as_ptr() as *const std_type_index ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__lower_bound_79_class_std_type_index ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); __cpp2rust_delete_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); if ( { let _a: *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ = ZeroInitialization::zero_init());! ( ( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  = & position ; temporary!(__tmp_7 = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_7 ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_8 = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__new_75_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr____ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ) ) ) , ) ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_type_index >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) ) . value ) , ) ).as_ptr() as *const std_type_index ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let key = (key.as_ptr() as *const std_type_index ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_type_index ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_32 ( parent , ) ;
} return if std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_type_index ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_type_index ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_36 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index ) ) , ) ;
;
;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); { return { temporary!(__tmp_9: (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_9, std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_9 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__new_75_const_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr_____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_type_index ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_type_index >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut std_type_index ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr_____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let args = (args.as_ptr() as *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ); return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let args = (args.as_ptr() as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ); return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let key = (key.as_ptr() as *const std_type_index ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_type_index ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let key = (key.as_ptr() as *const std_type_index ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__lower_bound_79_class_std_type_index ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const std_type_index ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_26 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_23 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___Op__value_compare {
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___Op__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_> for std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ) -> *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ) } }
impl Downcast<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___> for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ ) -> *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___  { (derived_ptr!(__p, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___, __base) as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ) } }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<Op > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); return LvalueRef ::bind ( { temporary!(__tmp_10: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_10, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_10 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::__try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_11: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  = ( { temporary!(__tmp_11 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_11 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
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
impl Upcast<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_> for std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ) -> *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ) } }
impl Downcast<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___> for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ ) -> *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  { (derived_ptr!(__p, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___, __base) as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ) } }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); return LvalueRef ::bind ( { temporary!(__tmp_12: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_12, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_12 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn at_5 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::find_54 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_13: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = & position ; temporary!(__tmp_13 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ); operator_eq_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_13 ) , ) } ) } { throwing___throw_out_of_range_41 ( c"map::at" .as_ptr() , ) ;
} return LvalueRef ::bind ( & mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(&raw const position ) , ) ) ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::__try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_14: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = ( { temporary!(__tmp_14 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_14 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_type_index__std_function_std_basic_string_char___const_void_ptr____value_compare
{
    compare_: std_less_std_type_index_,
}
impl std_map_std_type_index__std_function_std_basic_string_char___const_void_ptr____value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { pub __base : std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ , }
impl Upcast<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_> for std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { unsafe fn upcast(__p: *mut std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ) -> *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ) } }
impl Downcast<std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____> for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ ) -> *mut std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____  { (derived_ptr!(__p, std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____, __base) as *mut std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ) } }
impl std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_type_index >, ) -> LvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ > { let this = (this.as_ptr() as *mut std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ); let key = (key.as_ptr() as *mut std_type_index ); return LvalueRef ::bind ( { temporary!(__tmp_15: (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_15, std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_15 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_, bool) , key: RvalueRef<std_type_index >, ) { let this = (this.as_ptr() as *mut std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ); let key = (key.as_ptr() as *mut std_type_index ); std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::__try_emplace_12_class_std_type_index ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_type_index ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_, bool) , key: RvalueRef<std_type_index >, ) { let this = (this.as_ptr() as *mut std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ ); let key = (key.as_ptr() as *mut std_type_index ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_16: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  = ( { temporary!(__tmp_16 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__new_75_struct_std___cpp2rust_mapped_class_std_type_index ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_16 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_index {
    info_: *const std_type_info,
}
impl std_type_index {
    pub unsafe fn constructor_1(this: *mut Self, info: LvalueRef<Const<std_type_info>>) {
        let info = (info.as_ptr() as *const std_type_info);
        (&raw mut (*this).info_).write((info));
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = (this.as_ptr() as *const std_type_index);
        return std_type_info::name(LvalueRef::bind(&raw const (*(*this).info_)));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_type_index);
        return std_type_info::hash_code(LvalueRef::bind(&raw const (*(*this).info_)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_index);
        let other = (other.as_ptr() as *const std_type_index);
        return ({
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::operator_eq(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        });
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_type_index);
        let other = (other.as_ptr() as *const std_type_index);
        if ({
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::operator_eq(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        }) {
            return (libcc2rs::STRONG_ORDERING_EQUAL);
        }
        return if ({
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::before(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        }) {
            (libcc2rs::STRONG_ORDERING_LESS)
        } else {
            (libcc2rs::STRONG_ORDERING_GREATER)
        };
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_index);
        let other = (other.as_ptr() as *const std_type_index);
        return ({
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::before(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        });
    }
    pub unsafe fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_index);
        let other = (other.as_ptr() as *const std_type_index);
        return ({
            let _other: *const std_type_info = &(*(*this).info_);
            std_type_info::before(
                LvalueRef::bind(&raw const (*(*other).info_)),
                LvalueRef::bind(_other),
            )
        });
    }
    pub unsafe fn operator_le(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_index);
        let other = (other.as_ptr() as *const std_type_index);
        return !({
            let _other: *const std_type_info = &(*(*this).info_);
            std_type_info::before(
                LvalueRef::bind(&raw const (*(*other).info_)),
                LvalueRef::bind(_other),
            )
        });
    }
    pub unsafe fn operator_ge(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_index);
        let other = (other.as_ptr() as *const std_type_index);
        return !({
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::before(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        });
    }
}
pub type Op = u8;
pub const Op_Push: Op = 0;
pub const Op_Add: Op = 1;
pub const Op_Sub: Op = 2;
pub const Op_Mul: Op = 3;
pub const Op_Jmp: Op = 4;
pub const Op_Jz: Op = 5;
pub const Op_Load: Op = 6;
pub const Op_Store: Op = 7;
pub const Op_Print: Op = 8;
pub const Op_Call: Op = 9;
pub const Op_Ret: Op = 10;
pub const Op_Halt: Op = 11;
pub unsafe fn operator_shl_42(os: LvalueRef<Stream>, mut o: Op) -> LvalueRef<Stream> {
    let os = (os.as_ptr() as *mut Stream);
    return LvalueRef::bind(
        &mut (*{
            (*os).put_str(
                ::std::ffi::CStr::from_ptr(
                    ((*libcc2rs::LazyStatic::get(&raw mut n_43))[(o as i32) as usize])
                        as *const libc::c_char,
                )
                .to_bytes(),
            );
            &mut (*os)
        }),
    );
}
static mut n_43: libcc2rs::LazyStatic<[*const libc::c_char; 12]> =
    libcc2rs::LazyStatic::new(|| unsafe {
        [
            c"push".as_ptr(),
            c"add".as_ptr(),
            c"sub".as_ptr(),
            c"mul".as_ptr(),
            c"jmp".as_ptr(),
            c"jz".as_ptr(),
            c"load".as_ptr(),
            c"store".as_ptr(),
            c"print".as_ptr(),
            c"call".as_ptr(),
            c"ret".as_ptr(),
            c"halt".as_ptr(),
        ]
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Insn {
    pub op: Op,
    pub arg: i32,
}
impl Insn {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Insn {
    fn default() -> Self {
        unsafe { Insn { op: 0_u8, arg: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct VmError {
    pub __base: std_runtime_error,
    pc_: usize,
}
impl VmError {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<VmError>(c"7VmError"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, VmError, __base.__base) as *mut VmError);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<VmError>() {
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
            let __p = (derived_ptr!(__this, VmError, __base.__base) as *mut VmError);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, VmError, __base.__base) as *mut VmError);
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
impl Upcast<std_runtime_error> for VmError {
    unsafe fn upcast(__p: *mut VmError) -> *mut std_runtime_error {
        (base_ptr!(__p, __base) as *mut std_runtime_error)
    }
}
impl Downcast<VmError> for std_runtime_error {
    unsafe fn downcast(__p: *mut std_runtime_error) -> *mut VmError {
        (derived_ptr!(__p, VmError, __base) as *mut VmError)
    }
}
impl Upcast<std_exception> for VmError {
    unsafe fn upcast(__p: *mut VmError) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<VmError> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut VmError {
        (derived_ptr!(__p, VmError, __base.__base) as *mut VmError)
    }
}
impl Polymorphic for VmError {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut VmError) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl VmError {
    unsafe fn delete_virtual(__p: *mut VmError) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl VmError {
    unsafe fn destroy_virtual(this: LvalueRef<VmError>) {
        let __p = (this.as_ptr() as *mut VmError);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl VmError {
    pub unsafe fn constructor_1(
        this: *mut Self,
        m: LvalueRef<Const<Vec<libc::c_char>>>,
        mut pc: usize,
    ) {
        let m = (m.as_ptr() as *const Vec<libc::c_char>);
        {
            temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_17 = {
                        let mut __s = ({
                            let mut __tmp2 = ((*m).clone());
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                (c" at ".as_ptr()),
                                (0..).position(|i| *(c" at ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        });
                        __s.append_chars(
                            (*temporary!(
                                __tmp_18 = (pc as u64)
                                    .format_into(&mut std::fmt::NumBuffer::new())
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&VmError::__VTABLE_0));
        (&raw mut (*this).pc_).write(pc);
    }
    pub unsafe fn pc(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const VmError);
        return (*this).pc_;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<VmError>>) {
        let _a0 = (_a0.as_ptr() as *const VmError);
        std_runtime_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&VmError::__VTABLE_0));
        (&raw mut (*this).pc_).write((*_a0).pc_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<VmError>) {
        let _a0 = (_a0.as_ptr() as *mut VmError);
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&VmError::__VTABLE_0));
        (&raw mut (*this).pc_).write((*_a0).pc_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct Vm {
    st_: CxxVector<i64>,
    calls_: CxxVector<u64>,
    mem_: [i64; 8],
    out_: *mut Stream,
    pc_: usize,
    run_: bool,
}
impl Vm {
    unsafe fn pop(this: LvalueRef<Self>) -> i64 {
        let this = (this.as_ptr() as *mut Vm);
        if ((*this).st_).empty() {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut VmError = Box::leak(Box::new(<VmError>::zero_init()));
                    {
                        temporary!(__tmp_19: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        VmError::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_19 = std::slice::from_raw_parts(
                                    (c"underflow".as_ptr()),
                                    (0..)
                                        .take_while(|&i| *(c"underflow".as_ptr()).add(i) != 0)
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            )),
                            (*this).pc_,
                        )
                    };
                    __p
                },
                "VmError",
                [
                    ("7VmError", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        let mut v: i64 = (*((*this).st_).back());
        CxxVector::pop_back((&mut (*this).st_).bind_lvalue());
        return v;
    }
    unsafe fn push(this: LvalueRef<Self>, mut a: i32) {
        let this = (this.as_ptr() as *mut Vm);
        CxxVector::push_back((&mut (*this).st_).bind_lvalue(), (a as i64));
    }
    unsafe fn jmp(this: LvalueRef<Self>, mut a: i32) {
        let this = (this.as_ptr() as *mut Vm);
        (*this).pc_ = (a as usize);
    }
    unsafe fn jz(this: LvalueRef<Self>, mut a: i32) {
        let this = (this.as_ptr() as *mut Vm);
        if !(Vm::pop(LvalueRef::bind(this)) != 0) {
            (*this).pc_ = (a as usize);
        }
    }
    unsafe fn load(this: LvalueRef<Self>, mut a: i32) {
        let this = (this.as_ptr() as *mut Vm);
        CxxVector::push_back(
            (&mut (*this).st_).bind_lvalue(),
            (*((array_at_45(LvalueRef::bind(&mut (*this).mem_), (a as usize))).as_ptr()
                as *mut i64)),
        );
    }
    unsafe fn store(this: LvalueRef<Self>, mut a: i32) {
        let this = (this.as_ptr() as *mut Vm);
        (*((array_at_45(LvalueRef::bind(&mut (*this).mem_), (a as usize))).as_ptr() as *mut i64)) =
            Vm::pop(LvalueRef::bind(this));
    }
    unsafe fn print(this: LvalueRef<Self>, mut _a0: i32) {
        let this = (this.as_ptr() as *mut Vm);
        {
            {
                let mut __tmp_20 = { Vm::pop(LvalueRef::bind(this)) };
                (*(*this).out_).put((__tmp_20));
            };
            {
                (*(*this).out_).put((' ' as libc::c_char));
            }
        };
    }
    unsafe fn call(this: LvalueRef<Self>, mut a: i32) {
        let this = (this.as_ptr() as *mut Vm);
        CxxVector::push_back((&mut (*this).calls_).bind_lvalue(), ((*this).pc_ as u64));
        (*this).pc_ = (a as usize);
    }
    unsafe fn ret(this: LvalueRef<Self>, mut _a0: i32) {
        let this = (this.as_ptr() as *mut Vm);
        (*this).pc_ = ((*((*this).calls_).back()) as usize);
        CxxVector::pop_back((&mut (*this).calls_).bind_lvalue());
    }
    unsafe fn halt(this: LvalueRef<Self>, mut _a0: i32) {
        let this = (this.as_ptr() as *mut Vm);
        (*this).run_ = false;
    }
    pub unsafe fn constructor_1(this: *mut Self, o: LvalueRef<Stream>) {
        let o = (o.as_ptr() as *mut Stream);
        Constructor::construct((&raw mut (*this).st_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).st_));
            }
        });
        Constructor::construct((&raw mut (*this).calls_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).calls_));
            }
        });
        (&raw mut (*this).mem_).write(std::array::from_fn::<_, 8, _>(|_| 0_i64));
        (&raw mut (*this).out_).write(o);
        (&raw mut (*this).pc_).write(0_usize);
        (&raw mut (*this).run_).write(true);
    }
    pub unsafe fn exec(this: LvalueRef<Self>, p: LvalueRef<Const<CxxVector<Insn>>>) {
        let this = (this.as_ptr() as *mut Vm);
        let p = (p.as_ptr() as *const CxxVector<Insn>);
        {
            (*this).pc_ = 0_usize;
            (*this).run_ = true
        };
        'loop_: while ((*this).run_) && (((*this).pc_) < ((*p).size())) {
            let mut __decomp_46: Insn = (*match ({ (*this).pc_.postfix_inc() },) {
                (mut __tmp_21,) => &*(*p).element((__tmp_21)),
            });
            (*libcc2rs::LazyStatic::get(&raw mut table__44))[(__decomp_46.op as usize)]
                .call(LvalueRef::bind(&mut (*this)), __decomp_46.arg);
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Vm>) {
        let _a0 = (_a0.as_ptr() as *mut Vm);
        Constructor::construct((&raw mut (*this).st_), ((&mut (*_a0).st_).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).st_));
            }
        });
        Constructor::construct(
            (&raw mut (*this).calls_),
            ((&mut (*_a0).calls_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).calls_));
            }
        });
        for __i in 0..8 {
            Constructor::construct(
                &raw mut (*(&raw mut (*this).mem_))[__i],
                ((&raw mut ((&mut (*_a0)).mem_)[__i]).bind_rvalue(),),
            );
        }
        (&raw mut (*this).out_).write((*_a0).out_);
        (&raw mut (*this).pc_).write((*_a0).pc_);
        (&raw mut (*this).run_).write((*_a0).run_);
    }
    unsafe fn bin_2_struct_std_plus_void_(this: LvalueRef<Self>, mut _a0: i32) {
        let this = (this.as_ptr() as *mut Vm);
        let mut b: i64 = Vm::pop(LvalueRef::bind(this));
        let mut a: i64 = Vm::pop(LvalueRef::bind(this));
        {
            temporary!(__tmp_22: std_plus_void_ = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut (*this).st_).bind_lvalue(),
                (std_plus_void_::operator_call_1_long_ref_long_ref(
                    LvalueRef::bind(&(*(temporary!(__tmp_22 = <std_plus_void_>::default())))),
                    LvalueRef::bind(&mut a),
                    LvalueRef::bind(&mut b),
                )),
            )
        };
    }
    unsafe fn bin_2_struct_std_minus_void_(this: LvalueRef<Self>, mut _a0: i32) {
        let this = (this.as_ptr() as *mut Vm);
        let mut b: i64 = Vm::pop(LvalueRef::bind(this));
        let mut a: i64 = Vm::pop(LvalueRef::bind(this));
        {
            temporary!(__tmp_23: std_minus_void_ = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut (*this).st_).bind_lvalue(),
                (std_minus_void_::operator_call_1_long_ref_long_ref(
                    LvalueRef::bind(&(*(temporary!(__tmp_23 = <std_minus_void_>::default())))),
                    LvalueRef::bind(&mut a),
                    LvalueRef::bind(&mut b),
                )),
            )
        };
    }
    unsafe fn bin_2_struct_std_multiplies_void_(this: LvalueRef<Self>, mut _a0: i32) {
        let this = (this.as_ptr() as *mut Vm);
        let mut b: i64 = Vm::pop(LvalueRef::bind(this));
        let mut a: i64 = Vm::pop(LvalueRef::bind(this));
        {
            temporary!(__tmp_24: std_multiplies_void_ = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut (*this).st_).bind_lvalue(),
                (std_multiplies_void_::operator_call_1_long_ref_long_ref(
                    LvalueRef::bind(&(*(temporary!(__tmp_24 = <std_multiplies_void_>::default())))),
                    LvalueRef::bind(&mut a),
                    LvalueRef::bind(&mut b),
                )),
            )
        };
    }
}
static mut table__44: libcc2rs::LazyStatic<
    [MemberFunctionPointer<Option<unsafe fn(LvalueRef<Vm>, i32)>>; 12],
> = libcc2rs::LazyStatic::new(|| unsafe {
    ([
        MemberFunctionPointer::new(Some(Vm::push as unsafe fn(LvalueRef<Vm>, i32))),
        MemberFunctionPointer::new(Some(
            Vm::bin_2_struct_std_plus_void_ as unsafe fn(LvalueRef<Vm>, i32),
        )),
        MemberFunctionPointer::new(Some(
            Vm::bin_2_struct_std_minus_void_ as unsafe fn(LvalueRef<Vm>, i32),
        )),
        MemberFunctionPointer::new(Some(
            Vm::bin_2_struct_std_multiplies_void_ as unsafe fn(LvalueRef<Vm>, i32),
        )),
        MemberFunctionPointer::new(Some(Vm::jmp as unsafe fn(LvalueRef<Vm>, i32))),
        MemberFunctionPointer::new(Some(Vm::jz as unsafe fn(LvalueRef<Vm>, i32))),
        MemberFunctionPointer::new(Some(Vm::load as unsafe fn(LvalueRef<Vm>, i32))),
        MemberFunctionPointer::new(Some(Vm::store as unsafe fn(LvalueRef<Vm>, i32))),
        MemberFunctionPointer::new(Some(Vm::print as unsafe fn(LvalueRef<Vm>, i32))),
        MemberFunctionPointer::new(Some(Vm::call as unsafe fn(LvalueRef<Vm>, i32))),
        MemberFunctionPointer::new(Some(Vm::ret as unsafe fn(LvalueRef<Vm>, i32))),
        MemberFunctionPointer::new(Some(Vm::halt as unsafe fn(LvalueRef<Vm>, i32))),
    ])
});
pub unsafe fn assemble_47(__return: *mut CxxVector<Insn>, in_: LvalueRef<Stream>) {
    let in_ = (in_.as_ptr() as *mut Stream);
    object!(ops, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::constructor_1());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) <= (Op_Halt as i32)) {
            'for_body: {
                let mut os: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
                let _dtor_os = DestroyGuard::new(&raw mut os);
                ({
                    let _os: *mut Stream = &mut os;
                    operator_shl_42(LvalueRef::bind(_os), ((i) as Op))
                });
                {
                    temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    ( * ((( { temporary!(__tmp_25 = bytes_to_string((os ).contents().to_vec()) ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ :: operator_index_4 ( LvalueRef::bind(&raw mut ops ) , RvalueRef ::bind ( & mut __tmp_25 ) , ) } ) ).as_ptr() as *mut Op ) ) = ( ( i ) as Op )
                };
            }
            i.prefix_inc();
        }
    }
    object!(labels, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1());
    object!(fix, (CxxVector<(u64, Vec<libc::c_char>)>), |fix| {
        Constructor::construct((fix), ())
    });
    object!(p, (CxxVector<Insn>), |p| Constructor::construct((p), ()));
    let mut line: Vec<libc::c_char> = vec![0];
    let _dtor_line = DestroyGuard::new(&raw mut line);
    let mut no: i32 = 0;
    'loop_: while !(*{
        (*in_).get_line((&mut line), b'\n');
        &mut (*in_)
    })
    .is_failed()
    {
        no.prefix_inc();
        {
            let mut c: usize = (line).find_chars(&[(';' as libc::c_char)], (0_usize));
            if ((c) != (usize::MAX)) {
                throwing_basic_string_erase_48(LvalueRef::bind(&mut line), c, usize::MAX);
            }
        }
        let mut ls: Stream = Stream::from_bytes(string_bytes((&line)), (Stream::IN) | Stream::IN);
        let _dtor_ls = DestroyGuard::new(&raw mut ls);
        let mut w: Vec<libc::c_char> = vec![0];
        let _dtor_w = DestroyGuard::new(&raw mut w);
        if (*{
            (ls).extract_string((&mut w));
            &mut (ls)
        })
        .is_failed()
        {
            continue 'loop_;
        }
        if (((*{
            let __n = (w).len() - 2;
            &mut (w)[__n]
        }) as i32)
            == ((':' as libc::c_char) as i32))
        {
            {
                temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ( * ((( { temporary!(__tmp_26, ( { let _self_: *const Vec<libc::c_char>  = & w ; let _n: usize  = ( ((w ).len() - 1) ) . wrapping_sub ( 1_usize ) ; throwing_basic_string_substr_49 ( &raw mut __tmp_26 , LvalueRef ::bind ( _self_ ) , 0_usize , _n , ) } ) ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_4 ( LvalueRef::bind(&raw mut labels ) , RvalueRef ::bind ( & mut __tmp_26 ) , ) } ) ).as_ptr() as *mut i32 ) ) = ( ( (p ).size() ) as i32 )
            };
            continue 'loop_;
        }
        let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::find_54 ( LvalueRef::bind(&raw mut ops . __base ) , LvalueRef ::bind ( & w ) , ) ;
        if {
            temporary!(__tmp_27: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = & it ;
                temporary!(__tmp_27 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::end_21 ( LvalueRef::bind(&raw mut ops . __base ) , ) );
                operator_eq_37(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_27))
            })
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_invalid_argument =
                        Box::leak(Box::new(<std_invalid_argument>::zero_init()));
                    {
                        temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        std_invalid_argument::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_28 = {
                                    let mut __s = ({
                                        let mut __tmp2 = ({
                                            let mut __s = ::std::slice::from_raw_parts(
                                                (c"line ".as_ptr()),
                                                libc::strlen((c"line ".as_ptr())),
                                            )
                                            .to_vec();
                                            __s.extend_from_slice(
                                                (&(*temporary!(
                                                    __tmp_29 =
                                                        (no).format_into(
                                                            &mut std::fmt::NumBuffer::new()
                                                        )
                                                        .bytes()
                                                        .map(|__b| __b as libc::c_char)
                                                        .chain([0])
                                                        .collect::<Vec<_>>()
                                                ))),
                                            );
                                            __s
                                        });
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            (c": ".as_ptr()),
                                            (0..)
                                                .position(|i| *(c": ".as_ptr()).add(i) == 0)
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    });
                                    __s.append_chars((w).chars());
                                    __s
                                }
                            )),
                        )
                    };
                    __p
                },
                "std::invalid_argument",
                [
                    ("St16invalid_argument", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        let mut in_ : Insn = Insn { op : (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ).1 , arg : 0 , } ;
        {
            let mut a: Vec<libc::c_char> = vec![0];
            let _dtor_a = DestroyGuard::new(&raw mut a);
            if !(*{
                (ls).extract_string((&mut a));
                &mut (ls)
            })
            .is_failed()
            {
                let mut used: usize = 0_usize;
                match ::libcc2rs::catch::<()>(&["St16invalid_argument"], || unsafe {
                    in_.arg = stoi_50(LvalueRef::bind(&a), (&mut used as *mut usize), 0);
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        if let Some(__thrown) =
                            __caught.get::<*mut std_invalid_argument>("St16invalid_argument")
                        {
                            &mut *CxxVector::emplace_back(
                                (&mut fix).bind_lvalue(),
                                (
                                    <RvalueRef<u64>>::bind(&mut (((p).size()) as u64)),
                                    <LvalueRef<Vec<libc::c_char>>>::bind(&mut a),
                                ),
                            );
                        } else {
                            unreachable!()
                        }
                    }
                    _ => unreachable!(),
                };
            }
        }
        CxxVector::push_back((&mut p).bind_lvalue(), (in_));
    }
    {
        let mut __begin1: RandomAccessIterator<(u64, Vec<libc::c_char>)> = (fix).begin();
        let mut __end1: RandomAccessIterator<(u64, Vec<libc::c_char>)> = (fix).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let __decomp_51: *mut (u64, Vec<libc::c_char>) =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (u64, Vec<libc::c_char>)));
            let i: *mut u64 = &mut *(*__decomp_51).get_mut::<0>();
            let l: *mut Vec<libc::c_char> = &mut *(*__decomp_51).get_mut::<1>();
            (*(p ).element((( ( * i ) as usize ) ))) . arg = ( * ((std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::at_5 ( LvalueRef::bind(&raw mut labels ) , LvalueRef ::bind ( & ( * l ) ) , ) ).as_ptr() as *mut i32 ) ) ;
        }
    }
    Constructor::construct((__return), ((&mut p).bind_rvalue(),));
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Registry { f_ : std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ , }
impl Registry {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_1(&raw mut (*this).f_) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Registry>>) {
        let _a0 = (_a0.as_ptr() as *const Registry);
        std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_3(&raw mut (*this).f_, LvalueRef::bind(& ( * _a0 ) . f_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Registry>) {
        let _a0 = (_a0.as_ptr() as *mut Registry);
        std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_4(&raw mut (*this).f_, RvalueRef::bind(& mut ( * _a0 ) . f_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn reg_1_int_class__lambda_at_program_virtual_machine_cpp_231_14_(
        this: LvalueRef<Self>,
        mut f: FnPtr<fn(*mut Vec<libc::c_char>, i32)>,
    ) -> LvalueRef<Registry> {
        let this = (this.as_ptr() as *mut Registry);
        {
            temporary!(__tmp_30: std_type_index = ZeroInitialization::zero_init());
            temporary!(__tmp_31: FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_31 = lambda!(
                        {
                            let f: FnPtr<fn(*mut Vec<libc::c_char>, i32)> = f.copy_from();
                        },
                        |__return: *mut Vec<libc::c_char>, mut p: *const ::libc::c_void| {
                            f.call(__return, (*(p as *const i32)));
                            return;
                        }
                    )
                );
                std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0 ( LvalueRef::bind(&raw mut ( * ((( { temporary!(__tmp_30, std_type_index::constructor_1(&raw mut __tmp_30, LvalueRef::bind(((type_info_of_30 ( c"i" .as_ptr() , ) ).as_ptr() as *const std_type_info ) )) ); std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ :: operator_index_4 ( LvalueRef::bind(&raw mut ( * this ) . f_ ) , RvalueRef ::bind ( & mut __tmp_30 ) , ) } ) ).as_ptr() as *mut std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ ) ) ) , RvalueRef ::bind ( & mut __tmp_31 ) , )
            })
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn reg_1_class_std_basic_string_char__class__lambda_at_program_virtual_machine_cpp_233_24_(
        this: LvalueRef<Self>,
        mut f: FnPtr<fn(*mut Vec<libc::c_char>, LvalueRef<Const<Vec<libc::c_char>>>)>,
    ) -> LvalueRef<Registry> {
        let this = (this.as_ptr() as *mut Registry);
        {
            temporary!(__tmp_32: std_type_index = ZeroInitialization::zero_init());
            temporary!(__tmp_33: FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_33 = lambda!(
                        {
                            let f: FnPtr<
                                fn(*mut Vec<libc::c_char>, LvalueRef<Const<Vec<libc::c_char>>>),
                            > = f.copy_from();
                        },
                        |__return: *mut Vec<libc::c_char>, mut p: *const ::libc::c_void| {
                            f.call(
                                __return,
                                LvalueRef::bind(&(*(p as *const Vec<libc::c_char>))),
                            );
                            return;
                        }
                    )
                );
                std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0_2 ( LvalueRef::bind(&raw mut ( * ((( { temporary!(__tmp_32, std_type_index::constructor_1(&raw mut __tmp_32, LvalueRef::bind(((type_info_of_30 ( c"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" .as_ptr() , ) ).as_ptr() as *const std_type_info ) )) ); std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ :: operator_index_4 ( LvalueRef::bind(&raw mut ( * this ) . f_ ) , RvalueRef ::bind ( & mut __tmp_32 ) , ) } ) ).as_ptr() as *mut std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ ) ) ) , RvalueRef ::bind ( & mut __tmp_33 ) , )
            })
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn show_2_int(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        t: LvalueRef<Const<i32>>,
    ) {
        let this = (this.as_ptr() as *const Registry);
        let t = (t.as_ptr() as *const i32);
        let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ = { temporary!(__tmp_34: std_type_index = ZeroInitialization::zero_init());( { temporary!(__tmp_34, std_type_index::constructor_1(&raw mut __tmp_34, LvalueRef::bind(((type_info_of_30 ( c"i" .as_ptr() , ) ).as_ptr() as *const std_type_info ) )) ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::find_55 ( LvalueRef::bind(&raw const ( * this ) . f_ . __base ) , LvalueRef ::bind ( & mut __tmp_34 ) , ) } ) } ;
        if {
            temporary!(__tmp_35: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = & it ;
                temporary!(__tmp_35 = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_22 ( LvalueRef::bind(&raw const ( * this ) . f_ . __base ) , ) );
                operator_eq_38(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_35))
            })
        } {
            (__return).write(
                std::slice::from_raw_parts(
                    (c"?".as_ptr()),
                    (0..).take_while(|&i| *(c"?".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec(),
            );
        } else {
            std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_call ( LvalueRef::bind(&raw const (( * std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ).1 ) , __return , ( ( t ) as *const ::libc::c_void ) , ) ;
        };
        return;
    }
    pub unsafe fn show_2_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        t: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = (this.as_ptr() as *const Registry);
        let t = (t.as_ptr() as *const Vec<libc::c_char>);
        let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ = { temporary!(__tmp_36: std_type_index = ZeroInitialization::zero_init());( { temporary!(__tmp_36, std_type_index::constructor_1(&raw mut __tmp_36, LvalueRef::bind(((type_info_of_30 ( c"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" .as_ptr() , ) ).as_ptr() as *const std_type_info ) )) ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::find_55 ( LvalueRef::bind(&raw const ( * this ) . f_ . __base ) , LvalueRef ::bind ( & mut __tmp_36 ) , ) } ) } ;
        if {
            temporary!(__tmp_37: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = & it ;
                temporary!(__tmp_37 = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_22 ( LvalueRef::bind(&raw const ( * this ) . f_ . __base ) , ) );
                operator_eq_38(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_37))
            })
        } {
            (__return).write(
                std::slice::from_raw_parts(
                    (c"?".as_ptr()),
                    (0..).take_while(|&i| *(c"?".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec(),
            );
        } else {
            std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_call ( LvalueRef::bind(&raw const (( * std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ).1 ) , __return , ( ( t ) as *const ::libc::c_void ) , ) ;
        };
        return;
    }
    pub unsafe fn show_2_double(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        t: LvalueRef<Const<f64>>,
    ) {
        let this = (this.as_ptr() as *const Registry);
        let t = (t.as_ptr() as *const f64);
        let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ = { temporary!(__tmp_38: std_type_index = ZeroInitialization::zero_init());( { temporary!(__tmp_38, std_type_index::constructor_1(&raw mut __tmp_38, LvalueRef::bind(((type_info_of_30 ( c"d" .as_ptr() , ) ).as_ptr() as *const std_type_info ) )) ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::find_55 ( LvalueRef::bind(&raw const ( * this ) . f_ . __base ) , LvalueRef ::bind ( & mut __tmp_38 ) , ) } ) } ;
        if {
            temporary!(__tmp_39: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = & it ;
                temporary!(__tmp_39 = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_22 ( LvalueRef::bind(&raw const ( * this ) . f_ . __base ) , ) );
                operator_eq_38(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_39))
            })
        } {
            (__return).write(
                std::slice::from_raw_parts(
                    (c"?".as_ptr()),
                    (0..).take_while(|&i| *(c"?".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec(),
            );
        } else {
            std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_call ( LvalueRef::bind(&raw const (( * std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ).1 ) , __return , ( ( t ) as *const ::libc::c_void ) , ) ;
        };
        return;
    }
}
pub unsafe fn crc_52(s: LvalueRef<Const<Vec<libc::c_char>>>) -> u32 {
    let s = (s.as_ptr() as *const Vec<libc::c_char>);
    let mut c: u32 = !0_u32;
    {
        let mut __begin1: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*s).as_ptr().cast_mut());
        let mut __end1: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*s).as_ptr().add((*s).len() - 1).cast_mut());
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut ch: u8 = ((*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *const libc::c_char)) as u8);
            c = (((*libcc2rs::LazyStatic::get(&raw mut t_53))
                [((((c) ^ (ch as u32)) & (255_u32)) as usize)])
                ^ ((c) >> (8)));
        }
    }
    return !c;
}
static mut t_53: libcc2rs::LazyStatic<[u32; 256]> = libcc2rs::LazyStatic::new(|| unsafe {
    {
        let mut __v: [u32; 256] = ZeroInitialization::zero_init();
        FnPtr::<fn(*mut [u32; 256])>::new(|__return: *mut [u32; 256]| unsafe {
            let mut a: [u32; 256] = std::array::from_fn::<_, 256, _>(|_| 0_u32);
            {
                let mut i: u32 = 0_u32;
                'loop_: while ((i) < (256_u32)) {
                    'for_body: {
                        let mut c: u32 = i;
                        {
                            let mut k: i32 = 0;
                            'loop_: while ((k) < (8)) {
                                'for_body: {
                                    c = if (((c) & (1_u32)) != 0) {
                                        ((3988292384_u32) ^ ((c) >> (1)))
                                    } else {
                                        ((c) >> (1))
                                    };
                                }
                                k.prefix_inc();
                            }
                        }
                        a[(i as usize)] = c;
                    }
                    i.prefix_inc();
                }
            }
            for __i in 0..256 {
                Constructor::construct(
                    &raw mut (*(__return))[__i],
                    ((&raw mut (a)[__i]).bind_rvalue(),),
                );
            }
            return;
        })
        .call(&raw mut __v);
        __v
    }
});
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut src: Stream = {
        temporary!(__tmp_40: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes( string_bytes(&std::mem::replace((&mut ( * (temporary!(__tmp_40 = std::slice::from_raw_parts((c"\n  push 5\n  store 0        ; n\n  push 1\n  store 1\nloop: \n  load 0\n  jz done\n  load 1\n  load 0\n  mul\n  store 1\n  load 0\n  push 0x1\n  sub\n  store 0\n  jmp loop\ndone:\n  load 1\n  print\n  call f\n  halt\nf:\n  push 7\n  print\n  ret\n" .as_ptr() ), (0..).take_while(|&i| *(c"\n  push 5\n  store 0        ; n\n  push 1\n  store 1\nloop: \n  load 0\n  jz done\n  load 1\n  load 0\n  mul\n  store 1\n  load 0\n  push 0x1\n  sub\n  store 0\n  jmp loop\ndone:\n  load 1\n  print\n  call f\n  halt\nf:\n  push 7\n  print\n  ret\n" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ) ) ) ), vec![0])), (Stream::IN ) | Stream::IN, )
    };
    let _dtor_src = DestroyGuard::new(&raw mut src);
    object!(p, (CxxVector<Insn>), |p| assemble_47(
        p,
        LvalueRef::bind(&mut src),
    ));
    let mut out: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_out = DestroyGuard::new(&raw mut out);
    object!(vm, Vm::constructor_1(LvalueRef::bind(&mut out)));
    Vm::exec(LvalueRef::bind(&raw mut vm), LvalueRef::bind(&p));
    {
        temporary!(__tmp_43: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match (((({
            let _os: *mut Stream = &mut (*(({
                let _os: *mut Stream = &mut (*match (({
                    {
                        (*libcc2rs::cout_unsafe()).put((((p).size()) as u64));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_42,) => {
                        (*__tmp_42).put_str(&string_bytes(
                            (&(*temporary!(__tmp_43 = bytes_to_string((out).contents().to_vec())))),
                        ));
                        &mut (*__tmp_42)
                    }
                });
                let _o: Op = (*(p).element((0_usize))).op;
                operator_shl_42(LvalueRef::bind(_os), _o)
            })
            .as_ptr() as *mut Stream));
            let _o: Op = (*(p).back()).op;
            operator_shl_42(LvalueRef::bind(_os), _o)
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_41,) => {
                (*__tmp_41).put(('\n' as libc::c_char));
            }
        }
    };
    match ::libcc2rs::catch::<()>(&["7VmError"], || unsafe {
        {
            temporary!(__tmp_44: CxxVector<Insn> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_44,
                    Constructor::construct(
                        (&raw mut __tmp_44),
                        ((&mut (CxxInitializerList::new(
                            (&mut ([Insn { op: Op_Add, arg: 0 },]) as *const Insn),
                            1
                        )))
                            .bind_parameter_object(),)
                    )
                );
                Vm::exec(LvalueRef::bind(&raw mut vm), LvalueRef::bind(&mut __tmp_44))
            })
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut VmError>("7VmError") {
                let e: *const VmError = __thrown;
                {
                    match (({
                        {
                            let mut __tmp_46 = {
                                std_runtime_error::what_virtual(LvalueRef::bind(
                                    &raw const (*e).__base,
                                ))
                            };
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr((__tmp_46) as *const libc::c_char)
                                    .to_bytes(),
                            );
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_45,) => {
                            (*__tmp_45).put((VmError::pc(LvalueRef::bind(&raw const (*e))) as u64));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        let mut bad: Stream = {
            temporary!(__tmp_47: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Stream::from_bytes(
                string_bytes(&std::mem::replace(
                    (&mut (*(temporary!(
                        __tmp_47 = std::slice::from_raw_parts(
                            (c"push 1\nfoo".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"push 1\nfoo".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    )))),
                    vec![0],
                )),
                (Stream::IN) | Stream::IN,
            )
        };
        let _dtor_bad = DestroyGuard::new(&raw mut bad);
        {
            temporary!(__tmp_48: CxxVector<Insn> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_48,
                    assemble_47(&raw mut __tmp_48, LvalueRef::bind(&mut bad),)
                );
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let e: *const std_exception = __thrown;
                {
                    {
                        let mut __tmp_49 =
                            { std_exception::what_virtual(LvalueRef::bind(&raw const (*e))) };
                        (*libcc2rs::cout_unsafe()).put_str(
                            ::std::ffi::CStr::from_ptr((__tmp_49) as *const libc::c_char)
                                .to_bytes(),
                        );
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(r, Registry::constructor_1());
    Registry::reg_1_class_std_basic_string_char__class__lambda_at_program_virtual_machine_cpp_233_24_ ( LvalueRef::bind(&raw mut ( * ((Registry::reg_1_int_class__lambda_at_program_virtual_machine_cpp_231_14_ ( LvalueRef::bind(&raw mut r ) , FnPtr::<fn(*mut Vec<libc::c_char> ,i32 ,)>::new ( | __return: *mut Vec<libc::c_char> , mut i : i32 , | { unsafe { __return .write ( { temporary!(__tmp_50: Vec<libc::c_char> = ZeroInitialization::zero_init());{let mut __s = ::std::slice::from_raw_parts((c"int " .as_ptr() ), libc::strlen((c"int " .as_ptr() ))).to_vec(); __s.extend_from_slice((&(*temporary!(__tmp_50 = (i ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() ) ) )); __s} } ) ;
return ;
;
} } ) , ) ).as_ptr() as *mut Registry ) ) ) , FnPtr::<fn(*mut Vec<libc::c_char> ,LvalueRef<Const<Vec<libc::c_char> >>,)>::new ( | __return: *mut Vec<libc::c_char> , s: LvalueRef<Const<Vec<libc::c_char> >>, | { unsafe { let s = (s.as_ptr() as *const Vec<libc::c_char> ); __return .write ( {let mut __s = ({let mut __s = vec![(( '\"' as libc::c_char ) )]; __s.extend_from_slice((&( * s ) )); __s} ); __s.append_chars(&[(( '\"' as libc::c_char ) )]); __s} ) ;
return ;
;
} } ) , ) ;
    {
        temporary!(__tmp_54: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_53: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_56: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_55: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_58: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_57: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*temporary!(
                        __tmp_53,
                        ({
                            temporary!(__tmp_54 = 4);
                            Registry::show_2_int(
                                LvalueRef::bind(&raw const r),
                                &raw mut __tmp_53,
                                LvalueRef::bind(&mut __tmp_54),
                            )
                        })
                    ))),
                ));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_52,) => {
                    (*__tmp_52).put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_55,
                            ({
                                temporary!(
                                    __tmp_56 = std::slice::from_raw_parts(
                                        (c"s".as_ptr()),
                                        (0..).take_while(|&i| *(c"s".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec()
                                );
                                Registry::show_2_class_std_basic_string_char_(
                                    LvalueRef::bind(&raw const r),
                                    &raw mut __tmp_55,
                                    LvalueRef::bind(&mut __tmp_56),
                                )
                            })
                        ))),
                    ));
                    &raw mut (*__tmp_52)
                }
            } as *mut Stream),)
            {
                (__tmp_51,) => {
                    (*__tmp_51).put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_57,
                            ({
                                temporary!(__tmp_58 = 2_f64);
                                Registry::show_2_double(
                                    LvalueRef::bind(&raw const r),
                                    &raw mut __tmp_57,
                                    LvalueRef::bind(&mut __tmp_58),
                                )
                            })
                        ))),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        temporary!(__tmp_64: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_65: std_bitset_8_ = ZeroInitialization::zero_init());
        match (((({
            let _os: *mut Stream = &mut (*match (({
                match ((match ((match (({
                    (*libcc2rs::cout_unsafe()).with_flags(Stream::HEX, Stream::BASEFIELD);
                    &raw mut (*libcc2rs::cout_unsafe())
                } as *mut Stream),)
                {
                    (__tmp_63,) => {
                        (*__tmp_63).put((SetWidth((8))));
                        &raw mut (*__tmp_63)
                    }
                } as *mut Stream),)
                {
                    (__tmp_62,) => {
                        (*__tmp_62).put((SetFill(('0' as libc::c_char) as i8)));
                        &raw mut (*__tmp_62)
                    }
                } as *mut Stream),)
                {
                    (__tmp_61,) => {
                        (*__tmp_61).put(
                            ({
                                temporary!(
                                    __tmp_64 = std::slice::from_raw_parts(
                                        (c"123456789".as_ptr()),
                                        (0..)
                                            .take_while(|&i| *(c"123456789".as_ptr()).add(i) != 0)
                                            .count()
                                            + 1
                                    )
                                    .to_vec()
                                );
                                crc_52(LvalueRef::bind(&mut __tmp_64))
                            }),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).with_flags(Stream::DEC, Stream::BASEFIELD);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_60,) => {
                    (*__tmp_60).put((' ' as libc::c_char));
                    &mut (*__tmp_60)
                }
            });
            temporary!(
                __tmp_65,
                std_bitset_8_::constructor_2(&raw mut __tmp_65, 165_u64)
            );
            operator_shl_28(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_65))
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_59,) => {
                (*__tmp_59).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
pub unsafe fn array_at_45(self_: LvalueRef<[i64; 8]>, mut n: usize) -> LvalueRef<i64> {
    let self_ = (self_.as_ptr() as *mut [i64; 8]);
    if ((n) >= (8_u64 as usize)) {
        throwing___throw_out_of_range_41(c"array::at".as_ptr());
    }
    return LvalueRef::bind(&mut (&mut (*self_))[(n)]);
}
pub unsafe fn type_info_of_30(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        throwing___throw_bad_typeid_56();
    }
    {
        let mut node: *mut Node_54 = (*libcc2rs::LazyStatic::get(&raw mut first_55));
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ((libc::strcmp(
                    (std_type_info::name(LvalueRef::bind(&raw const (*node).info))),
                    (name),
                )) == (0))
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
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_55)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_55))).info);
}
pub unsafe fn throwing___throw_invalid_argument_57(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_invalid_argument =
                Box::leak(Box::new(<std_invalid_argument>::zero_init()));
            std_invalid_argument::constructor_2(__p, what);
            __p
        },
        "std::invalid_argument",
        [
            ("St16invalid_argument", |__p| Box::new(__p)),
            ("St11logic_error", |__p| {
                Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
            }),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn throwing___throw_out_of_range_41(mut what: *const libc::c_char) {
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
                Box::new((base_ptr!(__p, __base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn throwing___throw_bad_function_call_29() {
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
                Box::new((base_ptr!(__p, __base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn stoi_50(
    string: LvalueRef<Const<Vec<libc::c_char>>>,
    mut end: *mut usize,
    mut base: i32,
) -> i32 {
    let string = (string.as_ptr() as *const Vec<libc::c_char>);
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: i64 = libc::strtol((begin), (&mut after as *mut *mut libc::c_char), (base));
    if (((after).cast_const()) == (begin)) {
        throwing___throw_invalid_argument_57(c"stoi".as_ptr());
    }
    if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE))
        || ((value) != ((value as i32) as i64))
    {
        throwing___throw_out_of_range_41(c"stoi".as_ptr());
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = ((((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize);
    }
    return (value as i32);
}
pub unsafe fn check_position_58(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut name: *const libc::c_char,
) {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    if ((pos) > ((*self_).len() - 1)) {
        {
            temporary!(__tmp_67: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_68: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_66: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_41(
                (*temporary!(
                    __tmp_66 = ({
                        let mut __tmp2 = ({
                            let mut __s = ({
                                let mut __tmp2 = ({
                                    let mut __s = ({
                                        let mut __tmp2 = ({
                                            let mut __tmp2 = (std::slice::from_raw_parts(
                                                (c"basic_string::".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| {
                                                        *(c"basic_string::".as_ptr()).add(i) != 0
                                                    })
                                                    .count()
                                                    + 1,
                                            )
                                            .to_vec());
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                (name),
                                                (0..).position(|i| *(name).add(i) == 0).unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        });
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            (c": __pos (which is ".as_ptr()),
                                            (0..)
                                                .position(|i| {
                                                    *(c": __pos (which is ".as_ptr()).add(i) == 0
                                                })
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    });
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_67 = (pos as u64)
                                                .format_into(&mut std::fmt::NumBuffer::new())
                                                .bytes()
                                                .map(|__b| __b as libc::c_char)
                                                .chain([0])
                                                .collect::<Vec<_>>()
                                        ))
                                        .chars(),
                                    );
                                    __s
                                });
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    (c") > this->size() (which is ".as_ptr()),
                                    (0..)
                                        .position(|i| {
                                            *(c") > this->size() (which is ".as_ptr()).add(i) == 0
                                        })
                                        .unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            });
                            __s.append_chars(
                                (*temporary!(
                                    __tmp_68 = (((*self_).len() - 1) as u64)
                                        .format_into(&mut std::fmt::NumBuffer::new())
                                        .bytes()
                                        .map(|__b| __b as libc::c_char)
                                        .chain([0])
                                        .collect::<Vec<_>>()
                                ))
                                .chars(),
                            );
                            __s
                        });
                        __tmp2.pop();
                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                            (c")".as_ptr()),
                            (0..).position(|i| *(c")".as_ptr()).add(i) == 0).unwrap(),
                        ));
                        __tmp2.push(0);
                        __tmp2
                    })
                ))
                .as_ptr(),
            )
        };
    }
}
pub unsafe fn throwing_basic_string_substr_49(
    __return: *mut Vec<libc::c_char>,
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
) {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    check_position_58(LvalueRef::bind(self_), pos, c"substr".as_ptr());
    __return.write({
        let __range = (pos)..::std::cmp::min((pos).saturating_add((n)), (*self_).len() - 1);
        let mut __tmp1 = (&(*self_))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    });
    return;
}
pub unsafe fn throwing_basic_string_erase_48(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut n: usize,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = (self_.as_ptr() as *mut Vec<libc::c_char>);
    check_position_58(LvalueRef::bind(self_), pos, c"erase".as_ptr());
    return LvalueRef::bind({
        (*self_).replace_chars((pos), (n), &[]);
        &raw mut (*self_)
    });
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
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(u64, Vec<libc::c_char>)>,
        (RvalueRef<u64>, LvalueRef<Vec<libc::c_char>>),
        OrphanRuleMarker,
    > for (u64, Vec<libc::c_char>)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(u64, Vec<libc::c_char>)>>,
        p: *mut (u64, Vec<libc::c_char>),
        __args: (RvalueRef<u64>, LvalueRef<Vec<libc::c_char>>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(u64, Vec<libc::c_char>)>);
        let args_2 = (args_2.as_ptr() as *mut u64);
        let args_3 = (args_3.as_ptr() as *mut Vec<libc::c_char>);
        &({
            let __p: *mut (u64, Vec<libc::c_char>) = (p as *mut ::libc::c_void).cast();
            (__p).write(((*args_2), ((*args_3).clone())));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, Op) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, Op) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Op) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, i32) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type IndirectionResult = LvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_type_index {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::constructor_3(__return, LvalueRef::bind(args )) ;
} }
impl Constructor<(RvalueRef<Const<Self>>,)> for std_type_index {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::constructor_4(__return, RvalueRef::bind(args )) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_type_index {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Insn {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Insn {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl CopyAssignable for std_bitset_8__reference {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_bitset_8__reference::copy_assign is never defined")
    }
}
impl CopyAssignable for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::copy_assign is never defined") } }
impl MoveAssignable for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut kWords_27);
    libcc2rs::LazyStatic::get(&raw mut table__44);
}
