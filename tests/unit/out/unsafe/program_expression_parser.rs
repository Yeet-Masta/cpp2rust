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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *mut (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<(Vec<libc::c_char>, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ; type Pointer = *mut (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ; type Reference = LvalueRef<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ; type Pointer = *const (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, f64) ; type Pointer = *mut (Vec<libc::c_char>, f64) ; type Reference = LvalueRef<(Vec<libc::c_char>, f64) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, f64) ; type Pointer = *const (Vec<libc::c_char>, f64) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, f64) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__ {
    __empty: u8,
}
impl std_less_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_basic_string_char__);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return (*a).compare_chars((*b).chars()).is_lt();
    }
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
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_type_info);
        let other = (other.as_ptr() as *const std_type_info);
        return ((std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0));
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
pub struct std_function_double__const_std_vector_double__std_allocator_double___ref__ { callable_ : *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ , }
impl std_function_double__const_std_vector_double__std_allocator_double___ref__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<
            Const<std_function_double__const_std_vector_double__std_allocator_double___ref__>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std_function_double__const_std_vector_double__std_allocator_double___ref__);
        (&raw mut (*this).callable_).write(std::ptr::null_mut());
        if !(((*other).callable_).is_null()) {
            ( * this ) . callable_ = std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::clone_virtual ( LvalueRef::bind(&raw const ( * ( ( * other ) . callable_ ) .cast_const() ) ) , ) ;
        }
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        >,
    ) {
        let other = (other.as_ptr()
            as *mut std_function_double__const_std_vector_double__std_allocator_double___ref__);
        (&raw mut (*this).callable_).write((*other).callable_);
        (*other).callable_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        args: LvalueRef<Const<CxxVector<f64>>>,
    ) -> f64 {
        let this = (this.as_ptr()
            as *const std_function_double__const_std_vector_double__std_allocator_double___ref__);
        let args = (args.as_ptr() as *const CxxVector<f64>);
        if ((*this).callable_).is_null() {
            throwing___throw_bad_function_call_0();
        }
        return std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::call_virtual ( LvalueRef::bind(&raw mut ( * ( * this ) . callable_ ) ) , LvalueRef ::bind ( args ) , ) ;
    }
    pub unsafe fn operator_assign_10_class__lambda_at_program_expression_parser_cpp_214_18__0(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<Generic>>,
    ) -> LvalueRef<std_function_double__const_std_vector_double__std_allocator_double___ref__> {
        let this = (this.as_ptr()
            as *mut std_function_double__const_std_vector_double__std_allocator_double___ref__);
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let mut callable : *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ = std_function_double__const_std_vector_double__std_allocator_double___ref__::make_17_class__lambda_at_program_expression_parser_cpp_214_18_ ( RvalueRef ::bind ( f ) , ) ;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ );
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        (*this).callable_ = callable;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_10_class__lambda_at_program_expression_parser_cpp_220_19__0(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<Generic>>,
    ) -> LvalueRef<std_function_double__const_std_vector_double__std_allocator_double___ref__> {
        let this = (this.as_ptr()
            as *mut std_function_double__const_std_vector_double__std_allocator_double___ref__);
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        let mut callable : *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ = std_function_double__const_std_vector_double__std_allocator_double___ref__::make_17_class__lambda_at_program_expression_parser_cpp_220_19_ ( RvalueRef ::bind ( f ) , ) ;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ );
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        (*this).callable_ = callable;
        return LvalueRef::bind(&mut (*this));
    }    unsafe fn make_17_class__lambda_at_program_expression_parser_cpp_214_18_ ( f: RvalueRef<FnPtr<Generic> >, ) -> *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_{
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        {}
        return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ >::zero_init())); std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::constructor_2(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ) ;
    }    unsafe fn make_17_class__lambda_at_program_expression_parser_cpp_220_19_ ( f: RvalueRef<FnPtr<Generic> >, ) -> *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_{
        let f = (f.as_ptr() as *mut FnPtr<Generic>);
        {}
        return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ >::zero_init())); std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::constructor_2(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ) ;
    }
}
impl Destructible for std_function_double__const_std_vector_double__std_allocator_double___ref__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_function_double__const_std_vector_double__std_allocator_double___ref__);
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = (__p as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ );
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl Default for std_function_double__const_std_vector_double__std_allocator_double___ref__ {
    fn default() -> Self {
        unsafe {
            std_function_double__const_std_vector_double__std_allocator_double___ref__ {
                callable_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ { pub __vptr: VPtr<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable>, }
pub struct std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable { pub __type: TypeInfo, pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ , ::std::any::TypeId) -> *mut (), pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ), pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ), pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>, LvalueRef<Const<CxxVector<f64> >>)  -> f64 , pub clone: unsafe fn(LvalueRef<Const<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>>, )  -> *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ , pub type_: unsafe fn(LvalueRef<Const<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>>, )  -> LvalueRef<Const<std_type_info >>, }
impl std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable = std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>(c"St24__cpp2rust_callable_baseIdJRKSt6vectorIdSaIdEEEE"),__cast: |__this, __type| unsafe { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),call: |__this, __a0,| pure_virtual_call(),clone: |__this, | pure_virtual_call(),type_: |__this, | pure_virtual_call(),};
    pub unsafe fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>,
        __a0: LvalueRef<Const<CxxVector<f64>>>,
    ) -> f64 {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ )).__vptr.get().call;
        __f(this, __a0)
    }    pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>>, )  -> *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_{
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ )).__vptr.get().clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ )).__vptr.get().type_;
        __f(this)
    }
}
impl Polymorphic
    for std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_
{
    unsafe fn dynamic_cast<__D: 'static>(
        __p: *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_,
    ) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ );
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ {
    unsafe fn delete_virtual(
        __p: *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_,
    ) {
        let __p = (__p as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ );
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>,
    ) {
        let __p = (this.as_ptr() as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ );
        let __p = (__p as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ );
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ >>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ );
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0));
    }
}
impl Destructible
    for std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ );
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0));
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
pub struct std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_
{
    pub __base:
        std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_,
    f_: FnPtr<Generic>,
}
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ { const __VTABLE_0: std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable = std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>(c"St19__cpp2rust_callableIZN4lang4EvalC1ERSt3mapINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEdSt4lessIS8_ESaISt4pairIKS8_dEEEEUlRT_E_dJRKSt6vectorIdSaIdEEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ), std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ )), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ), std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base) as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ), std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base) as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ )), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>, __a0: LvalueRef<Const<CxxVector<f64> >>,)  -> f64 { std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ), __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ )), __a0,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>>, )  -> *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ { std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ), __base) as *const std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ )), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ), __base) as *const std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ )), ) } }
impl Upcast<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_> for std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ { unsafe fn upcast(__p: *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ) -> *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ) } }
impl Downcast<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_> for std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ { unsafe fn downcast(__p: *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ) -> *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_  { (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<Generic> >>, ) { let f = (f.as_ptr() as *const FnPtr<Generic> ); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<Generic> >, ) { let f = (f.as_ptr() as *mut FnPtr<Generic> ); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<CxxVector<f64> >>, ) -> f64 { let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ); let args = (args.as_ptr() as *const CxxVector<f64> ); { return ( * this ) . f_ .spec::<fn(LvalueRef<Const<CxxVector<f64> >>,) -> f64 >(0) .call ( LvalueRef ::bind ( args ) , ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ); return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ >::zero_init())); std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ) ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ); return LvalueRef ::bind ( ((type_info_of_1 ( c"ZN4lang4EvalC1ERSt3mapINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEdSt4lessIS7_ESaISt4pairIKS7_dEEEEUlRT_E_" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_ ); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_214_18___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_
{
    pub __base:
        std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_,
    f_: FnPtr<Generic>,
}
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ { const __VTABLE_0: std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable = std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>(c"St19__cpp2rust_callableIZN4lang4EvalC1ERSt3mapINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEdSt4lessIS8_ESaISt4pairIKS8_dEEEEUlRT_E0_dJRKSt6vectorIdSaIdEEEE"),__cast: |__this, __type| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ); if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_>() { return (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ).cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p = (derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,| unsafe { std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::call(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ), std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ )), __a0,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::clone(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ), std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base) as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ )), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::type_(LvalueRef::bind((derived_ptr!((__this.as_ptr() as *const std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ), std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base) as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ )), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>, __a0: LvalueRef<Const<CxxVector<f64> >>,)  -> f64 { std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::call_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ), __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ )), __a0,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>>, )  -> *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ { std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::clone_virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ), __base) as *const std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ )), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::type__virtual(LvalueRef::bind((base_ptr!((this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ), __base) as *const std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ )), ) } }
impl Upcast<std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_> for std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ { unsafe fn upcast(__p: *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ) -> *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ) } }
impl Downcast<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_> for std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ { unsafe fn downcast(__p: *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ) -> *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_  { (derived_ptr!(__p, std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_, __base) as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ { unsafe fn dynamic_cast<__D: 'static>(__p: *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ) -> *mut __D { if __p.is_null() { return ::std::ptr::null_mut(); } let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ); let __f = (*__p).__vptr.get().__cast; __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D } }
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ) { let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ); let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_>) { let __p = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ); let __p = (base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ); let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<Generic> >>, ) { let f = (f.as_ptr() as *const FnPtr<Generic> ); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<Generic> >, ) { let f = (f.as_ptr() as *mut FnPtr<Generic> ); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<CxxVector<f64> >>, ) -> f64 { let this = (this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ); let args = (args.as_ptr() as *const CxxVector<f64> ); { return ( * this ) . f_ .spec::<fn(LvalueRef<Const<CxxVector<f64> >>,) -> f64 >(0) .call ( LvalueRef ::bind ( args ) , ) ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ { let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ); return (base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ >::zero_init())); std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_ ) ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ); return LvalueRef ::bind ( ((type_info_of_1 ( c"ZN4lang4EvalC1ERSt3mapINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEdSt4lessIS7_ESaISt4pairIKS7_dEEEEUlRT_E0_" .as_ptr() , ) ).as_ptr() as *const std_type_info ) ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_ ); std___cpp2rust_callable_base_double__const_std_vector_double__std_allocator_double___ref_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_expression_parser_cpp_220_19___double__const_std_vector_double__std_allocator_double___ref_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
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
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *mut Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____::constructor_2_1(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr() as *const Vec<libc::c_char>);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__::constructor_2_1(__p, ( * args_1 ) , LvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, f64)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    let args = (args.as_ptr() as *const (Vec<libc::c_char>, f64));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    args: RvalueRef<(Vec<libc::c_char>, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
    args: RvalueRef<(Vec<libc::c_char>, f64)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    let args = (args.as_ptr() as *mut (Vec<libc::c_char>, f64));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)> >>, args: LvalueRef<Const<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
    let args = (args.as_ptr()
        as *const (
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        ));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)> >>, args: RvalueRef<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
    let args = (args.as_ptr()
        as *mut (
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        ));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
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
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_function_double__const_std_vector_double__std_allocator_double___ref__,
            )>,
        >,
    >,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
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
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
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
    __return: *mut CxxAllocator<(Vec<libc::c_char>, f64)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_15(
    __return: *mut CxxAllocator<(
        Vec<libc::c_char>,
        std_function_double__const_std_vector_double__std_allocator_double___ref__,
    )>,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_function_double__const_std_vector_double__std_allocator_double___ref__,
            )>,
        >,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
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
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_18(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_function_double__const_std_vector_double__std_allocator_double___ref__,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_function_double__const_std_vector_double__std_allocator_double___ref__,
            )>,
        >,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
    let b = (b.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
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
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    let b = (b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_21(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_function_double__const_std_vector_double__std_allocator_double___ref__,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_function_double__const_std_vector_double__std_allocator_double___ref__,
            )>,
        >,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
    let b = (b.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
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
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, f64)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, f64)>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, f64)>);
    let other = (other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, f64)>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<
        CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *mut CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
    let other = (other.as_ptr()
        as *mut CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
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
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, f64)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, f64)>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, f64)>);
    let other = (other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, f64)>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<
        CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<(
                Vec<libc::c_char>,
                std_function_double__const_std_vector_double__std_allocator_double___ref__,
            )>,
        >,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *mut CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
    let other = (other.as_ptr()
        as *const CxxAllocator<(
            Vec<libc::c_char>,
            std_function_double__const_std_vector_double__std_allocator_double___ref__,
        )>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref___
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref___ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value = (value.as_ptr() as *const (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___double_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___double_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, f64)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = (value.as_ptr() as *const (Vec<libc::c_char>, f64));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ = ( * this ) . __node_ ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = ( * this ) . __node_ ; __cpp2rust_delete_10 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____  = ( * this ) . __node_ ; __cpp2rust_delete_11 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, f64)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, f64)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, f64)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__  = ( * this ) . __node_ ; __cpp2rust_delete_12 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double____std_pair_const_std_basic_string_char___double___std_allocator_std_pair_const_std_basic_string_char___double___ >::default() , } } } }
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
pub struct std_domain_error {
    pub __base: std_logic_error,
}
impl std_domain_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_domain_error>(c"St12domain_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, std_domain_error, __base.__base) as *mut std_domain_error);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_domain_error>() {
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
                (derived_ptr!(__this, std_domain_error, __base.__base) as *mut std_domain_error);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, std_domain_error, __base.__base) as *mut std_domain_error);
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
impl Upcast<std_logic_error> for std_domain_error {
    unsafe fn upcast(__p: *mut std_domain_error) -> *mut std_logic_error {
        (base_ptr!(__p, __base) as *mut std_logic_error)
    }
}
impl Downcast<std_domain_error> for std_logic_error {
    unsafe fn downcast(__p: *mut std_logic_error) -> *mut std_domain_error {
        (derived_ptr!(__p, std_domain_error, __base) as *mut std_domain_error)
    }
}
impl Upcast<std_exception> for std_domain_error {
    unsafe fn upcast(__p: *mut std_domain_error) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<std_domain_error> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut std_domain_error {
        (derived_ptr!(__p, std_domain_error, __base.__base) as *mut std_domain_error)
    }
}
impl Polymorphic for std_domain_error {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut std_domain_error) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl std_domain_error {
    unsafe fn delete_virtual(__p: *mut std_domain_error) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_domain_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_domain_error>) {
        let __p = (this.as_ptr() as *mut std_domain_error);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_domain_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = (what.as_ptr() as *const Vec<libc::c_char>);
        std_logic_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_logic_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_domain_error>>) {
        let _a0 = (_a0.as_ptr() as *const std_domain_error);
        std_logic_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_domain_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_domain_error>) {
        let _a0 = (_a0.as_ptr() as *mut std_domain_error);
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_domain_error::__VTABLE_0));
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
    ) {
        let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i32)>) {
        let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, i32),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) >>, ) { let args = (args.as_ptr() as *const (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) >, ) { let args = (args.as_ptr() as *mut (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<libc::c_char> >, ) { let key = (key.as_ptr() as *mut Vec<libc::c_char> ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace((&mut ( * key ) ), vec![0]) ) ;
(&raw mut (*&raw mut (*this).value).1).write(<std_function_double__const_std_vector_double__std_allocator_double___ref__ >::default() ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (
        Vec<libc::c_char>,
        std_function_double__const_std_vector_double__std_allocator_double___ref__,
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ ) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ { pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& ( * _a0 ) . value ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, f64)>>,
    ) {
        let args = (args.as_ptr() as *const (Vec<libc::c_char>, f64));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, f64)>) {
        let args = (args.as_ptr() as *mut (Vec<libc::c_char>, f64));
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct((&raw mut (*this).value), ((args).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let key = (key.as_ptr() as *const Vec<libc::c_char>);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key).clone());
            (&raw mut (*&raw mut (*this).value).1).write(0_f64);
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, f64),
}
impl Upcast<std___cpp2rust_tree_link>
    for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__,
    ) -> *mut std___cpp2rust_tree_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link)
    }
}
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>
    for std___cpp2rust_tree_link
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tree_link,
    ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__,
            __base
        ) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__)
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__);
        (&raw mut (*this).__base).write((*_a0).__base);
        Constructor::construct(
            (&raw mut (*this).value),
            ((&mut (*_a0).value).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
pub unsafe fn __cpp2rust_tree_next_28(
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
pub unsafe fn __cpp2rust_tree_previous_29(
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
pub unsafe fn __cpp2rust_tree_replace_30(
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
pub unsafe fn __cpp2rust_tree_rotate_left_31(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_30(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_32(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_30(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_33(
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
                __cpp2rust_tree_rotate_left_31(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_32(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_32(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_31(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        (*this).__link_ = __cpp2rust_tree_next_28((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_28((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *mut (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<(Vec<libc::c_char>, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
        >,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const (Vec<libc::c_char>, i32) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__))
            .value as *mut (Vec<libc::c_char>, i32))
            .cast_const();
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *const (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ ) ) . value as *mut (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_28 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_28 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ; type Pointer = *mut (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ; type Reference = LvalueRef<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ; type Pointer = *const (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, f64)> {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ );
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__,
                __base
            )
                as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__))
                .value,
        );
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (Vec<libc::c_char>, f64) {
        let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ );
        return (&mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__))
            .value as *mut (Vec<libc::c_char>, f64));
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_,
    > {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ );
        (*this).__link_ = __cpp2rust_tree_next_28((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ );
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ = ( * this ) ;
        (*this).__link_ = __cpp2rust_tree_next_28((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, f64);
    type Pointer = *mut (Vec<libc::c_char>, f64);
    type Reference = LvalueRef<(Vec<libc::c_char>, f64)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<
                std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_,
            >,
        >,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ );
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, f64);
    type Pointer = *const (Vec<libc::c_char>, f64);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, f64)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_34(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_35(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>,
    >,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_36(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_37(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_>,
    >,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ );
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_38(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_);
    let b = (b.as_ptr()
        as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_39(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ );
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, i32)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (Vec<libc::c_char>, i32)  = (( * values ) ).begin() ; let _last: *const (Vec<libc::c_char>, i32)  = (( * values ) ).end() ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_42_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_13 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_55 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__find_81_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); __cpp2rust_delete_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_38 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_29 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_33 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, i32) , mut last : *const (Vec<libc::c_char>, i32) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_3 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, i32) ); return __cpp2rust_new_node_2 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i32) ); return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_25 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_22 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(
        Vec<libc::c_char>,
        std_function_double__const_std_vector_double__std_allocator_double___ref__,
    )>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_15 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__find_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); __cpp2rust_delete_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_  = & position ; temporary!(__tmp_4 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_4 ) , ) } ) } { 'for_body: { { temporary!(__tmp_5: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_5 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__new_75_struct_std_pair_const_class_std_basic_string_char___class_std_function_double__const_class_std_vector_double__ref____ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_29 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_33 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); { return { temporary!(__tmp_6: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_6, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_6 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_double__const_class_std_vector_double__ref_____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut Vec<libc::c_char> ); return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_double__const_class_std_vector_double__ref_____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ); return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___class_std_function_double__const_class_std_vector_double__ref____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ); return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<(Vec<libc::c_char>, f64)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ { pub unsafe fn constructor_7(this: *mut Self, values: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, f64)> >, ) { let values = (values.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, f64)> ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__reset ( LvalueRef::bind(this ) , ) ;
( { let _first: *const (Vec<libc::c_char>, f64)  = (( * values ) ).begin() ; let _last: *const (Vec<libc::c_char>, f64)  = (( * values ) ).end() ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::insert_42_const_struct_std_pair_const_class_std_basic_string_char___double__ptr_0 ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_14 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_54 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__find_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); __cpp2rust_delete_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, f64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, f64)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_  = & position ; temporary!(__tmp_7 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_37 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_7 ) , ) } ) } { 'for_body: { { temporary!(__tmp_8: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_8 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___double_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, f64) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___double_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_29 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___double_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_33 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___double_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char___double_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); { return { temporary!(__tmp_9: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_9, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_9 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___double__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_42_const_struct_std_pair_const_class_std_basic_string_char___double__ptr_0 ( this: LvalueRef<Self> , mut first : *const (Vec<libc::c_char>, f64) , mut last : *const (Vec<libc::c_char>, f64) , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); 'loop_: while ( ( first ) != ( last ) ) { { temporary!(__tmp_10: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_10 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___double__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * first ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
first .prefix_inc() ;
} } unsafe fn __new_75_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *const Vec<libc::c_char> ); return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___double__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, f64) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let args = (args.as_ptr() as *const (Vec<libc::c_char>, f64) ); return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char___double_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, f64) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let args = (args.as_ptr() as *mut (Vec<libc::c_char>, f64) ); return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if ( ( ( bound ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, f64)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, f64)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_26 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(Vec<libc::c_char>, f64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, f64)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, f64)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, f64)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_23 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___int__value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_> for std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ) } }
impl Downcast<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_ ) -> *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___  { (derived_ptr!(__p, std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___, __base) as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ) } }
impl std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)> >, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)> ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___double__value_compare {
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___double__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_> for std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ) } }
impl Downcast<std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_ ) -> *mut std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___  { (derived_ptr!(__p, std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___, __base) as *mut std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ ) } }
impl std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ { pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<f64 > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return LvalueRef ::bind ( { temporary!(__tmp_11: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_11, std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___::try_emplace_8 ( LvalueRef::bind(this ) , &raw mut __tmp_11 , LvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_11(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, f64)> >, ) { let __a0 = (__a0.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, f64)> ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::constructor_7(&raw mut (*this).__base, ParameterObject::bind(__a0) ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_8 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_, bool) , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___::__try_emplace_12_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , __return , LvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_, bool) , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_12: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___double__  = ( { temporary!(__tmp_12 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__new_75_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_12 ) , LvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___std_function_double__const_std_vector_double__ref____value_compare
{
    compare_: std_less_std_basic_string_char__,
}
impl std_map_std_basic_string_char___std_function_double__const_std_vector_double__ref____value_compare { }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_> for std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ) -> *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ) } }
impl Downcast<std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____> for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_ ) -> *mut std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____  { (derived_ptr!(__p, std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____, __base) as *mut std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ) } }
impl std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<std_function_double__const_std_vector_double__std_allocator_double___ref__ > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); return LvalueRef ::bind ( { temporary!(__tmp_13: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_13, std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_13 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::__try_emplace_12_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ ); let key = (key.as_ptr() as *mut Vec<libc::c_char> ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_14: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____  = ( { temporary!(__tmp_14 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_14 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_lang_Expr_ {
    __empty: u8,
}
impl std_default_delete_lang_Expr_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut lang_Expr) {
        let this = (this.as_ptr() as *const std_default_delete_lang_Expr_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<lang_Expr>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (__p as *mut lang_Expr);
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
pub struct std_default_delete_lang_Assign_ {
    __empty: u8,
}
impl std_default_delete_lang_Assign_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut lang_Assign) {
        let this = (this.as_ptr() as *const std_default_delete_lang_Assign_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<lang_Assign>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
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
pub struct std_default_delete_lang_Bin_ {
    __empty: u8,
}
impl std_default_delete_lang_Bin_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut lang_Bin) {
        let this = (this.as_ptr() as *const std_default_delete_lang_Bin_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<lang_Bin>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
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
pub struct std_default_delete_lang_Num_ {
    __empty: u8,
}
impl std_default_delete_lang_Num_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut lang_Num) {
        let this = (this.as_ptr() as *const std_default_delete_lang_Num_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<lang_Num>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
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
pub struct std_default_delete_lang_Var_ {
    __empty: u8,
}
impl std_default_delete_lang_Var_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut lang_Var) {
        let this = (this.as_ptr() as *const std_default_delete_lang_Var_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<lang_Var>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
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
pub struct std_default_delete_lang_Call_ {
    __empty: u8,
}
impl std_default_delete_lang_Call_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut lang_Call) {
        let this = (this.as_ptr() as *const std_default_delete_lang_Call_);
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            ((::std::mem::size_of::<lang_Call>()) > (0_usize)),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut lang_Expr,
        _a1: LvalueRef<std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        mut p: *mut lang_Expr,
        _a1: LvalueRef<std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub unsafe fn constructor_4_3(
        this: *mut Self,
        mut p: *mut lang_Expr,
        _a1: LvalueRef<std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub unsafe fn constructor_4_4(
        this: *mut Self,
        mut p: *mut lang_Expr,
        _a1: LvalueRef<std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
impl std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub unsafe fn constructor_4_5(
        this: *mut Self,
        mut p: *mut lang_Expr,
        _a1: LvalueRef<std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_);
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub pointer_: *mut lang_Expr,
}
impl std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_ {
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut lang_Expr) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_);
        let mut deleter: std_default_delete_lang_Expr_ = <std_default_delete_lang_Expr_>::default();
        std_default_delete_lang_Expr_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut lang_Expr) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_);
        let mut old: *mut lang_Expr = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_struct_lang_Assign_ptr_struct_std_default_delete_struct_lang_Assign__1(
        this: LvalueRef<Self>,
        mut p: *mut lang_Expr,
        _a1: LvalueRef<
            std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_,
        >,
    ) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_);
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_);
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
    pub unsafe fn __assign_8_struct_lang_Bin_ptr_struct_std_default_delete_struct_lang_Bin__1(
        this: LvalueRef<Self>,
        mut p: *mut lang_Expr,
        _a1: LvalueRef<std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_>,
    ) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_);
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_);
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
    pub unsafe fn __assign_8_struct_lang_Expr_ptr_struct_std_default_delete_struct_lang_Expr__1(
        this: LvalueRef<Self>,
        mut p: *mut lang_Expr,
        _a1: LvalueRef<std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_>,
    ) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_);
        let _a1 = (_a1.as_ptr()
            as *mut std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_);
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_ {
    pub pointer_: *mut lang_Assign,
}
impl std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut lang_Assign) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut lang_Assign) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_);
        let mut deleter: std_default_delete_lang_Assign_ =
            <std_default_delete_lang_Assign_>::default();
        std_default_delete_lang_Assign_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_ {
    pub pointer_: *mut lang_Bin,
}
impl std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut lang_Bin) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut lang_Bin) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_);
        let mut deleter: std_default_delete_lang_Bin_ = <std_default_delete_lang_Bin_>::default();
        std_default_delete_lang_Bin_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_ {
    pub pointer_: *mut lang_Num,
}
impl std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut lang_Num) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut lang_Num) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_);
        let mut deleter: std_default_delete_lang_Num_ = <std_default_delete_lang_Num_>::default();
        std_default_delete_lang_Num_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_ {
    pub pointer_: *mut lang_Var,
}
impl std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut lang_Var) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut lang_Var) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_);
        let mut deleter: std_default_delete_lang_Var_ = <std_default_delete_lang_Var_>::default();
        std_default_delete_lang_Var_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_ {
    pub pointer_: *mut lang_Call,
}
impl std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut lang_Call) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut lang_Call) {
        let this = (this.as_ptr()
            as *mut std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_);
        let mut deleter: std_default_delete_lang_Call_ = <std_default_delete_lang_Call_>::default();
        std_default_delete_lang_Call_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    pub unsafe fn constructor_7_1(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__);
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::constructor_4_2(
            &raw mut (*this).data_,
            (base_ptr!(
                std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base.__base
            ) as *mut lang_Expr),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
impl std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    pub unsafe fn constructor_7_2(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_lang_Num__std_default_delete_lang_Num__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_lang_Num__std_default_delete_lang_Num__);
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::constructor_4_3(
            &raw mut (*this).data_,
            (base_ptr!(
                std_unique_ptr_lang_Num__std_default_delete_lang_Num__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base.__base
            ) as *mut lang_Expr),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
impl std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    pub unsafe fn constructor_7_3(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_lang_Var__std_default_delete_lang_Var__>,
    ) {
        let other = (other.as_ptr() as *mut std_unique_ptr_lang_Var__std_default_delete_lang_Var__);
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::constructor_4_4(
            &raw mut (*this).data_,
            (base_ptr!(
                std_unique_ptr_lang_Var__std_default_delete_lang_Var__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base.__base
            ) as *mut lang_Expr),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
impl std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    pub unsafe fn constructor_7_4(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_lang_Call__std_default_delete_lang_Call__>,
    ) {
        let other =
            (other.as_ptr() as *mut std_unique_ptr_lang_Call__std_default_delete_lang_Call__);
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::constructor_4_5(
            &raw mut (*this).data_,
            (base_ptr!(
                std_unique_ptr_lang_Call__std_default_delete_lang_Call__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base.__base
            ) as *mut lang_Expr),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    data_: std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_,
}
impl std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    ) {
        let other =
            (other.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<lang_Expr> {
        let this =
            (this.as_ptr() as *const std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut lang_Expr {
        let this =
            (this.as_ptr() as *const std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut lang_Expr {
        let this =
            (this.as_ptr() as *const std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        return (*this).data_.pointer_;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut lang_Expr {
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        let mut p: *mut lang_Expr = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
    pub unsafe fn operator_assign_11_struct_lang_Assign_struct_std_default_delete_struct_lang_Assign_(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__>,
    ) -> LvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        let other =
            (other.as_ptr() as *mut std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__);
        ({
            let _p: *mut lang_Expr = (base_ptr!(
                std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__::release(
                    LvalueRef::bind(&raw mut (*other)),
                ),
                __base.__base
            ) as *mut lang_Expr);
            let _arg1: *mut std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_  = & mut ( * other ) . data_ ;
            std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__assign_8_struct_lang_Assign_ptr_struct_std_default_delete_struct_lang_Assign__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_11_struct_lang_Bin_struct_std_default_delete_struct_lang_Bin_(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__>,
    ) -> LvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        let other = (other.as_ptr() as *mut std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__);
        ({
            let _p: *mut lang_Expr = (base_ptr!(
                std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__::release(LvalueRef::bind(
                    &raw mut (*other)
                ),),
                __base.__base
            ) as *mut lang_Expr);
            let _arg1: *mut std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_  = & mut ( * other ) . data_ ;
            std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__assign_8_struct_lang_Bin_ptr_struct_std_default_delete_struct_lang_Bin__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut lang_Expr = (*this).data_.pointer_;
                std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    ) -> LvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        let other =
            (other.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        ({
            let _p: *mut lang_Expr =
                std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::release(LvalueRef::bind(
                    &raw mut (*other),
                ));
            let _arg1: *mut std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_  = & mut ( * other ) . data_ ;
            std___unique_ptr_data_lang_Expr_ptr__std_default_delete_lang_Expr___true_::__assign_8_struct_lang_Expr_ptr_struct_std_default_delete_struct_lang_Expr__1 ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , LvalueRef ::bind ( _arg1 ) , )
        });
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut lang_Assign) {
        std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_::constructor_2(&raw mut (*this).data_, p ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__ {
    data_: std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_,
}
impl std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut lang_Assign {
        let this =
            (this.as_ptr() as *mut std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__);
        let mut p: *mut lang_Assign = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this =
            (this.as_ptr() as *mut std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut lang_Assign = (*this).data_.pointer_;
                std___unique_ptr_data_lang_Assign_ptr__std_default_delete_lang_Assign___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut lang_Bin) {
        std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ {
    data_: std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_,
}
impl std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut lang_Bin {
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__);
        let mut p: *mut lang_Bin = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut lang_Bin = (*this).data_.pointer_;
                std___unique_ptr_data_lang_Bin_ptr__std_default_delete_lang_Bin___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_lang_Num__std_default_delete_lang_Num__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut lang_Num) {
        std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_lang_Num__std_default_delete_lang_Num__ {
    data_: std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_,
}
impl std_unique_ptr_lang_Num__std_default_delete_lang_Num__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut lang_Num {
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Num__std_default_delete_lang_Num__);
        let mut p: *mut lang_Num = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_lang_Num__std_default_delete_lang_Num__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Num__std_default_delete_lang_Num__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut lang_Num = (*this).data_.pointer_;
                std___unique_ptr_data_lang_Num_ptr__std_default_delete_lang_Num___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_lang_Var__std_default_delete_lang_Var__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut lang_Var) {
        std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_lang_Var__std_default_delete_lang_Var__ {
    data_: std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_,
}
impl std_unique_ptr_lang_Var__std_default_delete_lang_Var__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut lang_Var {
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Var__std_default_delete_lang_Var__);
        let mut p: *mut lang_Var = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_lang_Var__std_default_delete_lang_Var__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Var__std_default_delete_lang_Var__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut lang_Var = (*this).data_.pointer_;
                std___unique_ptr_data_lang_Var_ptr__std_default_delete_lang_Var___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl std_unique_ptr_lang_Call__std_default_delete_lang_Call__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut lang_Call) {
        std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_lang_Call__std_default_delete_lang_Call__ {
    data_: std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_,
}
impl std_unique_ptr_lang_Call__std_default_delete_lang_Call__ {
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut lang_Call {
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Call__std_default_delete_lang_Call__);
        let mut p: *mut lang_Call = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_lang_Call__std_default_delete_lang_Call__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *mut std_unique_ptr_lang_Call__std_default_delete_lang_Call__);
        if !(((*this).data_.pointer_).is_null()) {
            ({
                let _p: *mut lang_Call = (*this).data_.pointer_;
                std___unique_ptr_data_lang_Call_ptr__std_default_delete_lang_Call___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            });
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn make_unique_40(
    __return: *mut std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__,
    args_0: LvalueRef<Vec<libc::c_char>>,
    args_1: RvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
) {
    let args_0 = (args_0.as_ptr() as *mut Vec<libc::c_char>);
    let args_1 = (args_1.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
    std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__::constructor_3_1(__return, {
        let __p: *mut lang_Assign = Box::leak(Box::new(<lang_Assign>::zero_init()));
        {
            temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_16: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ = ZeroInitialization::zero_init());
            lang_Assign::constructor_1(
                __p,
                ParameterObject::bind(temporary!(__tmp_15 = (*args_0).clone())),
                ParameterObject::bind(temporary!(
                    __tmp_16,
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
                        &raw mut __tmp_16,
                        RvalueRef::bind(args_1)
                    )
                )),
            )
        };
        __p
    });
    return;
}
pub unsafe fn make_unique_41(
    __return: *mut std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__,
    args_0: LvalueRef<libc::c_char>,
    args_1: RvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    args_2: RvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
) {
    let args_0 = (args_0.as_ptr() as *mut libc::c_char);
    let args_1 = (args_1.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
    let args_2 = (args_2.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
    std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__::constructor_3_1(__return, {
        let __p: *mut lang_Bin = Box::leak(Box::new(<lang_Bin>::zero_init()));
        {
            temporary!(__tmp_17: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ = ZeroInitialization::zero_init());
            temporary!(__tmp_18: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ = ZeroInitialization::zero_init());
            lang_Bin::constructor_1(
                __p,
                (*args_0),
                ParameterObject::bind(temporary!(
                    __tmp_17,
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
                        &raw mut __tmp_17,
                        RvalueRef::bind(args_1)
                    )
                )),
                ParameterObject::bind(temporary!(
                    __tmp_18,
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
                        &raw mut __tmp_18,
                        RvalueRef::bind(args_2)
                    )
                )),
            )
        };
        __p
    });
    return;
}
pub unsafe fn make_unique_42(
    __return: *mut std_unique_ptr_lang_Num__std_default_delete_lang_Num__,
    args: RvalueRef<i32>,
) {
    let args = (args.as_ptr() as *mut i32);
    std_unique_ptr_lang_Num__std_default_delete_lang_Num__::constructor_3_1(__return, {
        let __p: *mut lang_Num = Box::leak(Box::new(<lang_Num>::zero_init()));
        lang_Num::constructor_1(__p, ((*args) as f64));
        __p
    });
    return;
}
pub unsafe fn make_unique_43(
    __return: *mut std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__,
    args_0: RvalueRef<libc::c_char>,
    args_1: RvalueRef<std_unique_ptr_lang_Num__std_default_delete_lang_Num__>,
    args_2: RvalueRef<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
) {
    let args_0 = (args_0.as_ptr() as *mut libc::c_char);
    let args_1 = (args_1.as_ptr() as *mut std_unique_ptr_lang_Num__std_default_delete_lang_Num__);
    let args_2 = (args_2.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
    std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__::constructor_3_1(__return, {
        let __p: *mut lang_Bin = Box::leak(Box::new(<lang_Bin>::zero_init()));
        {
            temporary!(__tmp_19: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ = ZeroInitialization::zero_init());
            temporary!(__tmp_20: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ = ZeroInitialization::zero_init());
            lang_Bin::constructor_1(
                __p,
                (*args_0),
                ParameterObject::bind(temporary!(
                    __tmp_19,
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_7_2(
                        &raw mut __tmp_19,
                        RvalueRef::bind(args_1)
                    )
                )),
                ParameterObject::bind(temporary!(
                    __tmp_20,
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
                        &raw mut __tmp_20,
                        RvalueRef::bind(args_2)
                    )
                )),
            )
        };
        __p
    });
    return;
}
pub unsafe fn make_unique_44(
    __return: *mut std_unique_ptr_lang_Num__std_default_delete_lang_Num__,
    args: LvalueRef<f64>,
) {
    let args = (args.as_ptr() as *mut f64);
    std_unique_ptr_lang_Num__std_default_delete_lang_Num__::constructor_3_1(__return, {
        let __p: *mut lang_Num = Box::leak(Box::new(<lang_Num>::zero_init()));
        lang_Num::constructor_1(__p, (*args));
        __p
    });
    return;
}
pub unsafe fn make_unique_45(
    __return: *mut std_unique_ptr_lang_Var__std_default_delete_lang_Var__,
    args: LvalueRef<Vec<libc::c_char>>,
) {
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    std_unique_ptr_lang_Var__std_default_delete_lang_Var__::constructor_3_1(__return, {
        let __p: *mut lang_Var = Box::leak(Box::new(<lang_Var>::zero_init()));
        {
            temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
            lang_Var::constructor_1(
                __p,
                ParameterObject::bind(temporary!(__tmp_21 = (*args).clone())),
            )
        };
        __p
    });
    return;
}
pub unsafe fn make_unique_46(
    __return: *mut std_unique_ptr_lang_Call__std_default_delete_lang_Call__,
    args_0: LvalueRef<Vec<libc::c_char>>,
    args_1: RvalueRef<CxxVector<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>>,
) {
    let args_0 = (args_0.as_ptr() as *mut Vec<libc::c_char>);
    let args_1 = (args_1.as_ptr()
        as *mut CxxVector<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>);
    std_unique_ptr_lang_Call__std_default_delete_lang_Call__::constructor_3_1(__return, {
        let __p: *mut lang_Call = Box::leak(Box::new(<lang_Call>::zero_init()));
        {
            temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_23: CxxVector<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__> = ZeroInitialization::zero_init());
            lang_Call::constructor_1(
                __p,
                ParameterObject::bind(temporary!(__tmp_22 = (*args_0).clone())),
                ParameterObject::bind(temporary!(
                    __tmp_23,
                    Constructor::construct((&raw mut __tmp_23), ((args_1).bind_rvalue(),))
                )),
            )
        };
        __p
    });
    return;
}
pub type lang_Tok = i32;
pub const lang_Tok_Num: lang_Tok = 0;
pub const lang_Tok_Id: lang_Tok = 1;
pub const lang_Tok_Op: lang_Tok = 2;
pub const lang_Tok_LParen: lang_Tok = 3;
pub const lang_Tok_RParen: lang_Tok = 4;
pub const lang_Tok_Comma: lang_Tok = 5;
pub const lang_Tok_End: lang_Tok = 6;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct lang_Token {
    pub kind: lang_Tok,
    pub text: Vec<libc::c_char>,
    pub value: f64,
}
impl lang_Token {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<lang_Token>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Token);
        (&raw mut (*this).kind).write((*_a0).kind);
        (&raw mut (*this).text).write(std::mem::replace((&mut (*_a0).text), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text));
            }
        });
        (&raw mut (*this).value).write((*_a0).value);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).kind).write(0_i32);
        (&raw mut (*this).text).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text));
            }
        });
        (&raw mut (*this).value).write(0_f64);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct lang_SyntaxError {
    pub __base: std_runtime_error,
    at_: usize,
}
impl lang_SyntaxError {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<lang_SyntaxError>(c"N4lang11SyntaxErrorE"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, lang_SyntaxError, __base.__base) as *mut lang_SyntaxError);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_SyntaxError>() {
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
                (derived_ptr!(__this, lang_SyntaxError, __base.__base) as *mut lang_SyntaxError);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, lang_SyntaxError, __base.__base) as *mut lang_SyntaxError);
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
impl Upcast<std_runtime_error> for lang_SyntaxError {
    unsafe fn upcast(__p: *mut lang_SyntaxError) -> *mut std_runtime_error {
        (base_ptr!(__p, __base) as *mut std_runtime_error)
    }
}
impl Downcast<lang_SyntaxError> for std_runtime_error {
    unsafe fn downcast(__p: *mut std_runtime_error) -> *mut lang_SyntaxError {
        (derived_ptr!(__p, lang_SyntaxError, __base) as *mut lang_SyntaxError)
    }
}
impl Upcast<std_exception> for lang_SyntaxError {
    unsafe fn upcast(__p: *mut lang_SyntaxError) -> *mut std_exception {
        (base_ptr!(__p, __base.__base) as *mut std_exception)
    }
}
impl Downcast<lang_SyntaxError> for std_exception {
    unsafe fn downcast(__p: *mut std_exception) -> *mut lang_SyntaxError {
        (derived_ptr!(__p, lang_SyntaxError, __base.__base) as *mut lang_SyntaxError)
    }
}
impl Polymorphic for lang_SyntaxError {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_SyntaxError) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_SyntaxError {
    unsafe fn delete_virtual(__p: *mut lang_SyntaxError) {
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_SyntaxError {
    unsafe fn destroy_virtual(this: LvalueRef<lang_SyntaxError>) {
        let __p = (this.as_ptr() as *mut lang_SyntaxError);
        let __p = (base_ptr!(__p, __base.__base) as *mut std_exception);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_SyntaxError {
    pub unsafe fn constructor_1(
        this: *mut Self,
        m: LvalueRef<Const<Vec<libc::c_char>>>,
        mut at: usize,
    ) {
        let m = (m.as_ptr() as *const Vec<libc::c_char>);
        {
            temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_24 = {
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
                                __tmp_25 = (at as u64)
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_SyntaxError::__VTABLE_0));
        (&raw mut (*this).at_).write(at);
    }
    pub unsafe fn at(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const lang_SyntaxError);
        return (*this).at_;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<lang_SyntaxError>>) {
        let _a0 = (_a0.as_ptr() as *const lang_SyntaxError);
        std_runtime_error::constructor_4(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_SyntaxError::__VTABLE_0));
        (&raw mut (*this).at_).write((*_a0).at_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<lang_SyntaxError>) {
        let _a0 = (_a0.as_ptr() as *mut lang_SyntaxError);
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_SyntaxError::__VTABLE_0));
        (&raw mut (*this).at_).write((*_a0).at_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct lang_Lexer {
    src_: Vec<libc::c_char>,
    pos_: usize,
}
impl lang_Lexer {
    pub unsafe fn constructor_1(this: *mut Self, s: ParameterObject<Vec<libc::c_char>>) {
        let s = (s.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).src_).write(std::mem::replace((&mut (*s)), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).src_));
            }
        });
        (&raw mut (*this).pos_).write(0_usize);
    }
    pub unsafe fn next(this: LvalueRef<Self>, __return: *mut lang_Token) {
        let this = (this.as_ptr() as *mut lang_Lexer);
        'loop_: while (((*this).pos_) < (((*this).src_).len() - 1))
            && (libcc2rs::ctype::isspace((((&mut (*this)).src_[((*this).pos_)] as u8) as i32)) != 0)
        {
            (*this).pos_.prefix_inc();
        }
        if (((*this).pos_) == (((*this).src_).len() - 1)) {
            __return.write(lang_Token {
                kind: lang_Tok_End,
                text: std::slice::from_raw_parts(
                    (c"".as_ptr()),
                    (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec(),
                value: 0_f64,
            });
            return;
        }
        let mut c: libc::c_char = (&mut (*this)).src_[((*this).pos_)];
        if (libcc2rs::ctype::isdigit(((c as u8) as i32)) != 0)
            || ((c as i32) == (('.' as libc::c_char) as i32))
        {
            let mut used: usize = 0_usize;
            let mut v: f64 = {
                temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_26,
                        ({
                            let _self_: *const Vec<libc::c_char> = &(*this).src_;
                            let _pos: usize = (*this).pos_;
                            throwing_basic_string_substr_47(
                                &raw mut __tmp_26,
                                LvalueRef::bind(_self_),
                                _pos,
                                usize::MAX,
                            )
                        })
                    );
                    stod_48(LvalueRef::bind(&mut __tmp_26), (&mut used as *mut usize))
                })
            };
            object!(t, (Vec<libc::c_char>), |t| ({
                let _self_: *const Vec<libc::c_char> = &(*this).src_;
                let _pos: usize = (*this).pos_;
                throwing_basic_string_substr_47(t, LvalueRef::bind(_self_), _pos, used)
            }));
            (*this).pos_ = ((*this).pos_).wrapping_add(used);
            __return.write(lang_Token {
                kind: lang_Tok_Num,
                text: (t).clone(),
                value: v,
            });
            return;
        }
        if (libcc2rs::ctype::isalpha(((c as u8) as i32)) != 0) {
            let mut b: usize = (*this).pos_;
            'loop_: while (((*this).pos_) < (((*this).src_).len() - 1))
                && (libcc2rs::ctype::isalnum((((&mut (*this)).src_[((*this).pos_)] as u8) as i32))
                    != 0)
            {
                (*this).pos_.prefix_inc();
            }
            {
                (&raw mut (*__return).kind).write(lang_Tok_Id);
                ({
                    let _self_: *const Vec<libc::c_char> = &(*this).src_;
                    let _pos: usize = b;
                    let _n: usize = ((*this).pos_).wrapping_sub(b);
                    throwing_basic_string_substr_47(
                        &raw mut (*__return).text,
                        LvalueRef::bind(_self_),
                        _pos,
                        _n,
                    )
                });
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = &raw mut (*__return).text;
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.add(0)));
                    }
                });
                (&raw mut (*__return).value).write(0_f64);
            };
            return;
        }
        (*this).pos_.prefix_inc();
        switch!(match (c as i32) {
            __v if __v == (('(' as libc::c_char) as i32) => {
                __return.write(lang_Token {
                    kind: lang_Tok_LParen,
                    text: std::slice::from_raw_parts(
                        (c"(".as_ptr()),
                        (0..).take_while(|&i| *(c"(".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                    value: 0_f64,
                });
                return;
            }
            __v if __v == ((')' as libc::c_char) as i32) => {
                __return.write(lang_Token {
                    kind: lang_Tok_RParen,
                    text: std::slice::from_raw_parts(
                        (c")".as_ptr()),
                        (0..).take_while(|&i| *(c")".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                    value: 0_f64,
                });
                return;
            }
            __v if __v == ((',' as libc::c_char) as i32) => {
                __return.write(lang_Token {
                    kind: lang_Tok_Comma,
                    text: std::slice::from_raw_parts(
                        (c",".as_ptr()),
                        (0..).take_while(|&i| *(c",".as_ptr()).add(i) != 0).count() + 1,
                    )
                    .to_vec(),
                    value: 0_f64,
                });
                return;
            }
            __v if __v == (('+' as libc::c_char) as i32)
                || __v == (('-' as libc::c_char) as i32)
                || __v == (('*' as libc::c_char) as i32)
                || __v == (('/' as libc::c_char) as i32)
                || __v == (('^' as libc::c_char) as i32)
                || __v == (('=' as libc::c_char) as i32) =>
            {
                __return.write(lang_Token {
                    kind: lang_Tok_Op,
                    text: vec![(c); (1_usize) as usize]
                        .iter()
                        .cloned()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>(),
                    value: 0_f64,
                });
                return;
            }
            _ => {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut lang_SyntaxError =
                            Box::leak(Box::new(<lang_SyntaxError>::zero_init()));
                        {
                            temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            lang_SyntaxError::constructor_1(
                                __p,
                                LvalueRef::bind(temporary!(
                                    __tmp_27 = {
                                        let mut __tmp2 = ({
                                            let mut __s = (std::slice::from_raw_parts(
                                                (c"bad character \'".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| {
                                                        *(c"bad character \'".as_ptr()).add(i) != 0
                                                    })
                                                    .count()
                                                    + 1,
                                            )
                                            .to_vec());
                                            __s.append_chars(&[(c)]);
                                            __s
                                        });
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            (c"\'".as_ptr()),
                                            (0..)
                                                .position(|i| *(c"\'".as_ptr()).add(i) == 0)
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    }
                                )),
                                ((*this).pos_).wrapping_sub(1_usize),
                            )
                        };
                        __p
                    },
                    "SyntaxError",
                    [
                        ("N4lang11SyntaxErrorE", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                        }),
                        ("St9exception", |__p| {
                            Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                        }),
                    ],
                );
            }
        });
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn pos(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const lang_Lexer);
        return (*this).pos_;
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<lang_Lexer>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Lexer);
        (&raw mut (*this).src_).write(std::mem::replace((&mut (*_a0).src_), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).src_));
            }
        });
        (&raw mut (*this).pos_).write((*_a0).pos_);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct lang_Visitor {
    pub __vptr: VPtr<lang_Visitor_VTable>,
}
pub struct lang_Visitor_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut lang_Visitor, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut lang_Visitor),
    pub __destroy: unsafe fn(*mut lang_Visitor),
    pub visit_2: unsafe fn(LvalueRef<lang_Visitor>, LvalueRef<Const<lang_Num>>),
    pub visit_3: unsafe fn(LvalueRef<lang_Visitor>, LvalueRef<Const<lang_Var>>),
    pub visit_4: unsafe fn(LvalueRef<lang_Visitor>, LvalueRef<Const<lang_Bin>>),
    pub visit_5: unsafe fn(LvalueRef<lang_Visitor>, LvalueRef<Const<lang_Call>>),
    pub visit_6: unsafe fn(LvalueRef<lang_Visitor>, LvalueRef<Const<lang_Assign>>),
}
impl lang_Visitor {
    const __VTABLE_0: lang_Visitor_VTable = lang_Visitor_VTable {
        __type: TypeInfo::of::<lang_Visitor>(c"N4lang7VisitorE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Visitor>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        visit_2: |__this, __a0| pure_virtual_call(),
        visit_3: |__this, __a0| pure_virtual_call(),
        visit_4: |__this, __a0| pure_virtual_call(),
        visit_5: |__this, __a0| pure_virtual_call(),
        visit_6: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn visit_2_virtual(this: LvalueRef<lang_Visitor>, __a0: LvalueRef<Const<lang_Num>>) {
        let __f = (*(this.as_ptr() as *mut lang_Visitor)).__vptr.get().visit_2;
        __f(this, __a0)
    }
    pub unsafe fn visit_3_virtual(this: LvalueRef<lang_Visitor>, __a0: LvalueRef<Const<lang_Var>>) {
        let __f = (*(this.as_ptr() as *mut lang_Visitor)).__vptr.get().visit_3;
        __f(this, __a0)
    }
    pub unsafe fn visit_4_virtual(this: LvalueRef<lang_Visitor>, __a0: LvalueRef<Const<lang_Bin>>) {
        let __f = (*(this.as_ptr() as *mut lang_Visitor)).__vptr.get().visit_4;
        __f(this, __a0)
    }
    pub unsafe fn visit_5_virtual(
        this: LvalueRef<lang_Visitor>,
        __a0: LvalueRef<Const<lang_Call>>,
    ) {
        let __f = (*(this.as_ptr() as *mut lang_Visitor)).__vptr.get().visit_5;
        __f(this, __a0)
    }
    pub unsafe fn visit_6_virtual(
        this: LvalueRef<lang_Visitor>,
        __a0: LvalueRef<Const<lang_Assign>>,
    ) {
        let __f = (*(this.as_ptr() as *mut lang_Visitor)).__vptr.get().visit_6;
        __f(this, __a0)
    }
}
impl Polymorphic for lang_Visitor {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Visitor) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut lang_Visitor);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Visitor {
    unsafe fn delete_virtual(__p: *mut lang_Visitor) {
        let __p = (__p as *mut lang_Visitor);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Visitor {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Visitor>) {
        let __p = (this.as_ptr() as *mut lang_Visitor);
        let __p = (__p as *mut lang_Visitor);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Visitor {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<lang_Visitor>>) {
        let _a0 = (_a0.as_ptr() as *const lang_Visitor);
        (&raw mut (*this).__vptr).write(VPtr::new(&lang_Visitor::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&lang_Visitor::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct lang_Expr {
    pub __vptr: VPtr<lang_Expr_VTable>,
}
pub struct lang_Expr_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut lang_Expr, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut lang_Expr),
    pub __destroy: unsafe fn(*mut lang_Expr),
    pub accept: unsafe fn(LvalueRef<Const<lang_Expr>>, LvalueRef<lang_Visitor>),
}
impl lang_Expr {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Expr>(c"N4lang4ExprE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        accept: |__this, __a0| pure_virtual_call(),
    };
    pub unsafe fn accept_virtual(this: LvalueRef<Const<lang_Expr>>, __a0: LvalueRef<lang_Visitor>) {
        let __f = (*(this.as_ptr() as *const lang_Expr)).__vptr.get().accept;
        __f(this, __a0)
    }
}
impl Polymorphic for lang_Expr {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Expr) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (__p as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Expr {
    unsafe fn delete_virtual(__p: *mut lang_Expr) {
        let __p = (__p as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Expr {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Expr>) {
        let __p = (this.as_ptr() as *mut lang_Expr);
        let __p = (__p as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Expr {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<lang_Expr>>) {
        let _a0 = (_a0.as_ptr() as *const lang_Expr);
        (&raw mut (*this).__vptr).write(VPtr::new(&lang_Expr::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&lang_Expr::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct lang_Node_lang_Num_ {
    pub __base: lang_Expr,
}
impl lang_Node_lang_Num_ {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Node_lang_Num_>(c"N4lang4NodeINS_3NumEEE"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, lang_Node_lang_Num_, __base) as *mut lang_Node_lang_Num_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Num_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return (base_ptr!(__p, __base) as *mut lang_Expr).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, lang_Node_lang_Num_, __base) as *mut lang_Node_lang_Num_);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, lang_Node_lang_Num_, __base) as *mut lang_Node_lang_Num_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| unsafe {
            lang_Node_lang_Num_::accept(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const lang_Expr),
                        lang_Node_lang_Num_,
                        __base
                    ) as *const lang_Node_lang_Num_),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn accept_virtual(
        this: LvalueRef<Const<lang_Node_lang_Num_>>,
        __a0: LvalueRef<lang_Visitor>,
    ) {
        lang_Expr::accept_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *const lang_Node_lang_Num_), __base)
                    as *const lang_Expr),
            ),
            __a0,
        )
    }
}
impl Upcast<lang_Expr> for lang_Node_lang_Num_ {
    unsafe fn upcast(__p: *mut lang_Node_lang_Num_) -> *mut lang_Expr {
        (base_ptr!(__p, __base) as *mut lang_Expr)
    }
}
impl Downcast<lang_Node_lang_Num_> for lang_Expr {
    unsafe fn downcast(__p: *mut lang_Expr) -> *mut lang_Node_lang_Num_ {
        (derived_ptr!(__p, lang_Node_lang_Num_, __base) as *mut lang_Node_lang_Num_)
    }
}
impl Polymorphic for lang_Node_lang_Num_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Node_lang_Num_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Node_lang_Num_ {
    unsafe fn delete_virtual(__p: *mut lang_Node_lang_Num_) {
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Node_lang_Num_ {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Node_lang_Num_>) {
        let __p = (this.as_ptr() as *mut lang_Node_lang_Num_);
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Node_lang_Num_ {
    pub unsafe fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<lang_Visitor>) {
        let this = (this.as_ptr() as *const lang_Node_lang_Num_);
        let v = (v.as_ptr() as *mut lang_Visitor);
        lang_Visitor::visit_2_virtual(
            LvalueRef::bind(&raw mut (*v)),
            LvalueRef::bind(&(*(derived_ptr!(this, lang_Num, __base) as *const lang_Num))),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<lang_Node_lang_Num_>>) {
        let _a0 = (_a0.as_ptr() as *const lang_Node_lang_Num_);
        lang_Expr::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Num_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<lang_Node_lang_Num_>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Node_lang_Num_);
        lang_Expr::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Num_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        lang_Expr::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Num_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct lang_Node_lang_Var_ {
    pub __base: lang_Expr,
}
impl lang_Node_lang_Var_ {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Node_lang_Var_>(c"N4lang4NodeINS_3VarEEE"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, lang_Node_lang_Var_, __base) as *mut lang_Node_lang_Var_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Var_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return (base_ptr!(__p, __base) as *mut lang_Expr).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, lang_Node_lang_Var_, __base) as *mut lang_Node_lang_Var_);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, lang_Node_lang_Var_, __base) as *mut lang_Node_lang_Var_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| unsafe {
            lang_Node_lang_Var_::accept(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const lang_Expr),
                        lang_Node_lang_Var_,
                        __base
                    ) as *const lang_Node_lang_Var_),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn accept_virtual(
        this: LvalueRef<Const<lang_Node_lang_Var_>>,
        __a0: LvalueRef<lang_Visitor>,
    ) {
        lang_Expr::accept_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *const lang_Node_lang_Var_), __base)
                    as *const lang_Expr),
            ),
            __a0,
        )
    }
}
impl Upcast<lang_Expr> for lang_Node_lang_Var_ {
    unsafe fn upcast(__p: *mut lang_Node_lang_Var_) -> *mut lang_Expr {
        (base_ptr!(__p, __base) as *mut lang_Expr)
    }
}
impl Downcast<lang_Node_lang_Var_> for lang_Expr {
    unsafe fn downcast(__p: *mut lang_Expr) -> *mut lang_Node_lang_Var_ {
        (derived_ptr!(__p, lang_Node_lang_Var_, __base) as *mut lang_Node_lang_Var_)
    }
}
impl Polymorphic for lang_Node_lang_Var_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Node_lang_Var_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Node_lang_Var_ {
    unsafe fn delete_virtual(__p: *mut lang_Node_lang_Var_) {
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Node_lang_Var_ {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Node_lang_Var_>) {
        let __p = (this.as_ptr() as *mut lang_Node_lang_Var_);
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Node_lang_Var_ {
    pub unsafe fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<lang_Visitor>) {
        let this = (this.as_ptr() as *const lang_Node_lang_Var_);
        let v = (v.as_ptr() as *mut lang_Visitor);
        lang_Visitor::visit_3_virtual(
            LvalueRef::bind(&raw mut (*v)),
            LvalueRef::bind(&(*(derived_ptr!(this, lang_Var, __base) as *const lang_Var))),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<lang_Node_lang_Var_>>) {
        let _a0 = (_a0.as_ptr() as *const lang_Node_lang_Var_);
        lang_Expr::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Var_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<lang_Node_lang_Var_>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Node_lang_Var_);
        lang_Expr::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Var_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        lang_Expr::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Var_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct lang_Node_lang_Bin_ {
    pub __base: lang_Expr,
}
impl lang_Node_lang_Bin_ {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Node_lang_Bin_>(c"N4lang4NodeINS_3BinEEE"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, lang_Node_lang_Bin_, __base) as *mut lang_Node_lang_Bin_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Bin_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return (base_ptr!(__p, __base) as *mut lang_Expr).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, lang_Node_lang_Bin_, __base) as *mut lang_Node_lang_Bin_);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, lang_Node_lang_Bin_, __base) as *mut lang_Node_lang_Bin_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| unsafe {
            lang_Node_lang_Bin_::accept(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const lang_Expr),
                        lang_Node_lang_Bin_,
                        __base
                    ) as *const lang_Node_lang_Bin_),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn accept_virtual(
        this: LvalueRef<Const<lang_Node_lang_Bin_>>,
        __a0: LvalueRef<lang_Visitor>,
    ) {
        lang_Expr::accept_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *const lang_Node_lang_Bin_), __base)
                    as *const lang_Expr),
            ),
            __a0,
        )
    }
}
impl Upcast<lang_Expr> for lang_Node_lang_Bin_ {
    unsafe fn upcast(__p: *mut lang_Node_lang_Bin_) -> *mut lang_Expr {
        (base_ptr!(__p, __base) as *mut lang_Expr)
    }
}
impl Downcast<lang_Node_lang_Bin_> for lang_Expr {
    unsafe fn downcast(__p: *mut lang_Expr) -> *mut lang_Node_lang_Bin_ {
        (derived_ptr!(__p, lang_Node_lang_Bin_, __base) as *mut lang_Node_lang_Bin_)
    }
}
impl Polymorphic for lang_Node_lang_Bin_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Node_lang_Bin_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Node_lang_Bin_ {
    unsafe fn delete_virtual(__p: *mut lang_Node_lang_Bin_) {
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Node_lang_Bin_ {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Node_lang_Bin_>) {
        let __p = (this.as_ptr() as *mut lang_Node_lang_Bin_);
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Node_lang_Bin_ {
    pub unsafe fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<lang_Visitor>) {
        let this = (this.as_ptr() as *const lang_Node_lang_Bin_);
        let v = (v.as_ptr() as *mut lang_Visitor);
        lang_Visitor::visit_4_virtual(
            LvalueRef::bind(&raw mut (*v)),
            LvalueRef::bind(&(*(derived_ptr!(this, lang_Bin, __base) as *const lang_Bin))),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<lang_Node_lang_Bin_>>) {
        let _a0 = (_a0.as_ptr() as *const lang_Node_lang_Bin_);
        lang_Expr::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Bin_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<lang_Node_lang_Bin_>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Node_lang_Bin_);
        lang_Expr::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Bin_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        lang_Expr::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Bin_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct lang_Node_lang_Call_ {
    pub __base: lang_Expr,
}
impl lang_Node_lang_Call_ {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Node_lang_Call_>(c"N4lang4NodeINS_4CallEEE"),
        __cast: |__this, __type| unsafe {
            let __p =
                (derived_ptr!(__this, lang_Node_lang_Call_, __base) as *mut lang_Node_lang_Call_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Call_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return (base_ptr!(__p, __base) as *mut lang_Expr).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, lang_Node_lang_Call_, __base) as *mut lang_Node_lang_Call_);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                (derived_ptr!(__this, lang_Node_lang_Call_, __base) as *mut lang_Node_lang_Call_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| unsafe {
            lang_Node_lang_Call_::accept(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const lang_Expr),
                        lang_Node_lang_Call_,
                        __base
                    ) as *const lang_Node_lang_Call_),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn accept_virtual(
        this: LvalueRef<Const<lang_Node_lang_Call_>>,
        __a0: LvalueRef<lang_Visitor>,
    ) {
        lang_Expr::accept_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *const lang_Node_lang_Call_), __base)
                    as *const lang_Expr),
            ),
            __a0,
        )
    }
}
impl Upcast<lang_Expr> for lang_Node_lang_Call_ {
    unsafe fn upcast(__p: *mut lang_Node_lang_Call_) -> *mut lang_Expr {
        (base_ptr!(__p, __base) as *mut lang_Expr)
    }
}
impl Downcast<lang_Node_lang_Call_> for lang_Expr {
    unsafe fn downcast(__p: *mut lang_Expr) -> *mut lang_Node_lang_Call_ {
        (derived_ptr!(__p, lang_Node_lang_Call_, __base) as *mut lang_Node_lang_Call_)
    }
}
impl Polymorphic for lang_Node_lang_Call_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Node_lang_Call_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Node_lang_Call_ {
    unsafe fn delete_virtual(__p: *mut lang_Node_lang_Call_) {
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Node_lang_Call_ {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Node_lang_Call_>) {
        let __p = (this.as_ptr() as *mut lang_Node_lang_Call_);
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Node_lang_Call_ {
    pub unsafe fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<lang_Visitor>) {
        let this = (this.as_ptr() as *const lang_Node_lang_Call_);
        let v = (v.as_ptr() as *mut lang_Visitor);
        lang_Visitor::visit_5_virtual(
            LvalueRef::bind(&raw mut (*v)),
            LvalueRef::bind(&(*(derived_ptr!(this, lang_Call, __base) as *const lang_Call))),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<lang_Node_lang_Call_>>) {
        let _a0 = (_a0.as_ptr() as *const lang_Node_lang_Call_);
        lang_Expr::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Call_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<lang_Node_lang_Call_>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Node_lang_Call_);
        lang_Expr::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Call_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        lang_Expr::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Call_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct lang_Node_lang_Assign_ {
    pub __base: lang_Expr,
}
impl lang_Node_lang_Assign_ {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Node_lang_Assign_>(c"N4lang4NodeINS_6AssignEEE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, lang_Node_lang_Assign_, __base)
                as *mut lang_Node_lang_Assign_);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Assign_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return (base_ptr!(__p, __base) as *mut lang_Expr).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Node_lang_Assign_, __base)
                as *mut lang_Node_lang_Assign_);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Node_lang_Assign_, __base)
                as *mut lang_Node_lang_Assign_);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| unsafe {
            lang_Node_lang_Assign_::accept(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const lang_Expr),
                        lang_Node_lang_Assign_,
                        __base
                    ) as *const lang_Node_lang_Assign_),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn accept_virtual(
        this: LvalueRef<Const<lang_Node_lang_Assign_>>,
        __a0: LvalueRef<lang_Visitor>,
    ) {
        lang_Expr::accept_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *const lang_Node_lang_Assign_), __base)
                    as *const lang_Expr),
            ),
            __a0,
        )
    }
}
impl Upcast<lang_Expr> for lang_Node_lang_Assign_ {
    unsafe fn upcast(__p: *mut lang_Node_lang_Assign_) -> *mut lang_Expr {
        (base_ptr!(__p, __base) as *mut lang_Expr)
    }
}
impl Downcast<lang_Node_lang_Assign_> for lang_Expr {
    unsafe fn downcast(__p: *mut lang_Expr) -> *mut lang_Node_lang_Assign_ {
        (derived_ptr!(__p, lang_Node_lang_Assign_, __base) as *mut lang_Node_lang_Assign_)
    }
}
impl Polymorphic for lang_Node_lang_Assign_ {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Node_lang_Assign_) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Node_lang_Assign_ {
    unsafe fn delete_virtual(__p: *mut lang_Node_lang_Assign_) {
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Node_lang_Assign_ {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Node_lang_Assign_>) {
        let __p = (this.as_ptr() as *mut lang_Node_lang_Assign_);
        let __p = (base_ptr!(__p, __base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Node_lang_Assign_ {
    pub unsafe fn accept(this: LvalueRef<Const<Self>>, v: LvalueRef<lang_Visitor>) {
        let this = (this.as_ptr() as *const lang_Node_lang_Assign_);
        let v = (v.as_ptr() as *mut lang_Visitor);
        lang_Visitor::visit_6_virtual(
            LvalueRef::bind(&raw mut (*v)),
            LvalueRef::bind(&(*(derived_ptr!(this, lang_Assign, __base) as *const lang_Assign))),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<lang_Node_lang_Assign_>>) {
        let _a0 = (_a0.as_ptr() as *const lang_Node_lang_Assign_);
        lang_Expr::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Assign_::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<lang_Node_lang_Assign_>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Node_lang_Assign_);
        lang_Expr::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Assign_::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        lang_Expr::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Node_lang_Assign_::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct lang_Num {
    pub __base: lang_Node_lang_Num_,
    pub v: f64,
}
impl lang_Num {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Num>(c"N4lang3NumE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, lang_Num, __base.__base) as *mut lang_Num);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Num>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Num_>() {
                return (base_ptr!(__p, __base) as *mut lang_Node_lang_Num_).cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return (base_ptr!(__p, __base.__base) as *mut lang_Expr).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Num, __base.__base) as *mut lang_Num);
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Num, __base.__base) as *mut lang_Num);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| unsafe {
            lang_Node_lang_Num_::accept(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const lang_Expr),
                        lang_Node_lang_Num_,
                        __base
                    ) as *const lang_Node_lang_Num_),
                ),
                __a0,
            )
        },
    };
}
impl Upcast<lang_Node_lang_Num_> for lang_Num {
    unsafe fn upcast(__p: *mut lang_Num) -> *mut lang_Node_lang_Num_ {
        (base_ptr!(__p, __base) as *mut lang_Node_lang_Num_)
    }
}
impl Downcast<lang_Num> for lang_Node_lang_Num_ {
    unsafe fn downcast(__p: *mut lang_Node_lang_Num_) -> *mut lang_Num {
        (derived_ptr!(__p, lang_Num, __base) as *mut lang_Num)
    }
}
impl Upcast<lang_Expr> for lang_Num {
    unsafe fn upcast(__p: *mut lang_Num) -> *mut lang_Expr {
        (base_ptr!(__p, __base.__base) as *mut lang_Expr)
    }
}
impl Downcast<lang_Num> for lang_Expr {
    unsafe fn downcast(__p: *mut lang_Expr) -> *mut lang_Num {
        (derived_ptr!(__p, lang_Num, __base.__base) as *mut lang_Num)
    }
}
impl Polymorphic for lang_Num {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Num) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Num {
    unsafe fn delete_virtual(__p: *mut lang_Num) {
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Num {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Num>) {
        let __p = (this.as_ptr() as *mut lang_Num);
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Num {
    pub unsafe fn constructor_1(this: *mut Self, mut v: f64) {
        lang_Node_lang_Num_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_Num::__VTABLE_0));
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<lang_Num>>) {
        let _a0 = (_a0.as_ptr() as *const lang_Num);
        lang_Node_lang_Num_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_Num::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<lang_Num>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Num);
        lang_Node_lang_Num_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_Num::__VTABLE_0));
        (&raw mut (*this).v).write((*_a0).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct lang_Var {
    pub __base: lang_Node_lang_Var_,
    pub n: Vec<libc::c_char>,
}
impl lang_Var {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Var>(c"N4lang3VarE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, lang_Var, __base.__base) as *mut lang_Var);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Var>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Var_>() {
                return (base_ptr!(__p, __base) as *mut lang_Node_lang_Var_).cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return (base_ptr!(__p, __base.__base) as *mut lang_Expr).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Var, __base.__base) as *mut lang_Var);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Var, __base.__base) as *mut lang_Var);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| unsafe {
            lang_Node_lang_Var_::accept(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const lang_Expr),
                        lang_Node_lang_Var_,
                        __base
                    ) as *const lang_Node_lang_Var_),
                ),
                __a0,
            )
        },
    };
}
impl Upcast<lang_Node_lang_Var_> for lang_Var {
    unsafe fn upcast(__p: *mut lang_Var) -> *mut lang_Node_lang_Var_ {
        (base_ptr!(__p, __base) as *mut lang_Node_lang_Var_)
    }
}
impl Downcast<lang_Var> for lang_Node_lang_Var_ {
    unsafe fn downcast(__p: *mut lang_Node_lang_Var_) -> *mut lang_Var {
        (derived_ptr!(__p, lang_Var, __base) as *mut lang_Var)
    }
}
impl Upcast<lang_Expr> for lang_Var {
    unsafe fn upcast(__p: *mut lang_Var) -> *mut lang_Expr {
        (base_ptr!(__p, __base.__base) as *mut lang_Expr)
    }
}
impl Downcast<lang_Var> for lang_Expr {
    unsafe fn downcast(__p: *mut lang_Expr) -> *mut lang_Var {
        (derived_ptr!(__p, lang_Var, __base.__base) as *mut lang_Var)
    }
}
impl Polymorphic for lang_Var {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Var) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Var {
    unsafe fn delete_virtual(__p: *mut lang_Var) {
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Var {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Var>) {
        let __p = (this.as_ptr() as *mut lang_Var);
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Var {
    pub unsafe fn constructor_1(this: *mut Self, n: ParameterObject<Vec<libc::c_char>>) {
        let n = (n.as_ptr() as *mut Vec<libc::c_char>);
        lang_Node_lang_Var_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_Var::__VTABLE_0));
        (&raw mut (*this).n).write(std::mem::replace((&mut (*n)), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<lang_Var>>) {
        let _a0 = (_a0.as_ptr() as *const lang_Var);
        lang_Node_lang_Var_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_Var::__VTABLE_0));
        (&raw mut (*this).n).write(((*_a0).n).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<lang_Var>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Var);
        lang_Node_lang_Var_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_Var::__VTABLE_0));
        (&raw mut (*this).n).write(std::mem::replace((&mut (*_a0).n), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
pub struct lang_Bin {
    pub __base: lang_Node_lang_Bin_,
    pub op: libc::c_char,
    pub l: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
    pub r: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
}
impl lang_Bin {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Bin>(c"N4lang3BinE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, lang_Bin, __base.__base) as *mut lang_Bin);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Bin>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Bin_>() {
                return (base_ptr!(__p, __base) as *mut lang_Node_lang_Bin_).cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return (base_ptr!(__p, __base.__base) as *mut lang_Expr).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Bin, __base.__base) as *mut lang_Bin);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Bin, __base.__base) as *mut lang_Bin);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| unsafe {
            lang_Node_lang_Bin_::accept(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const lang_Expr),
                        lang_Node_lang_Bin_,
                        __base
                    ) as *const lang_Node_lang_Bin_),
                ),
                __a0,
            )
        },
    };
}
impl Upcast<lang_Node_lang_Bin_> for lang_Bin {
    unsafe fn upcast(__p: *mut lang_Bin) -> *mut lang_Node_lang_Bin_ {
        (base_ptr!(__p, __base) as *mut lang_Node_lang_Bin_)
    }
}
impl Downcast<lang_Bin> for lang_Node_lang_Bin_ {
    unsafe fn downcast(__p: *mut lang_Node_lang_Bin_) -> *mut lang_Bin {
        (derived_ptr!(__p, lang_Bin, __base) as *mut lang_Bin)
    }
}
impl Upcast<lang_Expr> for lang_Bin {
    unsafe fn upcast(__p: *mut lang_Bin) -> *mut lang_Expr {
        (base_ptr!(__p, __base.__base) as *mut lang_Expr)
    }
}
impl Downcast<lang_Bin> for lang_Expr {
    unsafe fn downcast(__p: *mut lang_Expr) -> *mut lang_Bin {
        (derived_ptr!(__p, lang_Bin, __base.__base) as *mut lang_Bin)
    }
}
impl Polymorphic for lang_Bin {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Bin) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Bin {
    unsafe fn delete_virtual(__p: *mut lang_Bin) {
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Bin {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Bin>) {
        let __p = (this.as_ptr() as *mut lang_Bin);
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Bin {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut op: libc::c_char,
        l: ParameterObject<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
        r: ParameterObject<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    ) {
        let l = (l.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        let r = (r.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        lang_Node_lang_Bin_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_Bin::__VTABLE_0));
        (&raw mut (*this).op).write(op);
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            &raw mut (*this).l,
            RvalueRef::bind(l),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).l));
            }
        });
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            &raw mut (*this).r,
            RvalueRef::bind(r),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).r));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<lang_Bin>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Bin);
        lang_Node_lang_Bin_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_Bin::__VTABLE_0));
        (&raw mut (*this).op).write((*_a0).op);
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            &raw mut (*this).l,
            RvalueRef::bind(&mut (*_a0).l),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).l));
            }
        });
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            &raw mut (*this).r,
            RvalueRef::bind(&mut (*_a0).r),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).r));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
pub struct lang_Call {
    pub __base: lang_Node_lang_Call_,
    pub f: Vec<libc::c_char>,
    pub args: CxxVector<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
}
impl lang_Call {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Call>(c"N4lang4CallE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, lang_Call, __base.__base) as *mut lang_Call);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Call>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Call_>() {
                return (base_ptr!(__p, __base) as *mut lang_Node_lang_Call_).cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return (base_ptr!(__p, __base.__base) as *mut lang_Expr).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Call, __base.__base) as *mut lang_Call);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Call, __base.__base) as *mut lang_Call);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| unsafe {
            lang_Node_lang_Call_::accept(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const lang_Expr),
                        lang_Node_lang_Call_,
                        __base
                    ) as *const lang_Node_lang_Call_),
                ),
                __a0,
            )
        },
    };
}
impl Upcast<lang_Node_lang_Call_> for lang_Call {
    unsafe fn upcast(__p: *mut lang_Call) -> *mut lang_Node_lang_Call_ {
        (base_ptr!(__p, __base) as *mut lang_Node_lang_Call_)
    }
}
impl Downcast<lang_Call> for lang_Node_lang_Call_ {
    unsafe fn downcast(__p: *mut lang_Node_lang_Call_) -> *mut lang_Call {
        (derived_ptr!(__p, lang_Call, __base) as *mut lang_Call)
    }
}
impl Upcast<lang_Expr> for lang_Call {
    unsafe fn upcast(__p: *mut lang_Call) -> *mut lang_Expr {
        (base_ptr!(__p, __base.__base) as *mut lang_Expr)
    }
}
impl Downcast<lang_Call> for lang_Expr {
    unsafe fn downcast(__p: *mut lang_Expr) -> *mut lang_Call {
        (derived_ptr!(__p, lang_Call, __base.__base) as *mut lang_Call)
    }
}
impl Polymorphic for lang_Call {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Call) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Call {
    unsafe fn delete_virtual(__p: *mut lang_Call) {
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Call {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Call>) {
        let __p = (this.as_ptr() as *mut lang_Call);
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Call {
    pub unsafe fn constructor_1(
        this: *mut Self,
        f: ParameterObject<Vec<libc::c_char>>,
        a: ParameterObject<CxxVector<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>>,
    ) {
        let f = (f.as_ptr() as *mut Vec<libc::c_char>);
        let a = (a.as_ptr()
            as *mut CxxVector<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>);
        lang_Node_lang_Call_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_Call::__VTABLE_0));
        (&raw mut (*this).f).write(std::mem::replace((&mut (*f)), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f));
            }
        });
        Constructor::construct((&raw mut (*this).args), ((a).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).args));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<lang_Call>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Call);
        lang_Node_lang_Call_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_Call::__VTABLE_0));
        (&raw mut (*this).f).write(std::mem::replace((&mut (*_a0).f), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f));
            }
        });
        Constructor::construct((&raw mut (*this).args), ((&mut (*_a0).args).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).args));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
pub struct lang_Assign {
    pub __base: lang_Node_lang_Assign_,
    pub n: Vec<libc::c_char>,
    pub e: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
}
impl lang_Assign {
    const __VTABLE_0: lang_Expr_VTable = lang_Expr_VTable {
        __type: TypeInfo::of::<lang_Assign>(c"N4lang6AssignE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, lang_Assign, __base.__base) as *mut lang_Assign);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Assign>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Node_lang_Assign_>() {
                return (base_ptr!(__p, __base) as *mut lang_Node_lang_Assign_).cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Expr>() {
                return (base_ptr!(__p, __base.__base) as *mut lang_Expr).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Assign, __base.__base) as *mut lang_Assign);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Assign, __base.__base) as *mut lang_Assign);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        accept: |__this, __a0| unsafe {
            lang_Node_lang_Assign_::accept(
                LvalueRef::bind(
                    (derived_ptr!(
                        (__this.as_ptr() as *const lang_Expr),
                        lang_Node_lang_Assign_,
                        __base
                    ) as *const lang_Node_lang_Assign_),
                ),
                __a0,
            )
        },
    };
}
impl Upcast<lang_Node_lang_Assign_> for lang_Assign {
    unsafe fn upcast(__p: *mut lang_Assign) -> *mut lang_Node_lang_Assign_ {
        (base_ptr!(__p, __base) as *mut lang_Node_lang_Assign_)
    }
}
impl Downcast<lang_Assign> for lang_Node_lang_Assign_ {
    unsafe fn downcast(__p: *mut lang_Node_lang_Assign_) -> *mut lang_Assign {
        (derived_ptr!(__p, lang_Assign, __base) as *mut lang_Assign)
    }
}
impl Upcast<lang_Expr> for lang_Assign {
    unsafe fn upcast(__p: *mut lang_Assign) -> *mut lang_Expr {
        (base_ptr!(__p, __base.__base) as *mut lang_Expr)
    }
}
impl Downcast<lang_Assign> for lang_Expr {
    unsafe fn downcast(__p: *mut lang_Expr) -> *mut lang_Assign {
        (derived_ptr!(__p, lang_Assign, __base.__base) as *mut lang_Assign)
    }
}
impl Polymorphic for lang_Assign {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Assign) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Assign {
    unsafe fn delete_virtual(__p: *mut lang_Assign) {
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Assign {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Assign>) {
        let __p = (this.as_ptr() as *mut lang_Assign);
        let __p = (base_ptr!(__p, __base.__base) as *mut lang_Expr);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Assign {
    pub unsafe fn constructor_1(
        this: *mut Self,
        n: ParameterObject<Vec<libc::c_char>>,
        e: ParameterObject<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>,
    ) {
        let n = (n.as_ptr() as *mut Vec<libc::c_char>);
        let e = (e.as_ptr() as *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__);
        lang_Node_lang_Assign_::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_Assign::__VTABLE_0));
        (&raw mut (*this).n).write(std::mem::replace((&mut (*n)), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            &raw mut (*this).e,
            RvalueRef::bind(e),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).e));
            }
        });
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<lang_Assign>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Assign);
        lang_Node_lang_Assign_::constructor_3(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&lang_Assign::__VTABLE_0));
        (&raw mut (*this).n).write(std::mem::replace((&mut (*_a0).n), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
            }
        });
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            &raw mut (*this).e,
            RvalueRef::bind(&mut (*_a0).e),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).e));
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
pub struct lang_Parser {
    lex_: lang_Lexer,
    cur_: lang_Token,
}
impl lang_Parser {
    pub unsafe fn constructor_1(this: *mut Self, s: LvalueRef<Const<Vec<libc::c_char>>>) {
        let s = (s.as_ptr() as *const Vec<libc::c_char>);
        {
            temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
            lang_Lexer::constructor_1(
                &raw mut (*this).lex_,
                ParameterObject::bind(temporary!(__tmp_28 = (*s).clone())),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).lex_));
            }
        });
        lang_Token::constructor_1(&raw mut (*this).cur_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cur_));
            }
        });
        lang_Parser::advance(LvalueRef::bind(this));
    }
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        __return: *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
    ) {
        let this = (this.as_ptr() as *mut lang_Parser);
        object!(
            e,
            (std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__),
            |e| lang_Parser::expr(LvalueRef::bind(this), e, 0,)
        );
        if (((*this).cur_.kind) != (lang_Tok_End)) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut lang_SyntaxError =
                        Box::leak(Box::new(<lang_SyntaxError>::zero_init()));
                    {
                        temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        lang_SyntaxError::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_29 = {
                                    let mut __tmp2 = ({
                                        let mut __s = ::std::slice::from_raw_parts(
                                            (c"unexpected \'".as_ptr()),
                                            libc::strlen((c"unexpected \'".as_ptr())),
                                        )
                                        .to_vec();
                                        __s.extend_from_slice((&(*this).cur_.text));
                                        __s
                                    });
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        (c"\'".as_ptr()),
                                        (0..).position(|i| *(c"\'".as_ptr()).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                }
                            )),
                            lang_Lexer::pos(LvalueRef::bind(&raw const (*this).lex_)),
                        )
                    };
                    __p
                },
                "SyntaxError",
                [
                    ("N4lang11SyntaxErrorE", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                    }),
                    ("St9exception", |__p| {
                        Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                    }),
                ],
            );
        }
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            __return,
            RvalueRef::bind(&mut e),
        );
        return;
    }
    unsafe fn prec(op: LvalueRef<Const<Vec<libc::c_char>>>) -> i32 {
        let op = (op.as_ptr() as *const Vec<libc::c_char>);
        p_49_guard.init_unsafe(|| unsafe { let __static: Box<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ > = { let mut __v: Box<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ > = Box::new(ZeroInitialization::zero_init()); { temporary!(__tmp_31: [ (Vec<libc::c_char>, i32) ; 6] = ZeroInitialization::zero_init());temporary!(__tmp_30: CxxInitializerList<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___::constructor_11(&raw mut *__v, ParameterObject::bind(temporary!(__tmp_30 = CxxInitializerList::new(((temporary!(__tmp_31 = [ ((std::slice::from_raw_parts((c"=" .as_ptr() ), (0..).take_while(|&i| *(c"=" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (1 )) , ((std::slice::from_raw_parts((c"+" .as_ptr() ), (0..).take_while(|&i| *(c"+" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (2 )) , ((std::slice::from_raw_parts((c"-" .as_ptr() ), (0..).take_while(|&i| *(c"-" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (2 )) , ((std::slice::from_raw_parts((c"*" .as_ptr() ), (0..).take_while(|&i| *(c"*" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (3 )) , ((std::slice::from_raw_parts((c"/" .as_ptr() ), (0..).take_while(|&i| *(c"/" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (3 )) , ((std::slice::from_raw_parts((c"^" .as_ptr() ), (0..).take_while(|&i| *(c"^" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (4 )) , ] )  as *const (Vec<libc::c_char>, i32) )), 6) )) ) } ;
__v } ; libcc2rs::put_static_value(__static); &mut **libcc2rs::LazyStatic::get(&raw mut p_49); });
        let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::find_55 ( LvalueRef::bind(&raw const (*&mut **libcc2rs::LazyStatic::get(&raw mut p_49)) . __base ) , LvalueRef ::bind ( op ) , ) ;
        return if {
            temporary!(__tmp_32: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_  = & it ;
                temporary!(__tmp_32 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int____true_::end_22 ( LvalueRef::bind(&raw const (*&mut **libcc2rs::LazyStatic::get(&raw mut p_49)) . __base ) , ) );
                operator_eq_34(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_32))
            })
        } {
            -1_i32
        } else {
            (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ).1
        };
    }
    unsafe fn advance(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut lang_Parser);
        {
            temporary!(__tmp_33: lang_Token = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_33,
                    lang_Lexer::next(LvalueRef::bind(&raw mut (*this).lex_), &raw mut __tmp_33,)
                );
                assign!((*this).cur_ = RvalueRef(__tmp_33))
            })
        };
    }
    unsafe fn expr(
        this: LvalueRef<Self>,
        __return: *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
        mut min: i32,
    ) {
        let this = (this.as_ptr() as *mut lang_Parser);
        object!(
            lhs,
            (std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__),
            |lhs| lang_Parser::unary(LvalueRef::bind(this), lhs,)
        );
        'loop_: while (((*this).cur_.kind) == (lang_Tok_Op))
            && ((lang_Parser::prec(LvalueRef::bind(&(*this).cur_.text))) > (min))
        {
            let mut op: Vec<libc::c_char> = ((*this).cur_.text).clone();
            let _dtor_op = DestroyGuard::new(&raw mut op);
            let mut p: i32 = lang_Parser::prec(LvalueRef::bind(&op));
            lang_Parser::advance(LvalueRef::bind(this));
            let mut right: bool = ((op) == {
                std::slice::from_raw_parts(
                    (c"^".as_ptr()),
                    (0..).take_while(|&i| *(c"^".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }) || ((op) == {
                std::slice::from_raw_parts(
                    (c"=".as_ptr()),
                    (0..).take_while(|&i| *(c"=".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            object!(
                rhs,
                (std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__),
                |rhs| lang_Parser::expr(
                    LvalueRef::bind(this),
                    rhs,
                    if right { ((p) - (1)) } else { p },
                )
            );
            if (op) == {
                std::slice::from_raw_parts(
                    (c"=".as_ptr()),
                    (0..).take_while(|&i| *(c"=".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            } {
                let mut v: *mut lang_Var = {
                    let __p = std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::get(
                        LvalueRef::bind(&raw const lhs),
                    );
                    if __p.is_null() {
                        std::ptr::null_mut()
                    } else {
                        let __p = (__p as *mut lang_Expr);
                        let __f = (*__p).__vptr.get().__cast;
                        (__f(__p, ::std::any::TypeId::of::<lang_Var>()) as *mut lang_Var)
                    }
                };
                if !(!(v).is_null()) {
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut lang_SyntaxError =
                                Box::leak(Box::new(<lang_SyntaxError>::zero_init()));
                            {
                                temporary!(__tmp_34: Vec<libc::c_char> = ZeroInitialization::zero_init());
                                lang_SyntaxError::constructor_1(
                                    __p,
                                    LvalueRef::bind(temporary!(
                                        __tmp_34 = std::slice::from_raw_parts(
                                            (c"cannot assign".as_ptr()),
                                            (0..)
                                                .take_while(|&i| *(c"cannot assign".as_ptr())
                                                    .add(i)
                                                    != 0)
                                                .count()
                                                + 1
                                        )
                                        .to_vec()
                                    )),
                                    lang_Lexer::pos(LvalueRef::bind(&raw const (*this).lex_)),
                                )
                            };
                            __p
                        },
                        "SyntaxError",
                        [
                            ("N4lang11SyntaxErrorE", |__p| Box::new(__p)),
                            ("St13runtime_error", |__p| {
                                Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                            }),
                            ("St9exception", |__p| {
                                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                            }),
                        ],
                    );
                }
                {
                    temporary!(__tmp_35: std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__ = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_35,
                            make_unique_40(
                                &raw mut __tmp_35,
                                LvalueRef::bind(&mut (*v).n),
                                RvalueRef::bind(&mut rhs),
                            )
                        );
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_assign_11_struct_lang_Assign_struct_std_default_delete_struct_lang_Assign_ ( LvalueRef::bind(&raw mut lhs ) , RvalueRef ::bind ( & mut __tmp_35 ) , )
                    })
                };
            } else {
                {
                    temporary!(__tmp_36: std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_36,
                            ({
                                let _args_1: *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__  = & mut lhs ;
                                let _args_2: *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__  = & mut rhs ;
                                make_unique_41(
                                    &raw mut __tmp_36,
                                    LvalueRef::bind(&mut op[(0_usize)]),
                                    RvalueRef::bind(_args_1),
                                    RvalueRef::bind(_args_2),
                                )
                            })
                        );
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_assign_11_struct_lang_Bin_struct_std_default_delete_struct_lang_Bin_ ( LvalueRef::bind(&raw mut lhs ) , RvalueRef ::bind ( & mut __tmp_36 ) , )
                    })
                };
            }
        }
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            __return,
            RvalueRef::bind(&mut lhs),
        );
        return;
    }
    unsafe fn unary(
        this: LvalueRef<Self>,
        __return: *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
    ) {
        let this = (this.as_ptr() as *mut lang_Parser);
        if (((*this).cur_.kind) == (lang_Tok_Op))
            && (((*this).cur_.text) == {
                std::slice::from_raw_parts(
                    (c"-".as_ptr()),
                    (0..).take_while(|&i| *(c"-".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
        {
            lang_Parser::advance(LvalueRef::bind(this));
            {
                temporary!(__tmp_38: libc::c_char = ZeroInitialization::zero_init());
                temporary!(__tmp_40: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_39: std_unique_ptr_lang_Num__std_default_delete_lang_Num__ = ZeroInitialization::zero_init());
                temporary!(__tmp_41: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ = ZeroInitialization::zero_init());
                temporary!(__tmp_37: std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ = ZeroInitialization::zero_init());
                std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_7_1(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_37,
                        ({
                            temporary!(__tmp_38 = ('-' as libc::c_char));
                            temporary!(
                                __tmp_39,
                                ({
                                    temporary!(__tmp_40 = 0);
                                    make_unique_42(
                                        &raw mut __tmp_39,
                                        RvalueRef::bind(&mut __tmp_40),
                                    )
                                })
                            );
                            temporary!(
                                __tmp_41,
                                lang_Parser::expr(LvalueRef::bind(this), &raw mut __tmp_41, 3,)
                            );
                            make_unique_43(
                                &raw mut __tmp_37,
                                RvalueRef::bind(&mut __tmp_38),
                                RvalueRef::bind(&mut __tmp_39),
                                RvalueRef::bind(&mut __tmp_41),
                            )
                        })
                    )),
                )
            };
            return;
        }
        lang_Parser::primary(LvalueRef::bind(this), __return);
        return;
    }
    unsafe fn primary(
        this: LvalueRef<Self>,
        __return: *mut std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
    ) {
        let this = (this.as_ptr() as *mut lang_Parser);
        let mut t: lang_Token = (*this).cur_.clone();
        let _dtor_t = DestroyGuard::new(&raw mut t);
        lang_Parser::advance(LvalueRef::bind(this));
        switch!(match t.kind {
            __v if __v == lang_Tok_Num => {
                {
                    temporary!(__tmp_42: std_unique_ptr_lang_Num__std_default_delete_lang_Num__ = ZeroInitialization::zero_init());
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_7_2(
                        __return,
                        RvalueRef::bind(temporary!(
                            __tmp_42,
                            make_unique_44(&raw mut __tmp_42, LvalueRef::bind(&mut t.value),)
                        )),
                    )
                };
                return;
            }
            __v if __v == lang_Tok_Id => {
                {
                    if (((*this).cur_.kind) != (lang_Tok_LParen)) {
                        {
                            temporary!(__tmp_43: std_unique_ptr_lang_Var__std_default_delete_lang_Var__ = ZeroInitialization::zero_init());
                            std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_7_3(__return, RvalueRef::bind(temporary!(__tmp_43, make_unique_45 ( &raw mut __tmp_43 , LvalueRef ::bind ( & mut t . text ) , ) ) ))
                        };
                        return;
                    }
                    lang_Parser::advance(LvalueRef::bind(this));
                    object!(
                        args,
                        (CxxVector<std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__>),
                        |args| Constructor::construct((args), ())
                    );
                    if (((*this).cur_.kind) != (lang_Tok_RParen)) {
                        'loop_: while true {
                            {
                                temporary!(__tmp_44: std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ = ZeroInitialization::zero_init());
                                CxxVector::push_back(
                                    (&mut args).bind_lvalue(),
                                    (temporary!(
                                        __tmp_44,
                                        lang_Parser::expr(
                                            LvalueRef::bind(this),
                                            &raw mut __tmp_44,
                                            0,
                                        )
                                    ))
                                    .bind_rvalue(),
                                )
                            };
                            if (((*this).cur_.kind) != (lang_Tok_Comma)) {
                                break;
                            }
                            lang_Parser::advance(LvalueRef::bind(this));
                        }
                    }
                    if (((*this).cur_.kind) != (lang_Tok_RParen)) {
                        ::libcc2rs::throw_unsafe(
                            {
                                let __p: *mut lang_SyntaxError =
                                    Box::leak(Box::new(<lang_SyntaxError>::zero_init()));
                                {
                                    temporary!(__tmp_45: Vec<libc::c_char> = ZeroInitialization::zero_init());
                                    lang_SyntaxError::constructor_1(
                                        __p,
                                        LvalueRef::bind(temporary!(
                                            __tmp_45 = std::slice::from_raw_parts(
                                                (c"expected )".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| *(c"expected )".as_ptr())
                                                        .add(i)
                                                        != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()
                                        )),
                                        lang_Lexer::pos(LvalueRef::bind(&raw const (*this).lex_)),
                                    )
                                };
                                __p
                            },
                            "SyntaxError",
                            [
                                ("N4lang11SyntaxErrorE", |__p| Box::new(__p)),
                                ("St13runtime_error", |__p| {
                                    Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                                }),
                                ("St9exception", |__p| {
                                    Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                                }),
                            ],
                        );
                    }
                    lang_Parser::advance(LvalueRef::bind(this));
                    {
                        temporary!(__tmp_46: std_unique_ptr_lang_Call__std_default_delete_lang_Call__ = ZeroInitialization::zero_init());
                        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_7_4(
                            __return,
                            RvalueRef::bind(temporary!(
                                __tmp_46,
                                make_unique_46(
                                    &raw mut __tmp_46,
                                    LvalueRef::bind(&mut t.text),
                                    RvalueRef::bind(&mut args),
                                )
                            )),
                        )
                    };
                    return;
                }
            }
            __v if __v == lang_Tok_LParen => {
                {
                    object!(
                        e,
                        (std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__),
                        |e| lang_Parser::expr(LvalueRef::bind(this), e, 0,)
                    );
                    if (((*this).cur_.kind) != (lang_Tok_RParen)) {
                        ::libcc2rs::throw_unsafe(
                            {
                                let __p: *mut lang_SyntaxError =
                                    Box::leak(Box::new(<lang_SyntaxError>::zero_init()));
                                {
                                    temporary!(__tmp_47: Vec<libc::c_char> = ZeroInitialization::zero_init());
                                    lang_SyntaxError::constructor_1(
                                        __p,
                                        LvalueRef::bind(temporary!(
                                            __tmp_47 = std::slice::from_raw_parts(
                                                (c"expected )".as_ptr()),
                                                (0..)
                                                    .take_while(|&i| *(c"expected )".as_ptr())
                                                        .add(i)
                                                        != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()
                                        )),
                                        lang_Lexer::pos(LvalueRef::bind(&raw const (*this).lex_)),
                                    )
                                };
                                __p
                            },
                            "SyntaxError",
                            [
                                ("N4lang11SyntaxErrorE", |__p| Box::new(__p)),
                                ("St13runtime_error", |__p| {
                                    Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                                }),
                                ("St9exception", |__p| {
                                    Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                                }),
                            ],
                        );
                    }
                    lang_Parser::advance(LvalueRef::bind(this));
                    std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
                        __return,
                        RvalueRef::bind(&mut e),
                    );
                    return;
                }
            }
            _ => {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut lang_SyntaxError =
                            Box::leak(Box::new(<lang_SyntaxError>::zero_init()));
                        {
                            temporary!(__tmp_48: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            lang_SyntaxError::constructor_1(
                                __p,
                                LvalueRef::bind(temporary!(
                                    __tmp_48 = std::slice::from_raw_parts(
                                        (c"expected an expression".as_ptr()),
                                        (0..)
                                            .take_while(|&i| *(c"expected an expression".as_ptr())
                                                .add(i)
                                                != 0)
                                            .count()
                                            + 1
                                    )
                                    .to_vec()
                                )),
                                lang_Lexer::pos(LvalueRef::bind(&raw const (*this).lex_)),
                            )
                        };
                        __p
                    },
                    "SyntaxError",
                    [
                        ("N4lang11SyntaxErrorE", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new((base_ptr!(__p, __base) as *mut std_runtime_error))
                        }),
                        ("St9exception", |__p| {
                            Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                        }),
                    ],
                );
            }
        });
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<lang_Parser>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Parser);
        lang_Lexer::constructor_4(&raw mut (*this).lex_, RvalueRef::bind(&mut (*_a0).lex_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).lex_));
            }
        });
        lang_Token::constructor_3(&raw mut (*this).cur_, RvalueRef::bind(&mut (*_a0).cur_));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cur_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct lang_Eval { pub __base : lang_Visitor , pub env : *mut std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ , pub fns : std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ , pub out : f64 , }
impl lang_Eval {
    const __VTABLE_0: lang_Visitor_VTable = lang_Visitor_VTable {
        __type: TypeInfo::of::<lang_Eval>(c"N4lang4EvalE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, lang_Eval, __base) as *mut lang_Eval);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Eval>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Visitor>() {
                return (base_ptr!(__p, __base) as *mut lang_Visitor).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Eval, __base) as *mut lang_Eval);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Eval, __base) as *mut lang_Eval);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        visit_2: |__this, __a0| unsafe {
            lang_Eval::visit_3(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut lang_Visitor), lang_Eval, __base)
                        as *mut lang_Eval),
                ),
                __a0,
            )
        },
        visit_3: |__this, __a0| unsafe {
            lang_Eval::visit_4(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut lang_Visitor), lang_Eval, __base)
                        as *mut lang_Eval),
                ),
                __a0,
            )
        },
        visit_4: |__this, __a0| unsafe {
            lang_Eval::visit_5(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut lang_Visitor), lang_Eval, __base)
                        as *mut lang_Eval),
                ),
                __a0,
            )
        },
        visit_5: |__this, __a0| unsafe {
            lang_Eval::visit_6(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut lang_Visitor), lang_Eval, __base)
                        as *mut lang_Eval),
                ),
                __a0,
            )
        },
        visit_6: |__this, __a0| unsafe {
            lang_Eval::visit_7(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut lang_Visitor), lang_Eval, __base)
                        as *mut lang_Eval),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn visit_3_virtual(this: LvalueRef<lang_Eval>, __a0: LvalueRef<Const<lang_Num>>) {
        lang_Visitor::visit_2_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut lang_Eval), __base) as *mut lang_Visitor),
            ),
            __a0,
        )
    }
    pub unsafe fn visit_4_virtual(this: LvalueRef<lang_Eval>, __a0: LvalueRef<Const<lang_Var>>) {
        lang_Visitor::visit_3_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut lang_Eval), __base) as *mut lang_Visitor),
            ),
            __a0,
        )
    }
    pub unsafe fn visit_5_virtual(this: LvalueRef<lang_Eval>, __a0: LvalueRef<Const<lang_Bin>>) {
        lang_Visitor::visit_4_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut lang_Eval), __base) as *mut lang_Visitor),
            ),
            __a0,
        )
    }
    pub unsafe fn visit_6_virtual(this: LvalueRef<lang_Eval>, __a0: LvalueRef<Const<lang_Call>>) {
        lang_Visitor::visit_5_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut lang_Eval), __base) as *mut lang_Visitor),
            ),
            __a0,
        )
    }
    pub unsafe fn visit_7_virtual(this: LvalueRef<lang_Eval>, __a0: LvalueRef<Const<lang_Assign>>) {
        lang_Visitor::visit_6_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut lang_Eval), __base) as *mut lang_Visitor),
            ),
            __a0,
        )
    }
}
impl Upcast<lang_Visitor> for lang_Eval {
    unsafe fn upcast(__p: *mut lang_Eval) -> *mut lang_Visitor {
        (base_ptr!(__p, __base) as *mut lang_Visitor)
    }
}
impl Downcast<lang_Eval> for lang_Visitor {
    unsafe fn downcast(__p: *mut lang_Visitor) -> *mut lang_Eval {
        (derived_ptr!(__p, lang_Eval, __base) as *mut lang_Eval)
    }
}
impl Polymorphic for lang_Eval {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Eval) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut lang_Visitor);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Eval {
    unsafe fn delete_virtual(__p: *mut lang_Eval) {
        let __p = (base_ptr!(__p, __base) as *mut lang_Visitor);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Eval {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Eval>) {
        let __p = (this.as_ptr() as *mut lang_Eval);
        let __p = (base_ptr!(__p, __base) as *mut lang_Visitor);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Eval {
    pub unsafe fn constructor_1(
        this: *mut Self,
        e: LvalueRef<std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ >,
    ) {
        let e = (e.as_ptr() as *mut std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ );
        lang_Visitor::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Eval::__VTABLE_0));
        (&raw mut (*this).env).write(e);
        std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::constructor_1(&raw mut (*this).fns) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).fns));
            }
        });
        (&raw mut (*this).out).write(0_f64);
        {
            temporary!(__tmp_49: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_50: FnPtr<Generic> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_50 = lambda!(Generic, {}, |a: LvalueRef<Const<CxxVector<f64>>>| -> f64 {
                        let a = (a.as_ptr() as *const CxxVector<f64>);
                        let mut m: f64 = (*((throwing_vector_at_50(LvalueRef::bind(a), 0_usize))
                            .as_ptr() as *const f64));
                        {
                            let mut __begin1: RandomAccessIterator<f64> = (*a).begin();
                            let mut __end1: RandomAccessIterator<f64> = (*a).end();
                            'loop_: for _ in Iterator::new(
                                (&mut __begin1).bind_lvalue(),
                                (&mut __end1).bind_lvalue_const(),
                            ) {
                                let mut x: f64 = (*((Indirection::indirection(
                                    (&mut __begin1).bind_lvalue_const(),
                                ))
                                .as_ptr()
                                    as *const f64));
                                m = (*{
                                    let __a: *const _ = (&mut m);
                                    let __b: *const _ = (&mut x);
                                    if LessThanComparable::is_less(
                                        __a.bind_lvalue_const(),
                                        __b.bind_lvalue_const(),
                                    ) {
                                        __b
                                    } else {
                                        __a
                                    }
                                });
                            }
                        }
                        return m;
                    })
                );
                std_function_double__const_std_vector_double__std_allocator_double___ref__ :: operator_assign_10_class__lambda_at_program_expression_parser_cpp_214_18__0 ( LvalueRef::bind(&raw mut ( * ((( { temporary!(__tmp_49 = std::slice::from_raw_parts((c"max" .as_ptr() ), (0..).take_while(|&i| *(c"max" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ :: operator_index_4 ( LvalueRef::bind(&raw mut ( * this ) . fns ) , RvalueRef ::bind ( & mut __tmp_49 ) , ) } ) ).as_ptr() as *mut std_function_double__const_std_vector_double__std_allocator_double___ref__ ) ) ) , RvalueRef ::bind ( & mut __tmp_50 ) , )
            })
        };
        {
            temporary!(__tmp_51: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_52: FnPtr<Generic> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_52 = lambda!(Generic, {}, |a: LvalueRef<Const<CxxVector<f64>>>| -> f64 {
                        let a = (a.as_ptr() as *const CxxVector<f64>);
                        return (*((throwing_vector_at_50(LvalueRef::bind(a), 0_usize)).as_ptr()
                            as *const f64))
                            .sqrt();
                    })
                );
                std_function_double__const_std_vector_double__std_allocator_double___ref__ :: operator_assign_10_class__lambda_at_program_expression_parser_cpp_220_19__0 ( LvalueRef::bind(&raw mut ( * ((( { temporary!(__tmp_51 = std::slice::from_raw_parts((c"sqrt" .as_ptr() ), (0..).take_while(|&i| *(c"sqrt" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____ :: operator_index_4 ( LvalueRef::bind(&raw mut ( * this ) . fns ) , RvalueRef ::bind ( & mut __tmp_51 ) , ) } ) ).as_ptr() as *mut std_function_double__const_std_vector_double__std_allocator_double___ref__ ) ) ) , RvalueRef ::bind ( & mut __tmp_52 ) , )
            })
        };
    }
    pub unsafe fn eval(this: LvalueRef<Self>, e: LvalueRef<Const<lang_Expr>>) -> f64 {
        let this = (this.as_ptr() as *mut lang_Eval);
        let e = (e.as_ptr() as *const lang_Expr);
        lang_Expr::accept_virtual(
            LvalueRef::bind(&raw const (*e)),
            LvalueRef::bind(&mut (*this).__base),
        );
        return (*this).out;
    }
    pub unsafe fn visit_3(this: LvalueRef<Self>, n: LvalueRef<Const<lang_Num>>) {
        let this = (this.as_ptr() as *mut lang_Eval);
        let n = (n.as_ptr() as *const lang_Num);
        (*this).out = (*n).v;
    }
    pub unsafe fn visit_4(this: LvalueRef<Self>, v: LvalueRef<Const<lang_Var>>) {
        let this = (this.as_ptr() as *mut lang_Eval);
        let v = (v.as_ptr() as *const lang_Var);
        let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::find_54 ( LvalueRef::bind(&raw mut ( * ( * this ) . env ) . __base ) , LvalueRef ::bind ( & ( * v ) . n ) , ) ;
        if {
            temporary!(__tmp_53: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_  = & it ;
                temporary!(__tmp_53 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::end_21 ( LvalueRef::bind(&raw mut ( * ( * this ) . env ) . __base ) , ) );
                operator_eq_35(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_53))
            })
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_out_of_range =
                        Box::leak(Box::new(<std_out_of_range>::zero_init()));
                    {
                        temporary!(__tmp_54: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        std_out_of_range::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_54 = {
                                    let mut __s = ::std::slice::from_raw_parts(
                                        (c"undefined ".as_ptr()),
                                        libc::strlen((c"undefined ".as_ptr())),
                                    )
                                    .to_vec();
                                    __s.extend_from_slice((&(*v).n));
                                    __s
                                }
                            )),
                        )
                    };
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
        ( * this ) . out = (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ).1 ;
    }
    pub unsafe fn visit_5(this: LvalueRef<Self>, b: LvalueRef<Const<lang_Bin>>) {
        let this = (this.as_ptr() as *mut lang_Eval);
        let b = (b.as_ptr() as *const lang_Bin);
        let mut l: f64 = lang_Eval::eval(
            LvalueRef::bind(this),
            LvalueRef::bind(
                &(*((std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::operator_deref(
                    LvalueRef::bind(&raw const (*b).l),
                ))
                .as_ptr() as *mut lang_Expr)),
            ),
        );
        let mut r: f64 = lang_Eval::eval(
            LvalueRef::bind(this),
            LvalueRef::bind(
                &(*((std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::operator_deref(
                    LvalueRef::bind(&raw const (*b).r),
                ))
                .as_ptr() as *mut lang_Expr)),
            ),
        );
        switch!(match ((*b).op as i32) {
            __v if __v == (('+' as libc::c_char) as i32) => {
                (*this).out = ((l) + (r));
                break;
            }
            __v if __v == (('-' as libc::c_char) as i32) => {
                (*this).out = ((l) - (r));
                break;
            }
            __v if __v == (('*' as libc::c_char) as i32) => {
                (*this).out = ((l) * (r));
                break;
            }
            __v if __v == (('/' as libc::c_char) as i32) => {
                if ((r) == (0_f64)) {
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_domain_error =
                                Box::leak(Box::new(<std_domain_error>::zero_init()));
                            std_domain_error::constructor_2(__p, c"division by zero".as_ptr());
                            __p
                        },
                        "std::domain_error",
                        [
                            ("St12domain_error", |__p| Box::new(__p)),
                            ("St11logic_error", |__p| {
                                Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
                            }),
                            ("St9exception", |__p| {
                                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
                            }),
                        ],
                    );
                }
                (*this).out = ((l) / (r));
                break;
            }
            __v if __v == (('^' as libc::c_char) as i32) => {
                (*this).out = (l).powf((r));
            }
            _ => {}
        });
    }
    pub unsafe fn visit_6(this: LvalueRef<Self>, c: LvalueRef<Const<lang_Call>>) {
        let this = (this.as_ptr() as *mut lang_Eval);
        let c = (c.as_ptr() as *const lang_Call);
        object!(a, (CxxVector<f64>), |a| Constructor::construct((a), ()));
        throwing_vector_reserve_51(LvalueRef::bind(&mut a), ((*c).args).size());
        {
            let mut __begin2: RandomAccessIterator<
                std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
            > = ((*c).args).begin();
            let mut __end2: RandomAccessIterator<
                std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
            > = ((*c).args).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let x: *const std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ =
                    &(*((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                        as *const std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__));
                CxxVector::push_back((& mut a ).bind_lvalue(), (lang_Eval::eval ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_deref ( LvalueRef::bind(&raw const ( * x ) ) , ) ).as_ptr() as *mut lang_Expr ) ) ) , ) )) ;
            }
        }
        let mut f : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::find_54 ( LvalueRef::bind(&raw mut ( * this ) . fns . __base ) , LvalueRef ::bind ( & ( * c ) . f ) , ) ;
        if {
            temporary!(__tmp_55: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_  = & f ;
                temporary!(__tmp_55 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std___cpp2rust_key_of_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref______true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . fns . __base ) , ) );
                operator_eq_36(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_55))
            })
        } {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_out_of_range =
                        Box::leak(Box::new(<std_out_of_range>::zero_init()));
                    {
                        temporary!(__tmp_56: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        std_out_of_range::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_56 = {
                                    let mut __s = ::std::slice::from_raw_parts(
                                        (c"no function ".as_ptr()),
                                        libc::strlen((c"no function ".as_ptr())),
                                    )
                                    .to_vec();
                                    __s.extend_from_slice((&(*c).f));
                                    __s
                                }
                            )),
                        )
                    };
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
        ( * this ) . out = std_function_double__const_std_vector_double__std_allocator_double___ref__ :: operator_call ( LvalueRef::bind(&raw const (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ :: operator_arrow ( LvalueRef::bind(&raw const f ) , ) ) ).1 ) , LvalueRef ::bind ( & a ) , ) ;
    }
    pub unsafe fn visit_7(this: LvalueRef<Self>, a: LvalueRef<Const<lang_Assign>>) {
        let this = (this.as_ptr() as *mut lang_Eval);
        let a = (a.as_ptr() as *const lang_Assign);
        ( * ((std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ :: operator_index_3 ( LvalueRef::bind(&raw mut ( * ( * this ) . env ) ) , LvalueRef ::bind ( & ( * a ) . n ) , ) ).as_ptr() as *mut f64 ) ) = lang_Eval::eval ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_deref ( LvalueRef::bind(&raw const ( * a ) . e ) , ) ).as_ptr() as *mut lang_Expr ) ) ) , ) ;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<lang_Eval>>) {
        let _a0 = (_a0.as_ptr() as *const lang_Eval);
        lang_Visitor::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Eval::__VTABLE_0));
        (&raw mut (*this).env).write((*_a0).env);
        std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::constructor_3(&raw mut (*this).fns, LvalueRef::bind(& ( * _a0 ) . fns )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).fns));
            }
        });
        (&raw mut (*this).out).write((*_a0).out);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<lang_Eval>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Eval);
        lang_Visitor::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Eval::__VTABLE_0));
        (&raw mut (*this).env).write((*_a0).env);
        std_map_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref____std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____::constructor_4(&raw mut (*this).fns, RvalueRef::bind(& mut ( * _a0 ) . fns )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).fns));
            }
        });
        (&raw mut (*this).out).write((*_a0).out);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
pub struct lang_Printer {
    pub __base: lang_Visitor,
    pub os: Stream,
}
impl lang_Printer {
    const __VTABLE_0: lang_Visitor_VTable = lang_Visitor_VTable {
        __type: TypeInfo::of::<lang_Printer>(c"N4lang7PrinterE"),
        __cast: |__this, __type| unsafe {
            let __p = (derived_ptr!(__this, lang_Printer, __base) as *mut lang_Printer);
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Printer>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<lang_Visitor>() {
                return (base_ptr!(__p, __base) as *mut lang_Visitor).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Printer, __base) as *mut lang_Printer);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = (derived_ptr!(__this, lang_Printer, __base) as *mut lang_Printer);
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        visit_2: |__this, __a0| unsafe {
            lang_Printer::visit_1(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut lang_Visitor), lang_Printer, __base)
                        as *mut lang_Printer),
                ),
                __a0,
            )
        },
        visit_3: |__this, __a0| unsafe {
            lang_Printer::visit_2(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut lang_Visitor), lang_Printer, __base)
                        as *mut lang_Printer),
                ),
                __a0,
            )
        },
        visit_4: |__this, __a0| unsafe {
            lang_Printer::visit_3(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut lang_Visitor), lang_Printer, __base)
                        as *mut lang_Printer),
                ),
                __a0,
            )
        },
        visit_5: |__this, __a0| unsafe {
            lang_Printer::visit_4(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut lang_Visitor), lang_Printer, __base)
                        as *mut lang_Printer),
                ),
                __a0,
            )
        },
        visit_6: |__this, __a0| unsafe {
            lang_Printer::visit_5(
                LvalueRef::bind(
                    (derived_ptr!((__this.as_ptr() as *mut lang_Visitor), lang_Printer, __base)
                        as *mut lang_Printer),
                ),
                __a0,
            )
        },
    };
    pub unsafe fn visit_1_virtual(this: LvalueRef<lang_Printer>, __a0: LvalueRef<Const<lang_Num>>) {
        lang_Visitor::visit_2_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut lang_Printer), __base) as *mut lang_Visitor),
            ),
            __a0,
        )
    }
    pub unsafe fn visit_2_virtual(this: LvalueRef<lang_Printer>, __a0: LvalueRef<Const<lang_Var>>) {
        lang_Visitor::visit_3_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut lang_Printer), __base) as *mut lang_Visitor),
            ),
            __a0,
        )
    }
    pub unsafe fn visit_3_virtual(this: LvalueRef<lang_Printer>, __a0: LvalueRef<Const<lang_Bin>>) {
        lang_Visitor::visit_4_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut lang_Printer), __base) as *mut lang_Visitor),
            ),
            __a0,
        )
    }
    pub unsafe fn visit_4_virtual(
        this: LvalueRef<lang_Printer>,
        __a0: LvalueRef<Const<lang_Call>>,
    ) {
        lang_Visitor::visit_5_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut lang_Printer), __base) as *mut lang_Visitor),
            ),
            __a0,
        )
    }
    pub unsafe fn visit_5_virtual(
        this: LvalueRef<lang_Printer>,
        __a0: LvalueRef<Const<lang_Assign>>,
    ) {
        lang_Visitor::visit_6_virtual(
            LvalueRef::bind(
                (base_ptr!((this.as_ptr() as *mut lang_Printer), __base) as *mut lang_Visitor),
            ),
            __a0,
        )
    }
}
impl Upcast<lang_Visitor> for lang_Printer {
    unsafe fn upcast(__p: *mut lang_Printer) -> *mut lang_Visitor {
        (base_ptr!(__p, __base) as *mut lang_Visitor)
    }
}
impl Downcast<lang_Printer> for lang_Visitor {
    unsafe fn downcast(__p: *mut lang_Visitor) -> *mut lang_Printer {
        (derived_ptr!(__p, lang_Printer, __base) as *mut lang_Printer)
    }
}
impl Polymorphic for lang_Printer {
    unsafe fn dynamic_cast<__D: 'static>(__p: *mut lang_Printer) -> *mut __D {
        if __p.is_null() {
            return ::std::ptr::null_mut();
        }
        let __p = (base_ptr!(__p, __base) as *mut lang_Visitor);
        let __f = (*__p).__vptr.get().__cast;
        __f(__p, ::std::any::TypeId::of::<__D>()) as *mut __D
    }
}
impl lang_Printer {
    unsafe fn delete_virtual(__p: *mut lang_Printer) {
        let __p = (base_ptr!(__p, __base) as *mut lang_Visitor);
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl lang_Printer {
    unsafe fn destroy_virtual(this: LvalueRef<lang_Printer>) {
        let __p = (this.as_ptr() as *mut lang_Printer);
        let __p = (base_ptr!(__p, __base) as *mut lang_Visitor);
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl lang_Printer {
    pub unsafe fn visit_1(this: LvalueRef<Self>, n: LvalueRef<Const<lang_Num>>) {
        let this = (this.as_ptr() as *mut lang_Printer);
        let n = (n.as_ptr() as *const lang_Num);
        {
            ((*this).os).put(((*n).v));
        };
    }
    pub unsafe fn visit_2(this: LvalueRef<Self>, v: LvalueRef<Const<lang_Var>>) {
        let this = (this.as_ptr() as *mut lang_Printer);
        let v = (v.as_ptr() as *const lang_Var);
        {
            ((*this).os).put_str(&string_bytes((&(*v).n)));
        };
    }
    pub unsafe fn visit_3(this: LvalueRef<Self>, b: LvalueRef<Const<lang_Bin>>) {
        let this = (this.as_ptr() as *mut lang_Printer);
        let b = (b.as_ptr() as *const lang_Bin);
        {
            {
                {
                    ((*this).os).put(('(' as libc::c_char));
                };
                {
                    ((*this).os).put(((*b).op));
                }
            };
            {
                ((*this).os).put((' ' as libc::c_char));
            }
        };
        lang_Expr::accept_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_arrow ( LvalueRef::bind(&raw const ( * b ) . l ) , ) ) .cast_const() ) ) , LvalueRef ::bind ( & mut ( * this ) . __base ) , ) ;
        {
            ((*this).os).put((' ' as libc::c_char));
        };
        lang_Expr::accept_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_arrow ( LvalueRef::bind(&raw const ( * b ) . r ) , ) ) .cast_const() ) ) , LvalueRef ::bind ( & mut ( * this ) . __base ) , ) ;
        {
            ((*this).os).put((')' as libc::c_char));
        };
    }
    pub unsafe fn visit_4(this: LvalueRef<Self>, c: LvalueRef<Const<lang_Call>>) {
        let this = (this.as_ptr() as *mut lang_Printer);
        let c = (c.as_ptr() as *const lang_Call);
        {
            {
                ((*this).os).put_str(&string_bytes((&(*c).f)));
            };
            {
                ((*this).os).put(('[' as libc::c_char));
            }
        };
        let mut sep: *const libc::c_char = c"".as_ptr();
        {
            let mut __begin2: RandomAccessIterator<
                std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
            > = ((*c).args).begin();
            let mut __end2: RandomAccessIterator<
                std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__,
            > = ((*c).args).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let a: *const std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ =
                    &(*((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                        as *const std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__));
                {
                    ((*this).os).put_str(
                        ::std::ffi::CStr::from_ptr((sep) as *const libc::c_char).to_bytes(),
                    );
                };
                lang_Expr::accept_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_arrow ( LvalueRef::bind(&raw const ( * a ) ) , ) ) .cast_const() ) ) , LvalueRef ::bind ( & mut ( * this ) . __base ) , ) ;
                sep = c", ".as_ptr();
            }
        }
        {
            ((*this).os).put((']' as libc::c_char));
        };
    }
    pub unsafe fn visit_5(this: LvalueRef<Self>, a: LvalueRef<Const<lang_Assign>>) {
        let this = (this.as_ptr() as *mut lang_Printer);
        let a = (a.as_ptr() as *const lang_Assign);
        {
            {
                ((*this).os).put_str(&string_bytes((&(*a).n)));
            };
            {
                ((*this).os).put_str(
                    ::std::ffi::CStr::from_ptr((c" := ".as_ptr()) as *const libc::c_char)
                        .to_bytes(),
                );
            }
        };
        lang_Expr::accept_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_arrow ( LvalueRef::bind(&raw const ( * a ) . e ) , ) ) .cast_const() ) ) , LvalueRef ::bind ( & mut ( * this ) . __base ) , ) ;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<lang_Printer>) {
        let _a0 = (_a0.as_ptr() as *mut lang_Printer);
        lang_Visitor::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Printer::__VTABLE_0));
        (&raw mut (*this).os).write(((*_a0).os).take());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).os));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        lang_Visitor::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&lang_Printer::__VTABLE_0));
        (&raw mut (*this).os).write(Stream::from_bytes(Vec::new(), Stream::OUT));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).os));
            }
        });
    }
}
static mut p_49 : libcc2rs::LazyStatic < Box<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ > > = libcc2rs::LazyStatic ::new(|| unsafe { { let __static: Box<std_map_std_basic_string_char___int__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___int___ > = libcc2rs::take_static_value() ; libcc2rs::register_static_destructor(|| Destructible::destroy(ReferenceBinding::bind_lvalue(&mut **libcc2rs::LazyStatic::get(&raw mut p_49)))); __static } } ) ;
static p_49_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(env, (std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___ ), |env| { temporary!(__tmp_58: [ (Vec<libc::c_char>, f64) ; 1] = ZeroInitialization::zero_init());temporary!(__tmp_57: CxxInitializerList<(Vec<libc::c_char>, f64)> = ZeroInitialization::zero_init());std_map_std_basic_string_char___double__std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double___::constructor_11(env, ParameterObject::bind(temporary!(__tmp_57 = CxxInitializerList::new(((temporary!(__tmp_58 = [ ((std::slice::from_raw_parts((c"pi" .as_ptr() ), (0..).take_while(|&i| *(c"pi" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ), (3.14159_f64 )) , ] )  as *const (Vec<libc::c_char>, f64) )), 1) )) )  });
    {
        temporary!(__tmp_60: [ *const libc::c_char ; 11] = ZeroInitialization::zero_init());
        temporary!(__tmp_59: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*const libc::c_char> = temporary!(
            __tmp_59 = CxxInitializerList::new(
                (temporary!(
                    __tmp_60 = [
                        c"1 + 2 * 3".as_ptr(),
                        c"x = y = 2 ^ 3 ^ 2 / 4".as_ptr(),
                        c"max(x, 3, -y) - sqrt(16)".as_ptr(),
                        c"-(2 + pi) * 2".as_ptr(),
                        c"1 / (x - y)".as_ptr(),
                        c"foo + 1".as_ptr(),
                        c"bar(1)".as_ptr(),
                        c"3 $ 4".as_ptr(),
                        c"(1 + 2".as_ptr(),
                        c"4 = 5".as_ptr(),
                        c"max()".as_ptr(),
                    ]
                ) as *const *const libc::c_char),
                11
            )
        );
        let mut __begin1: *const *const libc::c_char = (*__range1).begin();
        let mut __end1: *const *const libc::c_char = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut line: Vec<libc::c_char> = {
                let mut __tmp_61 = { (*__begin1) };
                std::slice::from_raw_parts(
                    (__tmp_61),
                    (0..).take_while(|&i| *(__tmp_61).add(i) != 0).count() + 1,
                )
                .to_vec()
            };
            let _dtor_line = DestroyGuard::new(&raw mut line);
            {
                {
                    match (({
                        (*libcc2rs::cout_unsafe()).with_flags(Stream::LEFT, Stream::ADJUSTFIELD);
                        &raw mut (*libcc2rs::cout_unsafe())
                    } as *mut Stream),)
                    {
                        (__tmp_62,) => {
                            (*__tmp_62).put((SetWidth((26))));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&line)));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c" => ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                }
            };
            match ::libcc2rs::catch::<()>(
                &["N4lang11SyntaxErrorE", "St12out_of_range", "St9exception"],
                || unsafe {
                    object!(
                        e,
                        (std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__),
                        |e| {
                            temporary!(__tmp_63: lang_Parser = ZeroInitialization::zero_init());
                            lang_Parser::parse(
                                LvalueRef::bind(
                                    &mut (*(temporary!(
                                        __tmp_63,
                                        lang_Parser::constructor_1(
                                            &raw mut __tmp_63,
                                            LvalueRef::bind(&line)
                                        )
                                    ))),
                                ),
                                e,
                            )
                        }
                    );
                    object!(p, lang_Printer::constructor_1());
                    lang_Expr::accept_virtual ( LvalueRef::bind(&raw const ( * ( std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_arrow ( LvalueRef::bind(&raw const e ) , ) ) .cast_const() ) ) , LvalueRef ::bind ( & mut p . __base ) , ) ;
                    {
                        temporary!(__tmp_64: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            {
                                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                                    (&(*temporary!(
                                        __tmp_64 = bytes_to_string((p.os).contents().to_vec())
                                    ))),
                                ));
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put_str(
                                    ::std::ffi::CStr::from_ptr(
                                        (c" = ".as_ptr()) as *const libc::c_char,
                                    )
                                    .to_bytes(),
                                );
                            }
                        }
                    };
                    {
                        temporary!(__tmp_66: lang_Eval = ZeroInitialization::zero_init());
                        {
                            match (({
                                (*libcc2rs::cout_unsafe()).put((SetPrecision((6))));
                                &raw mut (*libcc2rs::cout_unsafe())
                            } as *mut Stream),)
                            {
                                (__tmp_65,) => {
                                    (( * __tmp_65 ) ).put((lang_Eval::eval ( LvalueRef::bind(&mut ( * (temporary!(__tmp_66, lang_Eval::constructor_1(&raw mut __tmp_66, LvalueRef::bind(& mut env )) ) ) ) ) , LvalueRef ::bind ( & ( * ((std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ :: operator_deref ( LvalueRef::bind(&raw const e ) , ) ).as_ptr() as *mut lang_Expr ) ) ) , ) ));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                            }
                        }
                    };
                    ::libcc2rs::Flow::Next
                },
            ) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    if let Some(__thrown) =
                        __caught.get::<*mut lang_SyntaxError>("N4lang11SyntaxErrorE")
                    {
                        let e: *const lang_SyntaxError = __thrown;
                        {
                            match (({
                                match (({
                                    (*libcc2rs::cout_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr(
                                            (c"syntax error: ".as_ptr()) as *const libc::c_char,
                                        )
                                        .to_bytes(),
                                    );
                                    &raw mut (*libcc2rs::cout_unsafe())
                                } as *mut Stream),)
                                {
                                    (__tmp_68,) => {
                                        (*__tmp_68).put_str(
                                            ::std::ffi::CStr::from_ptr(
                                                (std_runtime_error::what_virtual(LvalueRef::bind(
                                                    &raw const (*e).__base,
                                                )))
                                                    as *const libc::c_char,
                                            )
                                            .to_bytes(),
                                        );
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr(
                                            (c" [".as_ptr()) as *const libc::c_char,
                                        )
                                        .to_bytes(),
                                    );
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream),)
                            {
                                (__tmp_67,) => {
                                    (*__tmp_67).put(
                                        (lang_SyntaxError::at(LvalueRef::bind(&raw const (*e)))
                                            as u64),
                                    );
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put_str(
                                    ::std::ffi::CStr::from_ptr(
                                        (c"]\n".as_ptr()) as *const libc::c_char,
                                    )
                                    .to_bytes(),
                                );
                            }
                        };
                    } else if let Some(__thrown) =
                        __caught.get::<*mut std_out_of_range>("St12out_of_range")
                    {
                        let e: *const std_out_of_range = __thrown;
                        {
                            (*libcc2rs::cout_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr(
                                    (c"range\n".as_ptr()) as *const libc::c_char,
                                )
                                .to_bytes(),
                            );
                        };
                    } else if let Some(__thrown) =
                        __caught.get::<*mut std_exception>("St9exception")
                    {
                        let e: *const std_exception = __thrown;
                        {
                            match (({
                                (*libcc2rs::cout_unsafe()).put_str(
                                    ::std::ffi::CStr::from_ptr(
                                        (c"error: ".as_ptr()) as *const libc::c_char,
                                    )
                                    .to_bytes(),
                                );
                                &raw mut (*libcc2rs::cout_unsafe())
                            } as *mut Stream),)
                            {
                                (__tmp_69,) => {
                                    (*__tmp_69).put_str(
                                        ::std::ffi::CStr::from_ptr(
                                            (std_exception::what_virtual(LvalueRef::bind(
                                                &raw const (*e),
                                            )))
                                                as *const libc::c_char,
                                        )
                                        .to_bytes(),
                                    );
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
        }
    }
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::begin_18 ( LvalueRef::bind(&raw mut env . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___double___std___cpp2rust_key_of_map_std_basic_string_char___double___std_less_std_basic_string_char____std_allocator_std_pair_const_std_basic_string_char___double____true_::end_21 ( LvalueRef::bind(&raw mut env . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_  = & __begin1 ;
            operator_ne_37(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let __decomp_52 : *mut (Vec<libc::c_char>, f64) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, f64) ) ) ;
                let k: *const Vec<libc::c_char> = &mut *(*__decomp_52).get_mut::<0>();
                let v: *mut f64 = &mut *(*__decomp_52).get_mut::<1>();
                {
                    {
                        {
                            {
                                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*k))));
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(('=' as libc::c_char));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((*v));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((';' as libc::c_char));
                    }
                };
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    0
}
pub unsafe fn type_info_of_1(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        throwing___throw_bad_typeid_55();
    }
    {
        let mut node: *mut Node_53 = (*libcc2rs::LazyStatic::get(&raw mut first_54));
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
    (*libcc2rs::LazyStatic::get(&raw mut first_54)) = {
        let __p: *mut Node_53 = Box::leak(Box::new(<Node_53>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write((*libcc2rs::LazyStatic::get(&raw mut first_54)));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_54))).info);
}
pub unsafe fn throwing___throw_invalid_argument_56(mut what: *const libc::c_char) {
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
                Box::new((base_ptr!(__p, __base) as *mut std_logic_error))
            }),
            ("St9exception", |__p| {
                Box::new((base_ptr!(__p, __base.__base) as *mut std_exception))
            }),
        ],
    );
}
pub unsafe fn throwing___throw_out_of_range_58(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_typeid_55() {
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
pub unsafe fn throwing___throw_bad_function_call_0() {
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
pub unsafe fn stod_48(string: LvalueRef<Const<Vec<libc::c_char>>>, mut end: *mut usize) -> f64 {
    let string = (string.as_ptr() as *const Vec<libc::c_char>);
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = (*libcc2rs::cpp2rust_errno_unsafe());
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: f64 = libc::strtod((begin), (&mut after as *mut *mut libc::c_char));
    if (((after).cast_const()) == (begin)) {
        throwing___throw_invalid_argument_56(c"stod".as_ptr());
    }
    if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE)) {
        throwing___throw_out_of_range_58(c"stod".as_ptr());
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = ((((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize);
    }
    return value;
}
pub unsafe fn check_position_59(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut name: *const libc::c_char,
) {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    if ((pos) > ((*self_).len() - 1)) {
        {
            temporary!(__tmp_71: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_72: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_58(
                (*temporary!(
                    __tmp_70 = ({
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
                                            __tmp_71 = (pos as u64)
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
                                    __tmp_72 = (((*self_).len() - 1) as u64)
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
pub unsafe fn throwing_basic_string_substr_47(
    __return: *mut Vec<libc::c_char>,
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
) {
    let self_ = (self_.as_ptr() as *const Vec<libc::c_char>);
    check_position_59(LvalueRef::bind(self_), pos, c"substr".as_ptr());
    __return.write({
        let __range = (pos)..::std::cmp::min((pos).saturating_add((n)), (*self_).len() - 1);
        let mut __tmp1 = (&(*self_))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    });
    return;
}
pub unsafe fn throwing_vector_at_50(
    self_: LvalueRef<Const<CxxVector<f64>>>,
    mut n: usize,
) -> LvalueRef<Const<f64>> {
    let self_ = (self_.as_ptr() as *const CxxVector<f64>);
    if ((n) >= ((*self_).size())) {
        {
            temporary!(__tmp_74: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_75: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_73: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_58(
                (*temporary!(
                    __tmp_73 = ({
                        let mut __tmp2 = ({
                            let mut __s = ({
                                let mut __tmp2 = ({
                                    let mut __s = ::std::slice::from_raw_parts(
                                        (c"vector::_M_range_check: __n (which is ".as_ptr()),
                                        libc::strlen(
                                            (c"vector::_M_range_check: __n (which is ".as_ptr()),
                                        ),
                                    )
                                    .to_vec();
                                    __s.extend_from_slice(
                                        (&(*temporary!(
                                            __tmp_74 = (n as u64)
                                                .format_into(&mut std::fmt::NumBuffer::new())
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
                                    (c") >= this->size() (which is ".as_ptr()),
                                    (0..)
                                        .position(|i| {
                                            *(c") >= this->size() (which is ".as_ptr()).add(i) == 0
                                        })
                                        .unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            });
                            __s.append_chars(
                                (*temporary!(
                                    __tmp_75 = (((*self_).size()) as u64)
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
    return LvalueRef::bind(&(*(*self_).element((n))));
}
pub unsafe fn throwing_vector_reserve_51(self_: LvalueRef<CxxVector<f64>>, mut n: usize) {
    let self_ = (self_.as_ptr() as *mut CxxVector<f64>);
    if ((n) > ((*self_).max_size())) {
        throwing___throw_length_error_57(c"vector::reserve".as_ptr());
    }
    CxxVector::reserve((self_).bind_lvalue(), (n));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_53 {
    pub info: std_type_info,
    pub next: *mut Node_53,
}
static mut first_54: libcc2rs::LazyStatic<*mut Node_53> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, i32)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Vec<libc::c_char>, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, std_function_double__const_std_vector_double__std_allocator_double___ref__) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, f64)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, f64)> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Vec<libc::c_char>, f64))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_function_double__const_std_vector_double__std_allocator_double___ref__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_function_double__const_std_vector_double__std_allocator_double___ref__::constructor_3(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_function_double__const_std_vector_double__std_allocator_double___ref__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_function_double__const_std_vector_double__std_allocator_double___ref__::constructor_4(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_unique_ptr_lang_Expr__std_default_delete_lang_Expr__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___std_function_double__const_std_vector_double__std_allocator_double___ref_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___double___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl CopyAssignable for std_function_double__const_std_vector_double__std_allocator_double___ref__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_function_double__const_std_vector_double__std_allocator_double___ref__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_function_double__const_std_vector_double__std_allocator_double___ref__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_function_double__const_std_vector_double__std_allocator_double___ref__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_lang_Assign__std_default_delete_lang_Assign__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_lang_Bin__std_default_delete_lang_Bin__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_lang_Call__std_default_delete_lang_Call__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_lang_Call__std_default_delete_lang_Call__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_lang_Num__std_default_delete_lang_Num__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_lang_Num__std_default_delete_lang_Num__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_lang_Var__std_default_delete_lang_Var__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_lang_Var__std_default_delete_lang_Var__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
