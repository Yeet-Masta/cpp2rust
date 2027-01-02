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
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0);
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_index_t_0_ {
    __empty: EmptyObject,
}
pub static mut in_place_index_0: libcc2rs::LazyStatic<std_in_place_index_t_0_> =
    libcc2rs::LazyStatic::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___any_construct {
    __empty: EmptyObject,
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
    pub __destroy: unsafe fn(*mut std___any_value),
    pub clone: unsafe fn(LvalueRef<Const<std___any_value>>) -> *mut std___any_value,
    pub tag: unsafe fn(LvalueRef<Const<std___any_value>>) -> *const libc::c_char,
    pub type_: unsafe fn(LvalueRef<Const<std___any_value>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___any_value {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_value>(c"St11__any_value"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        tag: |__this| pure_virtual_call(),
        type_: |__this| pure_virtual_call(),
    };
    pub unsafe fn clone_virtual(this: LvalueRef<Const<std___any_value>>) -> *mut std___any_value {
        let __f = (*(this.as_ptr() as *const std___any_value))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn tag_virtual(this: LvalueRef<Const<std___any_value>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std___any_value))
            .__vptr
            .get()
            .tag;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___any_value>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___any_value))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___any_value {
    unsafe fn delete_virtual(__p: *mut std___any_value) {
        let __p = __p as *mut std___any_value;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___any_value {
    unsafe fn destroy_virtual(this: LvalueRef<std___any_value>) {
        let __p = this.as_ptr() as *mut std___any_value;
        let __p = __p as *mut std___any_value;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___any_value {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std___any_value>>) {
        let _a0 = _a0.as_ptr() as *const std___any_value;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
}
impl Destructible for std___any_value {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___any_value;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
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
        let other = other.as_ptr() as *const std_any;
        (&raw mut (*this).value_).write(if ((*other).value_).is_null() {
            std::ptr::null_mut()
        } else {
            std___any_value::clone_virtual(LvalueRef::bind(
                &raw const (*((*other).value_).cast_const()),
            ))
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_any>) {
        let other = other.as_ptr() as *mut std_any;
        (&raw mut (*this).value_).write((*other).value_);
        (*other).value_ = std::ptr::null_mut();
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_any;
        {
            let __p = (*this).value_;
            if !__p.is_null() {
                let __p = __p as *mut std___any_value;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
        (*this).value_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_any>) {
        let this = this.as_ptr() as *mut std_any;
        let other = other.as_ptr() as *mut std_any;
        let mut value: *mut std___any_value = (*this).value_;
        (*this).value_ = (*other).value_;
        (*other).value_ = value;
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_any;
        return !(((*this).value_).is_null());
    }
    pub unsafe fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.as_ptr() as *const std_any;
        return LvalueRef::bind(if ((*this).value_).is_null() {
            (type_info_of_1(c"v".as_ptr())).as_ptr() as *const std_type_info
        } else {
            (std___any_value::type__virtual(LvalueRef::bind(
                &raw const (*((*this).value_).cast_const()),
            )))
            .as_ptr() as *const std_type_info
        });
    }
}
impl Destructible for std_any {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_any;
        std_any::reset(LvalueRef::bind(this));
    }
}
impl CopyAssignable for std_any {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_any>>,
    ) -> LvalueRef<std_any> {
        let this = this.as_ptr() as *mut std_any;
        let other = other.as_ptr() as *const std_any;
        object!(copy, std_any::constructor_2(LvalueRef::bind(other)));
        std_any::swap(LvalueRef::bind(this), LvalueRef::bind(&mut copy));
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_any {
    unsafe fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_any>) -> LvalueRef<std_any> {
        let this = this.as_ptr() as *mut std_any;
        let other = other.as_ptr() as *mut std_any;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_2 {
    pub __low: u32,
    pub __high: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union __atomic_wide_counter {
    pub __value64: u64,
    pub __value32: anon_2,
}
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
pub struct __pthread_cond_s {
    pub __wseq: __atomic_wide_counter,
    pub __g1_start: __atomic_wide_counter,
    pub __g_refs: [u32; 2],
    pub __g_size: [u32; 2],
    pub __g1_orig_size: u32,
    pub __wrefs: u32,
    pub __g_signals: [u32; 2],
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_int_ {
    __empty: EmptyObject,
}
impl std_equal_to_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) == (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: EmptyObject,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) < (*b);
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__char__int__char_ {
    pub __base: std___cpp2rust_tuple_elements_1__int__char_,
    pub element: libc::c_char,
}
impl std___cpp2rust_tuple_elements_0__char__int__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_0__char__int__char_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_0__char__int__char_ {
                __base: <std___cpp2rust_tuple_elements_1__int__char_>::default(),
                element: (0 as libc::c_char),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int__char_ {
    pub __base: std___cpp2rust_tuple_elements_2__char_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1__int__char_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_1__int__char_ {
                __base: <std___cpp2rust_tuple_elements_2__char_>::default(),
                element: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__char_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_3_>,
    pub element: libc::c_char,
}
impl std___cpp2rust_tuple_elements_2__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2__char_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2__char_ {
                __base: EmptyBase::new(<std___cpp2rust_tuple_elements_3_>::default()),
                element: (0 as libc::c_char),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_3_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_3_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_3_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char___int_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    pub element: Vec<libc::c_char>,
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char___int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_1__int_>::default());
        (&raw mut (*this).element).write(vec![0]);
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char___int_>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char___int_;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write(std::mem::replace(&mut (*_a0).element, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_2_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1__int_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_1__int_ {
                __base: EmptyBase::new(<std___cpp2rust_tuple_elements_2_>::default()),
                element: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_2_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char___int_>,
) -> LvalueRef<Vec<libc::c_char>> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__std_basic_string_char___int_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_6(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__int_;
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_7(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_basic_string_char___int_>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let elements =
        elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std_basic_string_char___int_;
    return LvalueRef::bind(&(*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_char__int__char_ {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).__elements)
            .write(<std___cpp2rust_tuple_elements_0__char__int__char_>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_char__int__char__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_char__int__char_ {
    pub __elements: std___cpp2rust_tuple_elements_0__char__int__char_,
}
impl std_tuple_std_basic_string_char___int_ {
    pub unsafe fn construct(this: *mut Self) {
        std___cpp2rust_tuple_elements_0__std_basic_string_char___int_::constructor_1(
            &raw mut (*this).__elements,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_std_basic_string_char___int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible)]
pub struct std_tuple_std_basic_string_char___int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__std_basic_string_char___int_,
}
impl std_tuple_std_basic_string_char___int_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_std_basic_string_char___int_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_tuple_std_basic_string_char___int_;
        std___cpp2rust_tuple_elements_0__std_basic_string_char___int_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
    unsafe fn __assign_28_class_std_basic_string_char__int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_std_basic_string_char___int_>>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_std_basic_string_char___int_;
        let other = other.as_ptr() as *const std_tuple_std_basic_string_char___int_;
        {
            match (
                ((__cpp2rust_element_7(LvalueRef::bind(&(*other).__elements))).as_ptr()
                    as *const Vec<libc::c_char>) as *const Vec<libc::c_char>,
                ((__cpp2rust_element_5(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
            ) {
                (__tmp_0, __tmp_1) => {
                    (*__tmp_1) = (*__tmp_0).clone();
                }
            };
            (*((__cpp2rust_element_4(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                *((__cpp2rust_element_6(LvalueRef::bind(&(*other).__elements.__base))).as_ptr()
                    as *const i32)
        };
    }
    unsafe fn __assign_moved_30_class_std_basic_string_char__int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_std_basic_string_char___int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_ptr() as *mut std_tuple_std_basic_string_char___int_;
        let other = other.as_ptr() as *mut std_tuple_std_basic_string_char___int_;
        {
            match (
                ((__cpp2rust_element_5(LvalueRef::bind(&mut (*other).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
                ((__cpp2rust_element_5(LvalueRef::bind(&mut (*this).__elements))).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
            ) {
                (__tmp_2, __tmp_3) => {
                    (*__tmp_3) = std::mem::replace(&mut (*__tmp_2), vec![0]);
                }
            };
            (*((__cpp2rust_element_4(LvalueRef::bind(&mut (*this).__elements.__base))).as_ptr()
                as *mut i32)) =
                *((__cpp2rust_element_4(LvalueRef::bind(&mut (*other).__elements.__base))).as_ptr()
                    as *mut i32)
        };
    }
}
impl CopyAssignable for std_tuple_std_basic_string_char___int_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_std_basic_string_char___int_>>,
    ) -> LvalueRef<std_tuple_std_basic_string_char___int_> {
        let this = this.as_ptr() as *mut std_tuple_std_basic_string_char___int_;
        let other = other.as_ptr() as *const std_tuple_std_basic_string_char___int_;
        std_tuple_std_basic_string_char___int_::__assign_28_class_std_basic_string_char__int_0_1(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
            <std___cpp2rust_indices_0__1_>::default(),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_tuple_std_basic_string_char___int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_std_basic_string_char___int_>,
    ) -> LvalueRef<std_tuple_std_basic_string_char___int_> {
        let this = this.as_ptr() as *mut std_tuple_std_basic_string_char___int_;
        let other = other.as_ptr() as *mut std_tuple_std_basic_string_char___int_;
        std_tuple_std_basic_string_char___int_::__assign_moved_30_class_std_basic_string_char__int_0_1 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , <std___cpp2rust_indices_0__1_ >::default() , ) ;
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: LvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: LvalueRef<Const<(i32, i32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *const (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    args: RvalueRef<(i32, i32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_pair_const_int__int__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return Box::leak(Box::new(*args)) as *mut i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_15(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return Box::leak(Box::new(*args)) as *mut i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_18(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return __cpp2rust_new_node_14(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_19(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return __cpp2rust_new_node_15(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_20(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_21(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_tree_node_int_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_22(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_int__int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_23(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut i32,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_list_node_int_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_25(
    __return: *mut CxxAllocator<(i32, i32)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_26(
    __return: *mut CxxAllocator<i32>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_27(
    __return: *mut CxxAllocator<i32>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_28(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_29(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_30(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_31(
    a: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i32)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_32(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_33(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_34(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<CxxAllocator<(i32, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_35(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_36(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_37(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_replaces_allocator_38(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_39(
    allocator: LvalueRef<CxxAllocator<(i32, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_40(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *const CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_41(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *const CxxAllocator<i32>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_int_ {
    __empty: EmptyObject,
}
impl std_hash_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.as_ptr() as *const std_hash_int_;
        return value as usize;
    }
}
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
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    data_: *const i32,
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const i32, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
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
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_44: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { -1_i32 as usize });
pub type anon_45 = usize;
pub const anon_45___local: anon_45 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            temporary!(__tmp_4: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(this, LvalueRef::bind(temporary!(__tmp_4, __cpp2rust_copied_27 ( &raw mut __tmp_4 , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ) ))
        };
        {
            let __object = this;
            let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _n: usize = (*other).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let other = other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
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
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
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
        return if ((*this).capacity_) > (anon_45___local as usize) {
            (*this).capacity_
        } else {
            anon_45___local as usize
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
            LvalueRef::bind(this),
            0_usize,
        );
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
    pub unsafe fn assign_72(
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
        return LvalueRef::bind(if ((this).cast_const()) == (other) {
            &mut (*this)
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
        } else {
            (  { let __object = this ; let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
        });
    }
    pub unsafe fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (this) != (other) {
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_takes_memory_33(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocated: *mut i32 = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                };
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind(this ) , ) ;
                {
                    let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_36(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                {
                    let __object = this;
                    let _chars: *const i32  = ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) .cast_const() ;
                    let _n: usize = (*other).size_;
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(__object) , _chars , _n , )
                };
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear(
                    LvalueRef::bind(&raw mut (*other)),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_74(
        this: LvalueRef<Self>,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let _n: usize  = ( * this ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this ) , 0_usize , _n , chars , n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::erase".as_ptr(),
        );
        n = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if (n) != (0_usize) {
            {
                let _to: *mut i32 = (*this).data_.offset((pos) as isize);
                let _from: *const i32 =
                    ((*this).data_.offset((pos) as isize).offset((n) as isize)).cast_const();
                let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    _to, _from, _n,
                )
            };
            {
                let _n: usize = ((*this).size_).wrapping_sub(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const i32,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::replace".as_ptr(),
        );
        n = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if (chars_n) == (0_usize) {
            return LvalueRef ::bind (  (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase ( LvalueRef::bind(this ) , pos , n , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
        }
        let mut size: usize = (((*this).size_).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if (size) > ((*this).capacity_) {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , size , )
        } else {
            (*this).capacity_
        };
        let mut replaced: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
            replaced,
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114(
                LvalueRef::bind(this),
            ))
            .cast_const(),
            pos,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
            replaced.offset((pos) as isize),
            chars,
            chars_n,
        );
        {
            let _to: *mut i32 = replaced.offset((pos) as isize).offset((chars_n) as isize);
            let _from: *const i32  = ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) ) .cast_const() ;
            let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                _to, _from, _n,
            )
        };
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).capacity_ = capacity;
        (*this).data_ = replaced;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
            LvalueRef::bind(this),
            size,
        );
        return LvalueRef::bind(&mut (*this));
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
    pub unsafe fn data_114(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
        );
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
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (pos) > ((*this).size_) {
            std::process::abort();
        }
    }
    unsafe fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if (n) < (((*this).size_).wrapping_sub(pos)) {
            n
        } else {
            ((*this).size_).wrapping_sub(pos)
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
                (0..(n).wrapping_add(1_usize))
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
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if {
            let _a: *const CxxAllocator<i32> = &(*this).allocator_;
            let _b: *const CxxAllocator<i32> = &(*other).allocator_;
            __cpp2rust_same_allocator_30(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            (*this).data_ = (*other).data_;
            (*this).size_ = (*other).size_;
            (*this).capacity_ = (*other).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
                LvalueRef::bind(&raw mut (*other)),
            );
        } else {
            {
                let __object = this;
                let _chars: *const i32  = ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) .cast_const() ;
                let _n: usize = (*other).size_;
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , )
            };
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear(
                LvalueRef::bind(&raw mut (*other)),
            );
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if   ( n ) > ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_45___local as usize))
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
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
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
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn copy_assign(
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
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_37(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocated: *mut i32 = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                };
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind(this ) , ) ;
            }
            ({
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_copy_allocator_41(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
        }
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_72(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_73(
                LvalueRef::bind(this),
                RvalueRef::bind(other),
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.as_ptr() as *const std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_ptr() as *mut std_logic_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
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
#[derive(TypeTraits, CppRecord, Destructible)]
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
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) != (other);
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) < (other);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
            LvalueRef::bind((generic_category_46()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_46()).as_ptr() as *const std_error_category),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
            LvalueRef::bind((system_category_47()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_47()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_48(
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
            temporary!(__tmp_5: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_5 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_48(LvalueRef::bind(&mut __tmp_5), LvalueRef::bind(condition))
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
#[derive(TypeTraits, CppRecord, Destructible)]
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
            let mut __tmp_6 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_6,
                (0..).take_while(|&i| *(__tmp_6).add(i) != 0).count() + 1,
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
#[derive(TypeTraits, CppRecord, Destructible)]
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
            let mut __tmp_7 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_7,
                (0..).take_while(|&i| *(__tmp_7).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_46()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_46() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_49);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_49)).__base);
}
pub unsafe fn system_category_47() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_50);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_50)).__base);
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
            temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_8,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_8,)
                )),
            )
        };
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
            temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_9 = {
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
                                __tmp_10,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_10,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_11 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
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
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        {
            temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_12 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_system_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.as_ptr() as *const std_system_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_ptr() as *mut std_system_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_49: libcc2rs::LazyStatic<std___cpp2rust_generic_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_49,
                )))
            });
            __static
        }
    });
static mut category_50: libcc2rs::LazyStatic<std___cpp2rust_system_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_50,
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
pub struct std_complex_float_ {
    re_: f32,
    im_: f32,
}
impl std_complex_float_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        re: LvalueRef<Const<f32>>,
        im: LvalueRef<Const<f32>>,
    ) {
        let re = re.as_ptr() as *const f32;
        let im = im.as_ptr() as *const f32;
        (&raw mut (*this).re_).write(*re);
        (&raw mut (*this).im_).write(*im);
    }
    pub unsafe fn real_4(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.as_ptr() as *const std_complex_float_;
        return (*this).re_;
    }
    pub unsafe fn imag_5(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.as_ptr() as *const std_complex_float_;
        return (*this).im_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_int_ {
    pub unsafe fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const i32;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__int_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i32)>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const (i32, i32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_pair_const_int__int__,
    pub __allocator_: *mut CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_20 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub __node_: *mut std___cpp2rust_tree_node_int_,
    pub __allocator_: *mut CxxAllocator<i32>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        (&raw mut (*this).__node_).write((*other).__node_);
        (&raw mut (*this).__allocator_).write((*other).__allocator_);
        (*other).__node_ = std::ptr::null_mut();
        (*other).__allocator_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let mut node: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
        (*this).__node_ = (*other).__node_;
        (*other).__node_ = node;
        let mut allocator: *mut CxxAllocator<i32> = (*this).__allocator_;
        (*this).__allocator_ = (*other).__allocator_;
        (*other).__allocator_ = allocator;
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind(other )));
        if (this) != (other) {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        if !(((*this).__node_).is_null()) {
            {
                let _allocator: *const CxxAllocator<i32> = &(*(*this).__allocator_);
                let _object: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
                __cpp2rust_delete_21(LvalueRef::bind(_allocator), _object)
            };
        }
        {
            let __p = (*this).__allocator_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: std::ptr::null_mut(),
                __allocator_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_int__int__,
    pub __allocator_: *mut CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = ( * this ) . __node_ ; __cpp2rust_delete_22 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    pub position: std___cpp2rust_tree_iterator_int__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut i32,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__false_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__true_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut i32,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__true_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_ne_51(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_52(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return ((*a).__position_) != ((*b).__position_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_int__std_allocator_int__ {
    slots_: *mut *mut i32,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = other.as_ptr() as *const std_deque_int__std_allocator_int__;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_26(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        {
            let __object = this;
            let _first: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*other)));
            let _last: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*other)));
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(__object) , _first , _last , )
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) {
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        (&raw mut (*this).slots_).write((*other).slots_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).first_).write((*other).first_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).slots_ = std::ptr::null_mut();
        (*other).capacity_ = 0_usize;
        (*other).first_ = 0_usize;
        (*other).size_ = 0_usize;
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return std_deque_int__std_allocator_int__::__iterator(
            LvalueRef::bind((this).cast_const()),
            0_usize,
        );
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return std_deque_int__std_allocator_int__::__const_iterator(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return {
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        };
    }
    pub unsafe fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__const_iterator(LvalueRef::bind(this), _index)
        };
    }
    pub unsafe fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let value = value.as_ptr() as *const i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let value = value.as_ptr() as *mut i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_int(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        (*this).size_.prefix_dec();
        {
            let _value: *mut i32 = *(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            );
            std_deque_int__std_allocator_int__::__delete(LvalueRef::bind(this), _value)
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        {
            let _value: *mut i32 = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_int__std_allocator_int__::__delete(LvalueRef::bind(this), _value)
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        __cpp2rust_delete_23(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __swap(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        swap(
            (&mut (*this).slots_).bind_lvalue(),
            (&mut (*other).slots_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
    }
    unsafe fn __take(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if {
            let _a: *const CxxAllocator<i32> = &(*this).allocator_;
            let _b: *const CxxAllocator<i32> = &(*other).allocator_;
            __cpp2rust_same_allocator_29(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            std_deque_int__std_allocator_int__::__swap(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            {
                let mut position: std___cpp2rust_deque_iterator_int__false_ =
                    std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                        &raw mut (*other),
                    ));
                'loop_: while {
                    temporary!(__tmp_13: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
                    {
                        let _a: *const std___cpp2rust_deque_iterator_int__false_ = &position;
                        temporary!(
                            __tmp_13 = std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(
                                &raw mut (*other)
                            ),)
                        );
                        operator_ne_52(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_13))
                    }
                } {
                    'for_body: {
                        std_deque_int__std_allocator_int__::push_back_46(
                            LvalueRef::bind(this),
                            RvalueRef::bind(
                                &mut (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                                    LvalueRef::bind(&raw const position),
                                ))
                                .as_ptr() as *mut i32)),
                            ),
                        );
                    }
                    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
                        &raw mut position,
                    ));
                }
            }
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(&raw mut (*other)));
        }
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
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
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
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
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn assign_15_class_std___cpp2rust_deque_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let mut assigned: usize = 0_usize;
        'loop_: while ((assigned) < ((*this).size_))
            && ({
                let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
                operator_ne_51(LvalueRef::bind(_a), LvalueRef::bind(&last))
            })
        {
            (*((std_deque_int__std_allocator_int__::operator_index_37(
                LvalueRef::bind(&raw mut (*this)),
                assigned,
            ))
            .as_ptr() as *mut i32)) = *((std___cpp2rust_deque_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const first),
            ))
            .as_ptr() as *const i32);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
        'loop_: while ((*this).size_) > (assigned) {
            std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this));
        }
        std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this ) , first , last , ) ;
    }
    unsafe fn __new_63_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_element_18(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *mut i32;
        return __cpp2rust_new_element_19(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while {
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
            operator_ne_51(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            std_deque_int__std_allocator_int__::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                        &raw const first,
                    )))
                    .as_ptr() as *const i32)),
                ),
            );
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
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
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *const std_deque_int__std_allocator_int__;
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_38(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
            }
            ({
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_copy_allocator_40(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            {
                let __object = this;
                let _first: std___cpp2rust_deque_iterator_int__true_ =
                    std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_deque_iterator_int__true_ =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(
                        &raw const (*other),
                    ));
                std_deque_int__std_allocator_int__::assign_15_class_std___cpp2rust_deque_iterator_int__true__0 ( LvalueRef::bind(__object) , _first , _last , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if (this) != (other) {
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_takes_memory_32(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_35(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                std_deque_int__std_allocator_int__::__swap(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_deque_int__std_allocator_int__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_void____ {
    callable_: *mut std___cpp2rust_callable_base_void_,
}
impl std_function_void____ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_function_void____>>) {
        let other = other.as_ptr() as *const std_function_void____;
        (&raw mut (*this).callable_).write(std::ptr::null_mut());
        if !(((*other).callable_).is_null()) {
            (*this).callable_ = std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
                &raw const (*((*other).callable_).cast_const()),
            ));
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_function_void____>) {
        let other = other.as_ptr() as *mut std_function_void____;
        (&raw mut (*this).callable_).write((*other).callable_);
        (*other).callable_ = std::ptr::null_mut();
    }
}
impl Destructible for std_function_void____ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_void____;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_void_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl CopyAssignable for std_function_void____ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_function_void____>>,
    ) -> LvalueRef<std_function_void____> {
        let this = this.as_ptr() as *mut std_function_void____;
        let other = other.as_ptr() as *const std_function_void____;
        if ((this).cast_const()) != (other) {
            let mut callable: *mut std___cpp2rust_callable_base_void_ =
                if ((*other).callable_).is_null() {
                    std::ptr::null_mut()
                } else {
                    std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
                        &raw const (*((*other).callable_).cast_const()),
                    ))
                };
            {
                let __p = (*this).callable_;
                if !__p.is_null() {
                    let __p = __p as *mut std___cpp2rust_callable_base_void_;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).callable_ = callable;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_function_void____ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_function_void____>,
    ) -> LvalueRef<std_function_void____> {
        let this = this.as_ptr() as *mut std_function_void____;
        let other = other.as_ptr() as *mut std_function_void____;
        if (this) != (other) {
            {
                let __p = (*this).callable_;
                if !__p.is_null() {
                    let __p = __p as *mut std___cpp2rust_callable_base_void_;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).callable_ = (*other).callable_;
            (*other).callable_ = std::ptr::null_mut();
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_function_void____ {
    fn default() -> Self {
        unsafe {
            std_function_void____ {
                callable_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_void__int_ptr__ {
    callable_: *mut std___cpp2rust_callable_base_void__int_ptr_,
}
impl std_function_void__int_ptr__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<Const<std_function_void__int_ptr__>>,
    ) {
        let other = other.as_ptr() as *const std_function_void__int_ptr__;
        (&raw mut (*this).callable_).write(std::ptr::null_mut());
        if !(((*other).callable_).is_null()) {
            (*this).callable_ = std___cpp2rust_callable_base_void__int_ptr_::clone_virtual(
                LvalueRef::bind(&raw const (*((*other).callable_).cast_const())),
            );
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_function_void__int_ptr__>) {
        let other = other.as_ptr() as *mut std_function_void__int_ptr__;
        (&raw mut (*this).callable_).write((*other).callable_);
        (*other).callable_ = std::ptr::null_mut();
    }
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut args: *mut i32) {
        let this = this.as_ptr() as *const std_function_void__int_ptr__;
        if ((*this).callable_).is_null() {
            std::process::abort();
        }
        std___cpp2rust_callable_base_void__int_ptr_::call_virtual(
            LvalueRef::bind(&raw mut (*(*this).callable_)),
            args,
        );
        return;
    }
}
impl Destructible for std_function_void__int_ptr__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_function_void__int_ptr__;
        {
            let __p = (*this).callable_;
            if !__p.is_null() {
                let __p = __p as *mut std___cpp2rust_callable_base_void__int_ptr_;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
}
impl CopyAssignable for std_function_void__int_ptr__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_function_void__int_ptr__>>,
    ) -> LvalueRef<std_function_void__int_ptr__> {
        let this = this.as_ptr() as *mut std_function_void__int_ptr__;
        let other = other.as_ptr() as *const std_function_void__int_ptr__;
        if ((this).cast_const()) != (other) {
            let mut callable: *mut std___cpp2rust_callable_base_void__int_ptr_ =
                if ((*other).callable_).is_null() {
                    std::ptr::null_mut()
                } else {
                    std___cpp2rust_callable_base_void__int_ptr_::clone_virtual(LvalueRef::bind(
                        &raw const (*((*other).callable_).cast_const()),
                    ))
                };
            {
                let __p = (*this).callable_;
                if !__p.is_null() {
                    let __p = __p as *mut std___cpp2rust_callable_base_void__int_ptr_;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).callable_ = callable;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_function_void__int_ptr__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_function_void__int_ptr__>,
    ) -> LvalueRef<std_function_void__int_ptr__> {
        let this = this.as_ptr() as *mut std_function_void__int_ptr__;
        let other = other.as_ptr() as *mut std_function_void__int_ptr__;
        if (this) != (other) {
            {
                let __p = (*this).callable_;
                if !__p.is_null() {
                    let __p = __p as *mut std___cpp2rust_callable_base_void__int_ptr_;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
            (*this).callable_ = (*other).callable_;
            (*other).callable_ = std::ptr::null_mut();
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_function_void__int_ptr__ {
    fn default() -> Self {
        unsafe {
            std_function_void__int_ptr__ {
                callable_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_void_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__VTable>,
}
pub struct std___cpp2rust_callable_base_void__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_void_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_void_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_void_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_void_>),
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> *mut std___cpp2rust_callable_base_void_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void_>(
                c"St24__cpp2rust_callable_baseIvJEE",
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
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_void_))
            .__vptr
            .get()
            .call;
        __f(this)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> *mut std___cpp2rust_callable_base_void_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_void_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_void_) {
        let __p = __p as *mut std___cpp2rust_callable_base_void_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_void_;
        let __p = __p as *mut std___cpp2rust_callable_base_void_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_void_;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_void_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_void_;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_void__int_ptr_ {
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__int_ptr__VTable>,
}
pub struct std___cpp2rust_callable_base_void__int_ptr__VTable {
    pub __type: TypeInfo,
    pub __cast:
        unsafe fn(*mut std___cpp2rust_callable_base_void__int_ptr_, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_void__int_ptr_),
    pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_void__int_ptr_),
    pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_void__int_ptr_>, *mut i32),
    pub clone: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__int_ptr_>>,
    ) -> *mut std___cpp2rust_callable_base_void__int_ptr_,
    pub type_: unsafe fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__int_ptr_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void__int_ptr_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__int_ptr__VTable =
        std___cpp2rust_callable_base_void__int_ptr__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void__int_ptr_>(
                c"St24__cpp2rust_callable_baseIvJPiEE",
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
        this: LvalueRef<std___cpp2rust_callable_base_void__int_ptr_>,
        __a0: *mut i32,
    ) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_void__int_ptr_))
            .__vptr
            .get()
            .call;
        __f(this, __a0)
    }
    pub unsafe fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__int_ptr_>>,
    ) -> *mut std___cpp2rust_callable_base_void__int_ptr_ {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void__int_ptr_))
            .__vptr
            .get()
            .clone;
        __f(this)
    }
    pub unsafe fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__int_ptr_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_void__int_ptr_))
            .__vptr
            .get()
            .type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_void__int_ptr_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_void__int_ptr_) {
        let __p = __p as *mut std___cpp2rust_callable_base_void__int_ptr_;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__int_ptr_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void__int_ptr_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_callable_base_void__int_ptr_;
        let __p = __p as *mut std___cpp2rust_callable_base_void__int_ptr_;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__int_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__int_ptr_::__VTABLE_0,
        ));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__int_ptr_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_callable_base_void__int_ptr_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__int_ptr_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_void__int_ptr_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_callable_base_void__int_ptr_;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__int_ptr_::__VTABLE_0,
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
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (i32, i32),
}
pub unsafe fn __cpp2rust_next_bucket_count_53(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*libcc2rs::LazyStatic::get(&raw mut small_54))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*libcc2rs::LazyStatic::get(&raw mut primes_55))[(first).wrapping_add(half)] as usize)
            < (n)
        {
            first = (first).wrapping_add((half).wrapping_add(1_usize));
            count = (count).wrapping_sub((half).wrapping_add(1_usize));
        } else {
            count = half;
        }
    }
    return if (first)
        < ((::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div(::std::mem::size_of::<u32>() as usize))
    {
        (*libcc2rs::LazyStatic::get(&raw mut primes_55))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let this =
            this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_ne_56(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *mut (i32, i32);
    type Reference = LvalueRef<(i32, i32)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i32);
    type Pointer = *const (i32, i32);
    type Reference = LvalueRef<Const<(i32, i32)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_int_,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(i32, i32)> >>, ) { let hash =  hash.as_ptr() as *const std_hash_int_  ; let equal =  equal.as_ptr() as *const std_equal_to_int_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(i32, i32)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_25 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; __cpp2rust_delete_22 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_28 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_14: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_14 = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_56 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_14 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__int__  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_53 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
return ;
;
} let mut size : usize = ( ( * this ) . size_ ) . wrapping_add ( n ) ;
;
;
if (   ( ( * this ) . next_resize_ ) == ( 0_usize )   ) && (   ( size ) < ( 11_usize )   ) { size = 11_usize ;
} let mut needed : f64 =   (   size as f64   ) / (   ( * this ) . max_load_factor_ as f64   )   ;
;
;
if   ( needed ) >= (   ( * this ) . bucket_count_ as f64   )   { let mut count : usize = (   needed as usize   ) . wrapping_add ( 1_usize ) ;
;
;
if   ( count ) < ( ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) )   { count = ( ( * this ) . bucket_count_ ) . wrapping_mul ( 2_usize ) ;
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 )   , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_91_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..count ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_77_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_91_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__int__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__int__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_39 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_31 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_34 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_54: libcc2rs::LazyStatic<[u32; 14]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_55: libcc2rs::LazyStatic<[u32; 239]> = libcc2rs::LazyStatic::new(|| unsafe {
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
pub struct std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_15: std_hash_int_ = ZeroInitialization::zero_init());temporary!(__tmp_16: std_equal_to_int_ = ZeroInitialization::zero_init());temporary!(__tmp_17: CxxAllocator<(i32, i32)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_15 = <std_hash_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_16 = <std_equal_to_int_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_17 = CxxAllocator::zero_init() ) )) } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  ; std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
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
impl std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        other: LvalueRef<std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_>,
        mut _a2: TrueType,
    ) {
        let other = other.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_;
        (&raw mut (*this).pointer_).write(p);
        std_function_void__int_ptr__::constructor_4(
            &raw mut (*this).deleter_,
            RvalueRef::bind(
                (std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::__get_5(
                    LvalueRef::bind(&raw mut (*other)),
                ))
                .as_ptr() as *mut std_function_void__int_ptr__,
            ),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_ {
    pub pointer_: *mut i32,
    pub deleter_: std_function_void__int_ptr__,
}
impl std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn __get_5(this: LvalueRef<Self>) -> LvalueRef<std_function_void__int_ptr__> {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_;
        return LvalueRef::bind(&mut (*this).deleter_);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_;
        std_function_void__int_ptr__::operator_call(
            LvalueRef::bind(&raw const (*this).deleter_),
            p,
        );
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_;
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: LvalueRef<Const<std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_>>,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_;
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        std_function_void__int_ptr__::constructor_3(
            &raw mut (*this).deleter_,
            LvalueRef::bind(&(*_a0).deleter_),
        );
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_;
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
        std_function_void__int_ptr__::constructor_4(
            &raw mut (*this).deleter_,
            RvalueRef::bind(&mut (*_a0).deleter_),
        );
    }
    pub unsafe fn __assign_9_int_ptr_class_std_function_void__int_ptr___0(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        other: LvalueRef<std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_>,
    ) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_;
        let other = other.as_ptr()
            as *mut std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_;
        std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::__reset(
            LvalueRef::bind(this),
            p,
        );
        assign!(
            (*this).deleter_ = RvalueRef(
                *((std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::__get_5(
                    LvalueRef::bind(&raw mut (*other)),
                ))
                .as_ptr() as *mut std_function_void__int_ptr__)
            )
        );
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_ {
                pointer_: std::ptr::null_mut(),
                deleter_: <std_function_void__int_ptr__>::default(),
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
#[derive(CppRecord)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut std___cpp2rust_thread_main {
        let this =  this.as_ptr() as *const std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__  ;
        return (*this).data_.pointer_;
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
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
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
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
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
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
impl std_unique_ptr_int__std_function_void__int_ptr___ {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).data_).write(
            <std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_>::default(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_function_void__int_ptr___ {
    data_: std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_,
}
impl std_unique_ptr_int__std_function_void__int_ptr___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_function_void__int_ptr___>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_function_void__int_ptr___;
        std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_function_void__int_ptr___::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_function_void__int_ptr___;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_function_void__int_ptr___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_function_void__int_ptr___;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).data_));
    }
}
impl MoveAssignable for std_unique_ptr_int__std_function_void__int_ptr___ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_function_void__int_ptr___>,
    ) -> LvalueRef<std_unique_ptr_int__std_function_void__int_ptr___> {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_function_void__int_ptr___;
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_function_void__int_ptr___;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut i32 = std_unique_ptr_int__std_function_void__int_ptr___::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _other: *mut std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::__assign_9_int_ptr_class_std_function_void__int_ptr___0 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _other ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_shared_ptr_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_9(this: *mut Self, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(this: *mut Self, other: RvalueRef<std_shared_ptr_int_>) {
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
}
impl Destructible for std_shared_ptr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_int_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *const std_shared_ptr_int_;
        {
            temporary!(__tmp_18: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_18,
                        std_shared_ptr_int_::constructor_9(
                            &raw mut __tmp_18,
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
impl MoveAssignable for std_shared_ptr_int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_int_>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut std_shared_ptr_int_;
        let other = other.as_ptr() as *mut std_shared_ptr_int_;
        {
            temporary!(__tmp_19: std_shared_ptr_int_ = ZeroInitialization::zero_init());
            std_shared_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_19,
                        std_shared_ptr_int_::constructor_11(
                            &raw mut __tmp_19,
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
impl Default for std_shared_ptr_int_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_int_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_int_) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_39_class_std___cpp2rust_future_state_int_ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_43_class_std___cpp2rust_future_state_int_ ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_future_state_int__ {
    pointer_: *mut std___cpp2rust_future_state_int_,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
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
    ) -> *mut std___cpp2rust_future_state_int_ {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        return !(((*this).pointer_).is_null());
    }
    unsafe fn __new_block_39_class_std___cpp2rust_future_state_int_(
        mut p: *mut std___cpp2rust_future_state_int_,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_future_state_int_>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_future_state_int__ =
                        Box::leak(Box::new(
                            <std___pointer_block_std___cpp2rust_future_state_int__>::zero_init(),
                        ));
                    std___pointer_block_std___cpp2rust_future_state_int__::constructor_1(__p, p);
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
                        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std___cpp2rust_future_state_int_,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
    }
    unsafe fn __share_this_43_class_std___cpp2rust_future_state_int_(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_future_state_int_,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        std_shared_ptr_std___cpp2rust_future_state_int__::__share_42_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        let other = other.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
        {
            temporary!(__tmp_20: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_20,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_9(
                            &raw mut __tmp_20,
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
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        let other = other.as_ptr() as *mut std_shared_ptr_std___cpp2rust_future_state_int__;
        {
            temporary!(__tmp_21: std_shared_ptr_std___cpp2rust_future_state_int__ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_21,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_11(
                            &raw mut __tmp_21,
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
impl Default for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std___cpp2rust_future_state_int__ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_weak_ptr_int_ {
    pointer_: *mut i32,
    block_: *mut std___control_block,
}
impl std_weak_ptr_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_weak_ptr_int_>>) {
        let other = other.as_ptr() as *const std_weak_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire_weak((*this).block_);
    }
    pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std_weak_ptr_int_>) {
        let other = other.as_ptr() as *mut std_weak_ptr_int_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_int_>) {
        let this = this.as_ptr() as *mut std_weak_ptr_int_;
        let other = other.as_ptr() as *mut std_weak_ptr_int_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
}
impl Destructible for std_weak_ptr_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_weak_ptr_int_;
        std___control_block::release_weak((*this).block_);
    }
}
impl CopyAssignable for std_weak_ptr_int_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_weak_ptr_int_>>,
    ) -> LvalueRef<std_weak_ptr_int_> {
        let this = this.as_ptr() as *mut std_weak_ptr_int_;
        let other = other.as_ptr() as *const std_weak_ptr_int_;
        {
            temporary!(__tmp_22: std_weak_ptr_int_ = ZeroInitialization::zero_init());
            std_weak_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_22,
                        std_weak_ptr_int_::constructor_2(&raw mut __tmp_22, LvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_weak_ptr_int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_weak_ptr_int_>,
    ) -> LvalueRef<std_weak_ptr_int_> {
        let this = this.as_ptr() as *mut std_weak_ptr_int_;
        let other = other.as_ptr() as *mut std_weak_ptr_int_;
        {
            temporary!(__tmp_23: std_weak_ptr_int_ = ZeroInitialization::zero_init());
            std_weak_ptr_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_23,
                        std_weak_ptr_int_::constructor_5(&raw mut __tmp_23, RvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_weak_ptr_int_ {
    fn default() -> Self {
        unsafe {
            std_weak_ptr_int_ {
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
pub struct std___pointer_block_std___cpp2rust_future_state_int__ {
    pub __base: std___control_block,
    pointer_: *mut std___cpp2rust_future_state_int_,
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_int__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIiEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_int__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_int__>()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_int__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_future_state_int__,
                __base
            ) as *mut std___pointer_block_std___cpp2rust_future_state_int__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std___cpp2rust_future_state_int__::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std___cpp2rust_future_state_int__,
                    __base
                ) as *mut std___pointer_block_std___cpp2rust_future_state_int__,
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
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std___cpp2rust_future_state_int__) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        let __p = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std___cpp2rust_future_state_int_) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
                let __f = (*__p).__vptr.get().__delete;
                __f(__p);
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_std___cpp2rust_future_state_int__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std___cpp2rust_future_state_int__;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
pub unsafe fn make_shared_57(__return: *mut std_shared_ptr_std___cpp2rust_future_state_int__) {
    let mut p: *mut std___cpp2rust_future_state_int_ = {
        let __p: *mut std___cpp2rust_future_state_int_ =
            Box::leak(Box::new(<std___cpp2rust_future_state_int_>::zero_init()));
        std___cpp2rust_future_state_int_::constructor_1(__p);
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_1(__return, p);
    return;
}
pub unsafe fn operator_ne_58(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_shared_ptr_std___cpp2rust_future_state_int__;
    return std_shared_ptr_std___cpp2rust_future_state_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    ));
}
pub unsafe fn __cpp2rust_check_thread_59(mut error: i32) {
    if (error) != (0) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_system_error =
                    Box::leak(Box::new(<std_system_error>::zero_init()));
                std_system_error::constructor_4(
                    __p,
                    error,
                    LvalueRef::bind((generic_category_46()).as_ptr() as *const std_error_category),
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
pub struct std_defer_lock_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_try_to_lock_t {
    __empty: EmptyObject,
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
        __cpp2rust_check_thread_59(libc::pthread_mutex_lock(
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
        let this = this.as_ptr() as *mut std_lock_guard_std_mutex_;
        std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_lock_std_mutex_ {
    mutex_: *mut std_mutex,
    owns_: bool,
}
impl std_unique_lock_std_mutex_ {
    pub unsafe fn constructor_2(this: *mut Self, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_ptr() as *mut std_mutex;
        (&raw mut (*this).mutex_).write(mutex);
        (&raw mut (*this).owns_).write(false);
        std_unique_lock_std_mutex_::lock(LvalueRef::bind(this));
    }
    pub unsafe fn lock(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        std_unique_lock_std_mutex_::check(LvalueRef::bind((this).cast_const()));
        std_mutex::lock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        (*this).owns_ = true;
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut std_mutex {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        let mut mutex: *mut std_mutex = (*this).mutex_;
        (*this).mutex_ = std::ptr::null_mut();
        (*this).owns_ = false;
        return mutex;
    }
    pub unsafe fn mutex(this: LvalueRef<Const<Self>>) -> *mut std_mutex {
        let this = this.as_ptr() as *const std_unique_lock_std_mutex_;
        return (*this).mutex_;
    }
    unsafe fn check(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std_unique_lock_std_mutex_;
        if ((*this).mutex_).is_null() {
            __cpp2rust_check_thread_59(libc::EPERM);
        }
        if (*this).owns_ {
            __cpp2rust_check_thread_59(libc::EDEADLK);
        }
    }
}
impl Destructible for std_unique_lock_std_mutex_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_lock_std_mutex_;
        if (*this).owns_ {
            std_mutex::unlock(LvalueRef::bind(&raw mut (*(*this).mutex_)));
        }
    }
}
pub type std_cv_status = i32;
pub const std_cv_status_no_timeout: std_cv_status = 0;
pub const std_cv_status_timeout: std_cv_status = 1;
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_condition_variable {
    cond_: ::libc::pthread_cond_t,
}
impl std_condition_variable {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).cond_).write(std::mem::zeroed());
    }
    pub unsafe fn notify_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        libc::pthread_cond_signal(&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
    pub unsafe fn notify_all(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        libc::pthread_cond_broadcast(&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
    }
    pub unsafe fn wait(this: LvalueRef<Self>, lock: LvalueRef<std_unique_lock_std_mutex_>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        let lock = lock.as_ptr() as *mut std_unique_lock_std_mutex_;
        libc::pthread_cond_wait(
            &mut (*this).cond_ as *mut ::libc::pthread_cond_t,
            std_mutex::native_handle(LvalueRef::bind(
                &raw mut (*std_unique_lock_std_mutex_::mutex(LvalueRef::bind(&raw const (*lock)))),
            )),
        );
    }
    pub unsafe fn native_handle(this: LvalueRef<Self>) -> *mut ::libc::pthread_cond_t {
        let this = this.as_ptr() as *mut std_condition_variable;
        return &mut (*this).cond_ as *mut ::libc::pthread_cond_t;
    }
}
impl Destructible for std_condition_variable {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_condition_variable;
        libc::pthread_cond_destroy(&mut (*this).cond_ as *mut ::libc::pthread_cond_t);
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
pub unsafe fn __cpp2rust_run_thread_60(mut main: *mut ::libc::c_void) -> *mut ::libc::c_void {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(  main as *mut std___cpp2rust_thread_main   ));
    std___cpp2rust_thread_main::run_virtual ( LvalueRef::bind(&raw mut ( * std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(&raw const owner ) , ) ) ) , ) ;
    return std::ptr::null_mut();
}
pub unsafe fn operator_eq_61(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_) == (b.thread_);
}
pub unsafe fn operator_ne_62(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({
        let _a: std_thread_id = a;
        operator_eq_61(_a, b)
    });
}
pub unsafe fn operator_lt_63(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return (a.thread_) < (b.thread_);
}
pub unsafe fn operator_gt_64(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return {
        let _a: std_thread_id = b;
        operator_lt_63(_a, a)
    };
}
pub unsafe fn operator_le_65(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({
        let _a: std_thread_id = b;
        operator_lt_63(_a, a)
    });
}
pub unsafe fn operator_ge_66(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({
        let _a: std_thread_id = a;
        operator_lt_63(_a, b)
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
            operator_eq_61(_a, <std_thread_id>::default())
        });
    }
    pub unsafe fn join(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_thread;
        __cpp2rust_check_thread_59(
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
        __cpp2rust_check_thread_59(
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
pub type std_future_errc = i32;
pub const std_future_errc_future_already_retrieved: std_future_errc = 1;
pub const std_future_errc_promise_already_satisfied: std_future_errc = 2;
pub const std_future_errc_no_state: std_future_errc = 3;
pub const std_future_errc_broken_promise: std_future_errc = 4;
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_future_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_category>(c"St26__cpp2rust_future_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_category, __base)
                as *mut std___cpp2rust_future_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_future_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_future_category,
                __base
            )
                as *const std___cpp2rust_future_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_future_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_future_category,
                    __base
                ) as *const std___cpp2rust_future_category),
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
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_future_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_future_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_future_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_future_category;
        return c"future".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_future_category;
        'switch: {
            match { (code) as std_future_errc } {
                __v if __v == std_future_errc_broken_promise => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"Broken promise".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"Broken promise".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_future_already_retrieved => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"Future already retrieved".as_ptr(),
                            (0..)
                                .take_while(|&i| {
                                    *(c"Future already retrieved".as_ptr()).add(i) != 0
                                })
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_promise_already_satisfied => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"Promise already satisfied".as_ptr(),
                            (0..)
                                .take_while(|&i| {
                                    *(c"Promise already satisfied".as_ptr()).add(i) != 0
                                })
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                __v if __v == std_future_errc_no_state => {
                    __return.write(
                        std::slice::from_raw_parts(
                            c"No associated state".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"No associated state".as_ptr()).add(i) != 0)
                                .count()
                                + 1,
                        )
                        .to_vec(),
                    );
                    return;
                }
                _ => {}
            }
        };
        __return.write(
            std::slice::from_raw_parts(
                c"Unknown error".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"Unknown error".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_category::__VTABLE_0));
    }
}
pub unsafe fn future_category_67() -> LvalueRef<Const<std_error_category>> {
    libcc2rs::LazyStatic::get(&raw mut category_68);
    return LvalueRef::bind(&(*libcc2rs::LazyStatic::get(&raw mut category_68)).__base);
}
pub unsafe fn make_error_code_69(mut e: std_future_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            e as i32,
            LvalueRef::bind((future_category_67()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_future_error {
    pub __base: std_logic_error,
    code_: std_error_code,
}
impl std_future_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_future_error>(c"St12future_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_future_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_future_error, __base.__base) as *mut std_future_error;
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
impl std_future_error {
    unsafe fn delete_virtual(__p: *mut std_future_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_future_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_future_error>) {
        let __p = this.as_ptr() as *mut std_future_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_future_error {
    pub unsafe fn constructor_1(this: *mut Self, mut e: std_future_errc) {
        {
            temporary!(__tmp_26: std_error_code = ZeroInitialization::zero_init());
            temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_logic_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_24 = {
                        let mut __s = ::std::slice::from_raw_parts(
                            c"std::future_error: ".as_ptr(),
                            libc::strlen(c"std::future_error: ".as_ptr()),
                        )
                        .to_vec();
                        __s.extend_from_slice(
                            &(*temporary!(
                                __tmp_25,
                                std_error_code::message(
                                    LvalueRef::bind(
                                        &(*(temporary!(__tmp_26 = make_error_code_69(e,))))
                                    ),
                                    &raw mut __tmp_25,
                                )
                            )),
                        );
                        __s
                    }
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write(make_error_code_69(e));
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_future_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_future_error>>) {
        let _a0 = _a0.as_ptr() as *const std_future_error;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_future_error>) {
        let _a0 = _a0.as_ptr() as *mut std_future_error;
        std_logic_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_future_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
pub type std_future_status = i32;
pub const std_future_status_ready: std_future_status = 0;
pub const std_future_status_timeout: std_future_status = 1;
pub const std_future_status_deferred: std_future_status = 2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_future_int_ {
    pub __base: std___cpp2rust_future_int_,
}
impl std_future_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_future_int_>) {
        let _a0 = _a0.as_ptr() as *mut std_future_int_;
        std___cpp2rust_future_int_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
}
impl MoveAssignable for std_future_int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_future_int_>,
    ) -> LvalueRef<std_future_int_> {
        let this = this.as_ptr() as *mut std_future_int_;
        let other = other.as_ptr() as *mut std_future_int_;
        {
            let _other: *mut std_shared_ptr_std___cpp2rust_future_state_int__ =
                &mut (*other).__base.state_;
            assign!((*this).__base.state_ = RvalueRef(*_other))
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_future_int_ {
    fn default() -> Self {
        unsafe {
            std_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_shared_future_int_ {
    pub __base: std___cpp2rust_future_int_,
}
impl std_shared_future_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_shared_future_int_>>) {
        let _a0 = _a0.as_ptr() as *const std_shared_future_int_;
        std___cpp2rust_future_int_::constructor_4(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_shared_future_int_>) {
        let _a0 = _a0.as_ptr() as *mut std_shared_future_int_;
        std___cpp2rust_future_int_::constructor_5(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
}
impl Default for std_shared_future_int_ {
    fn default() -> Self {
        unsafe {
            std_shared_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_promise_int_ {
    pub __base: std___cpp2rust_promise_int_,
}
impl std_promise_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_promise_int_::constructor_1(&raw mut (*this).__base);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std_promise_int_>) {
        let _a0 = _a0.as_ptr() as *mut std_promise_int_;
        std___cpp2rust_promise_int_::constructor_2(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_promise_int_>) {
        let this = this.as_ptr() as *mut std_promise_int_;
        let other = other.as_ptr() as *mut std_promise_int_;
        {
            let _other: *mut std_shared_ptr_std___cpp2rust_future_state_int__ =
                &mut (*other).__base.state_;
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(&raw mut (*this).__base.state_),
                LvalueRef::bind(_other),
            )
        };
    }
}
impl MoveAssignable for std_promise_int_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_promise_int_>,
    ) -> LvalueRef<std_promise_int_> {
        let this = this.as_ptr() as *mut std_promise_int_;
        let other = other.as_ptr() as *mut std_promise_int_;
        {
            temporary!(__tmp_27: std_promise_int_ = ZeroInitialization::zero_init());
            std_promise_int_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_27,
                        std_promise_int_::constructor_2(&raw mut __tmp_27, RvalueRef::bind(other))
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_future_base {
    pub __vptr: VPtr<std___cpp2rust_future_base_VTable>,
    mutex_: std_mutex,
    cond_: std_condition_variable,
    exception_: ExceptionPtr,
    claimed_: bool,
    ready_: bool,
    retrieved_: bool,
}
pub struct std___cpp2rust_future_base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___cpp2rust_future_base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___cpp2rust_future_base),
    pub __destroy: unsafe fn(*mut std___cpp2rust_future_base),
    pub is_deferred: unsafe fn(LvalueRef<Const<std___cpp2rust_future_base>>) -> bool,
    pub complete: unsafe fn(LvalueRef<std___cpp2rust_future_base>),
}
impl std___cpp2rust_future_base {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_base>(c"St22__cpp2rust_future_base"),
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
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
    pub unsafe fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_future_base>>) -> bool {
        let __f = (*(this.as_ptr() as *const std___cpp2rust_future_base))
            .__vptr
            .get()
            .is_deferred;
        __f(this)
    }
    pub unsafe fn complete_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __f = (*(this.as_ptr() as *mut std___cpp2rust_future_base))
            .__vptr
            .get()
            .complete;
        __f(this)
    }
}
impl std___cpp2rust_future_base {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_base) {
        let __p = __p as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_base;
        let __p = __p as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        std_mutex::constructor_1(&raw mut (*this).mutex_);
        std_condition_variable::constructor_1(&raw mut (*this).cond_);
        (&raw mut (*this).exception_).write(ExceptionPtr::default());
        (&raw mut (*this).claimed_).write(false);
        (&raw mut (*this).ready_).write(false);
        (&raw mut (*this).retrieved_).write(false);
    }
    pub unsafe fn is_deferred(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_future_base;
        return false;
    }
    pub unsafe fn complete(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
    }
    pub unsafe fn wait(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        std___cpp2rust_future_base::complete_virtual(LvalueRef::bind(this));
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(&mut (*this).mutex_))
        );
        'loop_: while !((*this).ready_) {
            std_condition_variable::wait(
                LvalueRef::bind(&raw mut (*this).cond_),
                LvalueRef::bind(&mut lock),
            );
        }
    }
    pub unsafe fn claim(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).claimed_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_promise_already_satisfied);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        (*this).claimed_ = true;
    }
    pub unsafe fn check_unclaimed(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).claimed_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_promise_already_satisfied);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
    }
    pub unsafe fn unclaim(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).claimed_ = false;
    }
    pub unsafe fn finish(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        (*this).ready_ = true;
        std_condition_variable::notify_all(LvalueRef::bind(&raw mut (*this).cond_));
    }
    pub unsafe fn set_exception(this: LvalueRef<Self>, mut exception: ExceptionPtr) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        std___cpp2rust_future_base::claim(LvalueRef::bind(this));
        {
            (*this).exception_ = ::std::mem::take(&mut exception);
        };
    }
    pub unsafe fn abandon(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        {
            object!(
                lock,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
            );
            if (*this).claimed_ {
                return;
            }
            (*this).claimed_ = true;
        }
        {
            temporary!(__tmp_29: std_future_error = ZeroInitialization::zero_init());
            temporary!(__tmp_28: ExceptionPtr = ZeroInitialization::zero_init());
            {
                (*this).exception_ = ::std::mem::take(
                    &mut (*(temporary!(
                        __tmp_28 = {
                            temporary!(
                                __tmp_29,
                                std_future_error::constructor_1(
                                    &raw mut __tmp_29,
                                    std_future_errc_broken_promise
                                )
                            );
                            make_exception_ptr_70(ParameterObject::bind(&mut __tmp_29))
                        }
                    ))),
                );
            }
        };
        std___cpp2rust_future_base::finish(LvalueRef::bind(this));
    }
    pub unsafe fn retrieve(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(&mut (*this).mutex_))
        );
        if (*this).retrieved_ {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_future_error =
                        Box::leak(Box::new(<std_future_error>::zero_init()));
                    std_future_error::constructor_1(__p, std_future_errc_future_already_retrieved);
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        (*this).retrieved_ = true;
    }
    pub unsafe fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const std___cpp2rust_future_base;
        if {
            temporary!(__tmp_30: ExceptionPtr = ZeroInitialization::zero_init());
            ((*this).exception_) != (*temporary!(__tmp_30 = ExceptionPtr::default()))
        } {
            libcc2rs::rethrow_exception((*this).exception_.clone());
        }
    }
}
impl Destructible for std___cpp2rust_future_base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_future_base;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).exception_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cond_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).mutex_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_future_state_int_ {
    pub __base: std___cpp2rust_future_base,
    value_: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_future_state_int_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_int_>(c"St23__cpp2rust_future_stateIiE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_int_, __base)
                as *mut std___cpp2rust_future_state_int_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_int_, __base)
                as *mut std___cpp2rust_future_state_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_future_state_int_, __base)
                as *mut std___cpp2rust_future_state_int_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| unsafe {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(
                __this.as_ptr() as *const std___cpp2rust_future_base
            ))
        },
        complete: |__this| unsafe {
            std___cpp2rust_future_base::complete(LvalueRef::bind(
                __this.as_ptr() as *mut std___cpp2rust_future_base
            ))
        },
    };
}
impl std___cpp2rust_future_state_int_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_future_state_int_) {
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_int_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_future_state_int_;
        let __p = base_ptr!(__p, __base) as *mut std___cpp2rust_future_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_future_base::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_int_::__VTABLE_0));
        std_unique_ptr_int__std_default_delete_int__::construct(&raw mut (*this).value_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_future_int_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_future_int_ {
    unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_future_int_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_future_int_;
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_9(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_future_int_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_future_int_;
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_11(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
    }
}
impl Default for std___cpp2rust_future_int_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_future_int_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_int__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_promise_int_ {
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_promise_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        make_shared_57(&raw mut (*this).state_);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: RvalueRef<std___cpp2rust_promise_int_>) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_promise_int_;
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_11(
            &raw mut (*this).state_,
            RvalueRef::bind(&mut (*_a0).state_),
        );
    }
}
impl Destructible for std___cpp2rust_promise_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_promise_int_;
        if {
            let _p: *const std_shared_ptr_std___cpp2rust_future_state_int__ = &(*this).state_;
            operator_ne_58(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            std___cpp2rust_future_base::abandon(LvalueRef::bind(
                &raw mut (*std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                    LvalueRef::bind(&raw const (*this).state_),
                ))
                .__base,
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).state_));
    }
}
static mut category_68: libcc2rs::LazyStatic<std___cpp2rust_future_category> =
    libcc2rs::LazyStatic::new(|| unsafe {
        {
            let __static: std___cpp2rust_future_category = {
                let mut __v: std___cpp2rust_future_category = ZeroInitialization::zero_init();
                std___cpp2rust_future_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(libcc2rs::LazyStatic::get(
                    &raw mut category_68,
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
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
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
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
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
        let other = other.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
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
impl std___cpp2rust_list_iterator_int__true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__true_;
        let mut old: std___cpp2rust_list_iterator_int__true_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_71(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_72(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_73(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_int__std_allocator_int__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) {
        let other = other.as_ptr() as *const std_list_int__std_allocator_int__;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_26(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_31: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_31 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*other)));
                std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(__object) , _position , _first , _last , )
            }
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) {
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        (&raw mut (*this).end_).write((*other).end_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).end_ = Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link;
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(&raw mut (*other)));
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_ptr() as *const std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_ptr() as *const std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__true_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let value = value.as_ptr() as *mut i32;
        {
            let __object = this;
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link = base_ptr!(
                std_list_int__std_allocator_int__::__new_75_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link;
            std_list_int__std_allocator_int__::__link(LvalueRef::bind(__object), _next, _link)
        };
    }
    pub unsafe fn erase_54(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut next: *mut std___cpp2rust_list_link = (*position.__link_).next;
        {
            let __object = this;
            let _node: *mut std___cpp2rust_list_node_int_ =
                std_list_int__std_allocator_int__::__unlink(
                    LvalueRef::bind(this),
                    position.__link_,
                );
            std_list_int__std_allocator_int__::__delete(LvalueRef::bind(__object), _node)
        };
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, next);
            __v
        };
    }
    pub unsafe fn erase_55(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_ne_72(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            {
                temporary!(__tmp_33: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                temporary!(__tmp_32: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
                MoveAssignable::move_assign(
                    (&mut first).bind_lvalue(),
                    (temporary!(
                        __tmp_32,
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __tmp_32,
                            LvalueRef::bind(temporary!(
                                __tmp_33 = std_list_int__std_allocator_int__::erase_54(
                                    LvalueRef::bind(this),
                                    first,
                                )
                            ))
                        )
                    ))
                    .bind_rvalue(),
                )
                .as_ptr()
            };
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, last.__link_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this),
                derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
                    as *mut std___cpp2rust_list_node_int_,
            );
            link = next;
        }
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_int_) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        __cpp2rust_delete_24(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __take(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if {
            let _a: *const CxxAllocator<i32> = &(*this).allocator_;
            let _b: *const CxxAllocator<i32> = &(*other).allocator_;
            __cpp2rust_same_allocator_29(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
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
                std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut (*other)));
            'loop_: while {
                temporary!(__tmp_34: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                {
                    let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                    temporary!(
                        __tmp_34 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                            &raw mut (*other)
                        ),)
                    );
                    operator_ne_73(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_34))
                }
            } {
                'for_body: {
                    std_list_int__std_allocator_int__::push_back_45(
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
        std_list_int__std_allocator_int__::clear(LvalueRef::bind(&raw mut (*other)));
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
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
    unsafe fn __unlink(
        this: LvalueRef<Self>,
        mut link: *mut std___cpp2rust_list_link,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*(*link).previous).next = (*link).next;
        (*(*link).next).previous = (*link).previous;
        (*this).size_.prefix_dec();
        return derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
            as *mut std___cpp2rust_list_node_int_;
    }
    pub unsafe fn assign_15_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut position: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_35: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                temporary!(
                    __tmp_35 = std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                );
                operator_ne_73(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_35))
            }) && ({
                let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
                operator_ne_72(LvalueRef::bind(_a), LvalueRef::bind(&last))
            })
        } {
            (*((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *mut i32)) = *((std___cpp2rust_list_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const first),
            ))
            .as_ptr() as *const i32);
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut position,
            ));
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
        }
        if {
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_eq_71(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            {
                temporary!(__tmp_36: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _last: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_36 = std_list_int__std_allocator_int__::end_22(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__::erase_55(
                        LvalueRef::bind(__object),
                        {
                            let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(&position),
                            );
                            __v
                        },
                        _last,
                    )
                }
            };
        } else {
            {
                temporary!(__tmp_37: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _position: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_37 = std_list_int__std_allocator_int__::end_22(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(__object) , _position , first , last , )
                }
            };
        }
    }
    pub unsafe fn insert_52_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_ne_72(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link = base_ptr!(
                    std_list_int__std_allocator_int__::__new_75_const_int_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(
                            &(*((std___cpp2rust_list_iterator_int__true_::operator_deref(
                                LvalueRef::bind(&raw const first),
                            ))
                            .as_ptr() as *const i32))
                        ),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link;
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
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
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_node_16(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
    unsafe fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let args = args.as_ptr() as *mut i32;
        return __cpp2rust_new_node_17(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *const std_list_int__std_allocator_int__;
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_38(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
            }
            ({
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_copy_allocator_40(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            {
                let __object = this;
                let _first: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*other)));
                std_list_int__std_allocator_int__::assign_15_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(__object) , _first , _last , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_list_int__std_allocator_int__;
        if (this) != (other) {
            std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_takes_memory_32(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_35(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                swap(
                    (&mut (*this).end_).bind_lvalue(),
                    (&mut (*other).end_).bind_lvalue(),
                );
                swap(
                    ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                    ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                );
            } else {
                std_list_int__std_allocator_int__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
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
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(i32, i32)>>) {
        let args = args.as_ptr() as *const (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<(i32, i32)>) {
        let args = args.as_ptr() as *mut (i32, i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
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
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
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
pub unsafe fn __cpp2rust_tree_next_74(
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
pub unsafe fn __cpp2rust_tree_previous_75(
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
pub unsafe fn __cpp2rust_tree_replace_76(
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
pub unsafe fn __cpp2rust_tree_rotate_left_77(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_76(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_78(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_76(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_79(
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
                __cpp2rust_tree_rotate_left_77(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_78(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_78(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_77(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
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
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_pair_const_int__int__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        (*this).__link_ = __cpp2rust_tree_next_74((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_74((*this).__link_);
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
        let other =
            other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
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
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_int_, __base)
                as *mut std___cpp2rust_tree_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        (*this).__link_ = __cpp2rust_tree_next_74((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        let mut old: std___cpp2rust_tree_iterator_int__true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_74((*this).__link_);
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
pub unsafe fn operator_ne_80(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_81(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<(i32, i32)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_25 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; __cpp2rust_delete_20 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_28 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_38: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = & position ; temporary!(__tmp_38 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_80 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_38 ) , ) }   } { 'for_body: { { temporary!(__tmp_39: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_39 = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_int__int__  = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i32) ) ) ) , ) ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_75 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_79 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_int__int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; { return { temporary!(__tmp_40: (std___cpp2rust_tree_iterator_std_pair_const_int__int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_40, std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_40 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_int__int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_int__int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_int__int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(i32, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *const (i32, i32)  ; return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_int__int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let args =  args.as_ptr() as *mut (i32, i32)  ; return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_39 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_31 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_34 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_26 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; __cpp2rust_delete_21 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_29 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_41: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_int__true_  = & position ; temporary!(__tmp_41 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_81 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_41 ) , ) }   } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_int ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const i32 ) )  as *mut i32) ) ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_75 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_79 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; { return { temporary!(__tmp_42: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_42, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_42 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *mut std___cpp2rust_tree_node_int_   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *const i32  ; return __cpp2rust_new_node_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *mut i32  ; return __cpp2rust_new_node_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_40 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_32 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<i32>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_35 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_int__int__value_compare {
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___;
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
}
pub unsafe fn __cpp2rust_construct_82(
    object: LvalueRef<Vec<libc::c_char>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = ((object) as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn __cpp2rust_construct_83(
    object: LvalueRef<Vec<libc::c_char>>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let object = object.as_ptr() as *mut Vec<libc::c_char>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = ((object) as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_84(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_85(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_ptr() as *mut i32;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = ((object) as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn __cpp2rust_construct_86(
    object: LvalueRef<CxxVector<i32>>,
    args: LvalueRef<Const<CxxVector<i32>>>,
) {
    let object = object.as_ptr() as *mut CxxVector<i32>;
    let args = args.as_ptr() as *const CxxVector<i32>;
    {
        let __p: *mut CxxVector<i32> = ((object) as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn __cpp2rust_construct_87(
    object: LvalueRef<CxxVector<i32>>,
    args: RvalueRef<CxxVector<i32>>,
) {
    let object = object.as_ptr() as *mut CxxVector<i32>;
    let args = args.as_ptr() as *mut CxxVector<i32>;
    {
        let __p: *mut CxxVector<i32> = ((object) as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_nullopt_t {
    __empty: EmptyObject,
}
impl std_nullopt_t {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {}
}
static mut trivial__89: libcc2rs::LazyStatic<bool> = libcc2rs::LazyStatic::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_int_ {
    pub __base: std_cpp2rust_optional_storage_int__true_,
}
impl std_optional_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_int__true_::constructor_1(&raw mut (*this).__base);
    }
}
static mut trivial__92: libcc2rs::LazyStatic<bool> = libcc2rs::LazyStatic::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_optional_std_basic_string_char__ {
    pub __base: std_cpp2rust_optional_storage_std_basic_string_char___false_,
}
impl std_optional_std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_std_basic_string_char___false_::constructor_1(
            &raw mut (*this).__base,
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    ) {
        let other = other.as_ptr() as *const std_optional_std_basic_string_char__;
        std_cpp2rust_optional_storage_std_basic_string_char___false_::constructor_1(
            &raw mut (*this).__base,
        );
        if (*other).__base.has_value_ {
            std_optional_std_basic_string_char__::construct_36_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_91 . value_ ).cast_mut().cast::<Vec<libc::c_char> >()) ) , ) ;
        }
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: RvalueRef<std_optional_std_basic_string_char__>,
    ) {
        let other = other.as_ptr() as *mut std_optional_std_basic_string_char__;
        std_cpp2rust_optional_storage_std_basic_string_char___false_::constructor_1(
            &raw mut (*this).__base,
        );
        if (*other).__base.has_value_ {
            std_optional_std_basic_string_char__::construct_36_class_std_basic_string_char_(
                LvalueRef::bind(this),
                RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_91.value_)
                        .cast_mut()
                        .cast::<Vec<libc::c_char>>()),
                ),
            );
        }
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_optional_std_basic_string_char__;
        if (*this).__base.has_value_ {
            (*this).__base.has_value_ = false;
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).__base.anon_91.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ));
        }
    }
    unsafe fn construct_36_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr() as *mut std_optional_std_basic_string_char__;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        __cpp2rust_construct_82(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_91.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
    unsafe fn construct_36_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *mut std_optional_std_basic_string_char__;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        __cpp2rust_construct_83(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_91.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
}
impl CopyAssignable for std_optional_std_basic_string_char__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    ) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = this.as_ptr() as *mut std_optional_std_basic_string_char__;
        let other = other.as_ptr() as *const std_optional_std_basic_string_char__;
        if ((this).cast_const()) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if !((*other).__base.has_value_) {
            std_optional_std_basic_string_char__::reset(LvalueRef::bind(this));
        } else if (*this).__base.has_value_ {
            {
                (*(&raw const (*this).__base.anon_91.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()) = (*(&raw const (*other).__base.anon_91.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>())
                .clone();
            };
        } else {
            std_optional_std_basic_string_char__::construct_36_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_91 . value_ ).cast_mut().cast::<Vec<libc::c_char> >()) ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_optional_std_basic_string_char__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_optional_std_basic_string_char__>,
    ) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = this.as_ptr() as *mut std_optional_std_basic_string_char__;
        let other = other.as_ptr() as *mut std_optional_std_basic_string_char__;
        if (this) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if !((*other).__base.has_value_) {
            std_optional_std_basic_string_char__::reset(LvalueRef::bind(this));
        } else if (*this).__base.has_value_ {
            {
                (*(&raw const (*this).__base.anon_91.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()) = std::mem::replace(
                    &mut (*(&raw const (*other).__base.anon_91.value_)
                        .cast_mut()
                        .cast::<Vec<libc::c_char>>()),
                    vec![0],
                );
            };
        } else {
            std_optional_std_basic_string_char__::construct_36_class_std_basic_string_char_(
                LvalueRef::bind(this),
                RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_91.value_)
                        .cast_mut()
                        .cast::<Vec<libc::c_char>>()),
                ),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
static mut trivial__95: libcc2rs::LazyStatic<bool> = libcc2rs::LazyStatic::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_double_ {
    pub __base: std_cpp2rust_optional_storage_double__true_,
}
impl std_optional_double_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_double__true_::constructor_1(&raw mut (*this).__base);
    }
}
static mut trivial__98: libcc2rs::LazyStatic<bool> = libcc2rs::LazyStatic::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_optional_char_ {
    pub __base: std_cpp2rust_optional_storage_char__true_,
}
impl std_optional_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_char__true_::constructor_1(&raw mut (*this).__base);
    }
}
static mut trivial__101: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_optional_std_vector_int__std_allocator_int___ {
    pub __base: std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_,
}
impl std_optional_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_::constructor_1(
            &raw mut (*this).__base,
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: LvalueRef<Const<std_optional_std_vector_int__std_allocator_int___>>,
    ) {
        let other = other.as_ptr() as *const std_optional_std_vector_int__std_allocator_int___;
        std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_::constructor_1(
            &raw mut (*this).__base,
        );
        if (*other).__base.has_value_ {
            std_optional_std_vector_int__std_allocator_int___::construct_36_const_class_std_vector_int__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_100 . value_ ).cast_mut().cast::<CxxVector<i32> >()) ) , ) ;
        }
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: RvalueRef<std_optional_std_vector_int__std_allocator_int___>,
    ) {
        let other = other.as_ptr() as *mut std_optional_std_vector_int__std_allocator_int___;
        std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_::constructor_1(
            &raw mut (*this).__base,
        );
        if (*other).__base.has_value_ {
            std_optional_std_vector_int__std_allocator_int___::construct_36_class_std_vector_int_(
                LvalueRef::bind(this),
                RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_100.value_)
                        .cast_mut()
                        .cast::<CxxVector<i32>>()),
                ),
            );
        }
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_optional_std_vector_int__std_allocator_int___;
        if (*this).__base.has_value_ {
            (*this).__base.has_value_ = false;
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).__base.anon_100.value_)
                    .cast_mut()
                    .cast::<CxxVector<i32>>()),
            ));
        }
    }
    unsafe fn construct_36_const_class_std_vector_int__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<CxxVector<i32>>>,
    ) {
        let this = this.as_ptr() as *mut std_optional_std_vector_int__std_allocator_int___;
        let args = args.as_ptr() as *const CxxVector<i32>;
        __cpp2rust_construct_86(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_100.value_)
                    .cast_mut()
                    .cast::<CxxVector<i32>>()),
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
    unsafe fn construct_36_class_std_vector_int_(
        this: LvalueRef<Self>,
        args: RvalueRef<CxxVector<i32>>,
    ) {
        let this = this.as_ptr() as *mut std_optional_std_vector_int__std_allocator_int___;
        let args = args.as_ptr() as *mut CxxVector<i32>;
        __cpp2rust_construct_87(
            LvalueRef::bind(
                &mut (*(&raw const (*this).__base.anon_100.value_)
                    .cast_mut()
                    .cast::<CxxVector<i32>>()),
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.has_value_ = true;
    }
}
impl CopyAssignable for std_optional_std_vector_int__std_allocator_int___ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_optional_std_vector_int__std_allocator_int___>>,
    ) -> LvalueRef<std_optional_std_vector_int__std_allocator_int___> {
        let this = this.as_ptr() as *mut std_optional_std_vector_int__std_allocator_int___;
        let other = other.as_ptr() as *const std_optional_std_vector_int__std_allocator_int___;
        if ((this).cast_const()) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if !((*other).__base.has_value_) {
            std_optional_std_vector_int__std_allocator_int___::reset(LvalueRef::bind(this));
        } else if (*this).__base.has_value_ {
            CopyAssignable::copy_assign(
                (&raw mut (*(&raw const (*this).__base.anon_100.value_)
                    .cast_mut()
                    .cast::<CxxVector<i32>>()))
                    .bind_lvalue(),
                (&raw const (*(&raw const (*other).__base.anon_100.value_)
                    .cast_mut()
                    .cast::<CxxVector<i32>>()))
                    .bind_lvalue_const(),
            )
            .as_ptr();
        } else {
            std_optional_std_vector_int__std_allocator_int___::construct_36_const_class_std_vector_int__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & (*(&raw const ( * other ) . __base . anon_100 . value_ ).cast_mut().cast::<CxxVector<i32> >()) ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_optional_std_vector_int__std_allocator_int___ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_optional_std_vector_int__std_allocator_int___>,
    ) -> LvalueRef<std_optional_std_vector_int__std_allocator_int___> {
        let this = this.as_ptr() as *mut std_optional_std_vector_int__std_allocator_int___;
        let other = other.as_ptr() as *mut std_optional_std_vector_int__std_allocator_int___;
        if (this) == (other) {
            return LvalueRef::bind(&mut (*this));
        }
        if !((*other).__base.has_value_) {
            std_optional_std_vector_int__std_allocator_int___::reset(LvalueRef::bind(this));
        } else if (*this).__base.has_value_ {
            MoveAssignable::move_assign(
                (&raw mut (*(&raw const (*this).__base.anon_100.value_)
                    .cast_mut()
                    .cast::<CxxVector<i32>>()))
                    .bind_lvalue(),
                (&raw mut (*(&raw const (*other).__base.anon_100.value_)
                    .cast_mut()
                    .cast::<CxxVector<i32>>()))
                    .bind_rvalue(),
            )
            .as_ptr();
        } else {
            std_optional_std_vector_int__std_allocator_int___::construct_36_class_std_vector_int_(
                LvalueRef::bind(this),
                RvalueRef::bind(
                    &mut (*(&raw const (*other).__base.anon_100.value_)
                        .cast_mut()
                        .cast::<CxxVector<i32>>()),
                ),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_true_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_true_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_unusable_false_ {
    __empty: EmptyObject,
}
impl std_cpp2rust_optional_unusable_false_ {}
pub static mut cpp2rust_is_trivial_optional_90: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_93: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut cpp2rust_is_trivial_optional_96: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_99: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut cpp2rust_is_trivial_optional_102: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_cpp2rust_invoke_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_88 {
    pub none_: libc::c_char,
    pub value_: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_int__true_ {
    pub anon_88: anon_88,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_88).write(anon_88 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_91 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
}
impl Default for anon_91 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    pub anon_91: anon_91,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_91).write(anon_91 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl Destructible for std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_cpp2rust_optional_storage_std_basic_string_char___false_;
        if (*this).has_value_ {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).anon_91.value_)
                    .cast_mut()
                    .cast::<Vec<libc::c_char>>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_91));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_94 {
    pub none_: libc::c_char,
    pub value_: f64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_double__true_ {
    pub anon_94: anon_94,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_double__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_94).write(anon_94 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_97 {
    pub none_: libc::c_char,
    pub value_: libc::c_char,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_cpp2rust_optional_storage_char__true_ {
    pub anon_97: anon_97,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_char__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_97).write(anon_97 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_100 {
    pub none_: libc::c_char,
    pub value_: ::std::mem::ManuallyDrop<CxxVector<i32>>,
}
impl Default for anon_100 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {
    pub anon_100: anon_100,
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).anon_100).write(anon_100 {
            none_: (0 as libc::c_char),
        });
        (&raw mut (*this).has_value_).write(false);
    }
}
impl Destructible for std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_;
        if (*this).has_value_ {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &raw mut (*(&raw const (*this).anon_100.value_)
                    .cast_mut()
                    .cast::<CxxVector<i32>>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_100));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_int__std_less_int___std_allocator_int__ { pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
}
pub static mut variant_npos_128: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { -1_i32 as usize });
impl std_variant_int__std_basic_string_char__ {
    pub unsafe fn construct(this: *mut Self) {
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::constructor_2_1(
            &raw mut (*this).__base,
            *libcc2rs::LazyStatic::get(&raw mut in_place_index_0),
        );
    }
}
static mut __trivial_129: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (false) });
static mut __copies_132: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __moves_135: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_138: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_141: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_variant_int__std_basic_string_char__ {
    pub __base: std___cpp2rust_variant_storage_false__int__std_basic_string_char__,
}
impl std_variant_int__std_basic_string_char__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::constructor_1(
            &raw mut (*this).__base,
        );
        std_variant_int__std_basic_string_char__::__copy_20_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::constructor_1(
            &raw mut (*this).__base,
        );
        std_variant_int__std_basic_string_char__::__move_21_0(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
    }
    pub unsafe fn emplace_12_0_const_int_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let args = args.as_ptr() as *const i32;
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__std_basic_string_char__::__construct_19_0_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_144(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut i32,
        );
    }
    pub unsafe fn emplace_12_1_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__std_basic_string_char__::__construct_19_1_class_std_basic_string_char_(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
        }
        return LvalueRef::bind(
            (__cpp2rust_alternative_145(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                as *mut Vec<libc::c_char>,
        );
    }
    unsafe fn __construct_19_0_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let args = args.as_ptr() as *const i32;
        __cpp2rust_construct_84(
            LvalueRef::bind(
                (__cpp2rust_alternative_144(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        __cpp2rust_construct_82(
            LvalueRef::bind(
                (__cpp2rust_alternative_145(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Vec<libc::c_char>,
            ),
            LvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __construct_19_0_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let args = args.as_ptr() as *mut i32;
        __cpp2rust_construct_85(
            LvalueRef::bind(
                (__cpp2rust_alternative_144(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 0_u64 as u8;
    }
    unsafe fn __construct_19_1_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        __cpp2rust_construct_83(
            LvalueRef::bind(
                (__cpp2rust_alternative_145(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut Vec<libc::c_char>,
            ),
            RvalueRef::bind(args),
        );
        (*this).__base.__index = 1_u64 as u8;
    }
    unsafe fn __copy_20_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_int__std_basic_string_char__::__construct_19_0_const_int_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_146(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const i32,
                    ),
                );
            } else {
                std_variant_int__std_basic_string_char__::__copy_20_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_int__std_basic_string_char__::__construct_19_1_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind (  (__cpp2rust_alternative_147 ( LvalueRef ::bind ( & ( * other ) . __base . __all ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
            } else {
                std_variant_int__std_basic_string_char__::__copy_20_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __copy_20_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {}
    }
    unsafe fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        {
            if ((*other).__base.__index as u64) == (0_u64) {
                std_variant_int__std_basic_string_char__::__construct_19_0_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(
                        (__cpp2rust_alternative_144(LvalueRef::bind(&mut (*other).__base.__all)))
                            .as_ptr() as *mut i32,
                    ),
                );
            } else {
                std_variant_int__std_basic_string_char__::__move_21_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        {
            if ((*other).__base.__index as u64) == (1_u64) {
                std_variant_int__std_basic_string_char__::__construct_19_1_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind (  (__cpp2rust_alternative_145 ( LvalueRef ::bind ( & mut ( * other ) . __base . __all ) , ) ).as_ptr() as *mut Vec<libc::c_char>   ) , ) ;
            } else {
                std_variant_int__std_basic_string_char__::__move_21_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        {}
    }
    unsafe fn __emplace_copy_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if ((*other).__base.__index as u64) != (0_u64) {
                std_variant_int__std_basic_string_char__::__emplace_copy_22_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_variant_int__std_basic_string_char__::emplace_12_0_const_int_ref_0(
                    LvalueRef::bind(this),
                    LvalueRef::bind(
                        (__cpp2rust_alternative_146(LvalueRef::bind(&(*other).__base.__all)))
                            .as_ptr() as *const i32,
                    ),
                );
            }
        }
    }
    unsafe fn __emplace_copy_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if ((*other).__base.__index as u64) != (1_u64) {
                std_variant_int__std_basic_string_char__::__emplace_copy_22_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                {
                    temporary!(__tmp_43: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        temporary!(
                            __tmp_43 = (*((__cpp2rust_alternative_147(LvalueRef::bind(
                                &(*other).__base.__all
                            ),))
                            .as_ptr()
                                as *const Vec<libc::c_char>))
                                .clone()
                        );
                        std_variant_int__std_basic_string_char__::emplace_12_1_class_std_basic_string_char__0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_43 ) , )
                    }
                };
            }
        }
    }
    unsafe fn __emplace_copy_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
        }
    }
    unsafe fn __assign_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                (*((__cpp2rust_alternative_144(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32)) = *((__cpp2rust_alternative_146(LvalueRef::bind(
                    &(*other).__base.__all,
                )))
                .as_ptr() as *const i32);
            } else {
                std_variant_int__std_basic_string_char__::__assign_23_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                match (
                    ((__cpp2rust_alternative_147(LvalueRef::bind(&(*other).__base.__all))).as_ptr()
                        as *const Vec<libc::c_char>)
                        as *const Vec<libc::c_char>,
                    ((__cpp2rust_alternative_145(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>,
                ) {
                    (__tmp_44, __tmp_45) => {
                        (*__tmp_45) = (*__tmp_44).clone();
                    }
                };
            } else {
                std_variant_int__std_basic_string_char__::__assign_23_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        {}
    }
    unsafe fn __assign_moved_24_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        {
            if ((*this).__base.__index as u64) == (0_u64) {
                (*((__cpp2rust_alternative_144(LvalueRef::bind(&mut (*this).__base.__all))).as_ptr()
                    as *mut i32)) =
                    *((__cpp2rust_alternative_144(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut i32);
            } else {
                std_variant_int__std_basic_string_char__::__assign_moved_24_1(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        {
            if ((*this).__base.__index as u64) == (1_u64) {
                match (
                    ((__cpp2rust_alternative_145(LvalueRef::bind(&mut (*other).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>,
                    ((__cpp2rust_alternative_145(LvalueRef::bind(&mut (*this).__base.__all)))
                        .as_ptr() as *mut Vec<libc::c_char>)
                        as *mut Vec<libc::c_char>,
                ) {
                    (__tmp_46, __tmp_47) => {
                        (*__tmp_47) = std::mem::replace(&mut (*__tmp_46), vec![0]);
                    }
                };
            } else {
                std_variant_int__std_basic_string_char__::__assign_moved_24_2(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
    }
    unsafe fn __assign_moved_24_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        {}
    }
}
impl CopyAssignable for std_variant_int__std_basic_string_char__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char__> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *const std_variant_int__std_basic_string_char__;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_int__std_basic_string_char__::__assign_23_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            std_variant_int__std_basic_string_char__::__emplace_copy_22_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_variant_int__std_basic_string_char__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_int__std_basic_string_char__>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char__> {
        let this = this.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        let other = other.as_ptr() as *mut std_variant_int__std_basic_string_char__;
        if ((*this).__base.__index as i32) == ((*other).__base.__index as i32) {
            std_variant_int__std_basic_string_char__::__assign_moved_24_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                LvalueRef::bind(&raw mut (*this).__base),
            );
            std_variant_int__std_basic_string_char__::__move_21_0(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_variant_char__short_ {
    pub unsafe fn construct_1(this: *mut Self) {
        std___cpp2rust_variant_storage_true__char__short_::constructor_2_1(
            &raw mut (*this).__base,
            *libcc2rs::LazyStatic::get(&raw mut in_place_index_0),
        );
    }
}
static mut __trivial_148: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __copies_151: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __moves_154: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) });
static mut __copy_assigns_157: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
static mut __move_assigns_160: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && ((true) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_variant_char__short_ {
    pub __base: std___cpp2rust_variant_storage_true__char__short_,
}
impl std_variant_char__short_ {}
pub static mut __cpp2rust_moves_into_variant_163: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { true });
pub static mut __cpp2rust_moves_into_variant_165: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { false });
pub static mut __cpp2rust_is_made_first_167: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe {
        (false)
            || ((((false) && ((::std::mem::size_of::<Vec<libc::c_char>>()) <= (256_usize)))
                || (true))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
pub static mut __cpp2rust_is_made_first_171: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe {
        (true)
            || ((((true) && ((::std::mem::size_of::<i32>()) <= (256_usize))) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true))))
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_unusable {
    __empty: EmptyObject,
}
impl std___cpp2rust_unusable {}
pub static mut __cpp2rust_is_trivial_alternative_131: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (false) && (false) && (false) && (false) && (false) });
pub static mut __cpp2rust_is_trivial_alternative_130: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_150: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
pub static mut __cpp2rust_is_trivial_alternative_149: libcc2rs::LazyStatic<bool> =
    libcc2rs::LazyStatic::new(|| unsafe { (true) && (true) && (true) && (true) && (true) });
impl std___cpp2rust_union_false__int__std_basic_string_char__ {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: std_in_place_index_t_0_) {
        this.write(std___cpp2rust_union_false__int__std_basic_string_char__ { first: 0_i32 });
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__int__std_basic_string_char__ {
    pub none: libc::c_char,
    pub first: i32,
    pub rest: ::std::mem::ManuallyDrop<std___cpp2rust_union_false__std_basic_string_char__>,
}
impl std___cpp2rust_union_false__int__std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(std___cpp2rust_union_false__int__std_basic_string_char__ {
            none: (0 as libc::c_char),
        });
    }
}
impl Destructible for std___cpp2rust_union_false__int__std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char__;
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union std___cpp2rust_union_false__std_basic_string_char__ {
    pub none: libc::c_char,
    pub first: ::std::mem::ManuallyDrop<Vec<libc::c_char>>,
    pub rest: std___cpp2rust_union_false_,
}
impl std___cpp2rust_union_false__std_basic_string_char__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_false_ {
    __empty: u8,
}
impl std___cpp2rust_union_true__char__short_ {
    pub unsafe fn construct_1(this: *mut Self, mut _a0: std_in_place_index_t_0_) {
        this.write(std___cpp2rust_union_true__char__short_ {
            first: (0 as libc::c_char),
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__char__short_ {
    pub none: libc::c_char,
    pub first: libc::c_char,
    pub rest: std___cpp2rust_union_true__short_,
}
impl std___cpp2rust_union_true__char__short_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union std___cpp2rust_union_true__short_ {
    pub none: libc::c_char,
    pub first: i16,
    pub rest: std___cpp2rust_union_true_,
}
impl std___cpp2rust_union_true__short_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union std___cpp2rust_union_true_ {
    __empty: u8,
}
pub unsafe fn __cpp2rust_alternative_144(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char__>,
) -> LvalueRef<i32> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char__;
    {
        return LvalueRef::bind(&mut (*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_145(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char__>,
) -> LvalueRef<Vec<libc::c_char>> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__int__std_basic_string_char__;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_180(LvalueRef::bind(
                &mut (*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_basic_string_char__>()),
            )))
            .as_ptr() as *mut Vec<libc::c_char>,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_180(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char__>,
) -> LvalueRef<Vec<libc::c_char>> {
    let all = all.as_ptr() as *mut std___cpp2rust_union_false__std_basic_string_char__;
    {
        return LvalueRef::bind(
            &mut (*(&raw const (*all).first)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_146(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char__>>,
) -> LvalueRef<Const<i32>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__int__std_basic_string_char__;
    {
        return LvalueRef::bind(&(*all).first);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_147(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char__>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__int__std_basic_string_char__;
    {
        return LvalueRef::bind(
            (__cpp2rust_alternative_181(LvalueRef::bind(
                &(*(&raw const (*all).rest)
                    .cast_mut()
                    .cast::<std___cpp2rust_union_false__std_basic_string_char__>()),
            )))
            .as_ptr() as *const Vec<libc::c_char>,
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_alternative_181(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_basic_string_char__>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let all = all.as_ptr() as *const std___cpp2rust_union_false__std_basic_string_char__;
    {
        return LvalueRef::bind(
            &(*(&raw const (*all).first)
                .cast_mut()
                .cast::<Vec<libc::c_char>>()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_false__int__std_basic_string_char__::construct_1(
            &raw mut (*this).__all,
            index,
        );
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    pub __all: std___cpp2rust_union_false__int__std_basic_string_char__,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_union_false__int__std_basic_string_char__::constructor_1(
            &raw mut (*this).__all,
        );
        (&raw mut (*this).__index).write((18446744073709551615 as usize) as u8);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__destroy_7_0(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__;
        {
            if ((*this).__index as u64) == (0_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                _ = (__cpp2rust_alternative_144(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                    as *mut i32;
            } else {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__destroy_7_1(
                    LvalueRef::bind(this),
                );
            }
        }
    }
    pub unsafe fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__;
        {
            if ((*this).__index as u64) == (1_u64) {
                (*this).__index = (18446744073709551615 as usize) as u8;
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    (__cpp2rust_alternative_145(LvalueRef::bind(&mut (*this).__all))).as_ptr()
                        as *mut Vec<libc::c_char>,
                ));
            } else {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__destroy_7_2(
                    LvalueRef::bind(this),
                );
            }
        }
    }
    pub unsafe fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__;
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_variant_storage_false__int__std_basic_string_char__;
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
            LvalueRef::bind(this),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__all));
    }
}
impl std___cpp2rust_variant_storage_true__char__short_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_true__char__short_::construct_1(&raw mut (*this).__all, index);
        (&raw mut (*this).__index).write(0_u64 as u8);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_variant_storage_true__char__short_ {
    pub __all: std___cpp2rust_union_true__char__short_,
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__char__short_ {}
impl std_variant_int__std_basic_string_char__ {}
impl std_variant_char__short_ {}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot__lambda_at_sizes_of_library_objects_cpp_87_14__ {
    pub buf: [u8; 16],
    pub guard: u8,
}
impl Slot__lambda_at_sizes_of_library_objects_cpp_87_14__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn() -> f64>> {
        let this = this.as_ptr() as *mut Slot__lambda_at_sizes_of_library_objects_cpp_87_14__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut FnPtr<fn() -> f64>)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot__lambda_at_sizes_of_library_objects_cpp_87_14__;
        _ = (Slot__lambda_at_sizes_of_library_objects_cpp_87_14__::get(LvalueRef::bind(this)))
            .as_ptr() as *mut FnPtr<fn() -> f64>;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1_class__lambda_at_sizes_of_library_objects_cpp_87_14__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<FnPtr<fn() -> f64>>,
    ) -> LvalueRef<FnPtr<fn() -> f64>> {
        let this = this.as_ptr() as *mut Slot__lambda_at_sizes_of_library_objects_cpp_87_14__;
        let a = a.as_ptr() as *mut FnPtr<fn() -> f64>;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut FnPtr<fn() -> f64> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write((*a).copy_from());
                __p
            }),
        );
    }
}
impl Default for Slot__lambda_at_sizes_of_library_objects_cpp_87_14__ {
    fn default() -> Self {
        unsafe {
            Slot__lambda_at_sizes_of_library_objects_cpp_87_14__ {
                buf: [0_u8; 16],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot__lambda_at_sizes_of_library_objects_cpp_93_12__ {
    pub buf: [u8; 8],
    pub guard: u8,
}
impl Slot__lambda_at_sizes_of_library_objects_cpp_93_12__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn() -> i32>> {
        let this = this.as_ptr() as *mut Slot__lambda_at_sizes_of_library_objects_cpp_93_12__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut FnPtr<fn() -> i32>)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot__lambda_at_sizes_of_library_objects_cpp_93_12__;
        _ = (Slot__lambda_at_sizes_of_library_objects_cpp_93_12__::get(LvalueRef::bind(this)))
            .as_ptr() as *mut FnPtr<fn() -> i32>;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1_class__lambda_at_sizes_of_library_objects_cpp_93_12__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<FnPtr<fn() -> i32>>,
    ) -> LvalueRef<FnPtr<fn() -> i32>> {
        let this = this.as_ptr() as *mut Slot__lambda_at_sizes_of_library_objects_cpp_93_12__;
        let a = a.as_ptr() as *mut FnPtr<fn() -> i32>;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut FnPtr<fn() -> i32> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write((*a).copy_from());
                __p
            }),
        );
    }
}
impl Default for Slot__lambda_at_sizes_of_library_objects_cpp_93_12__ {
    fn default() -> Self {
        unsafe {
            Slot__lambda_at_sizes_of_library_objects_cpp_93_12__ {
                buf: [0_u8; 8],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_basic_string_char__ {
    pub buf: [u8; 32],
    pub guard: u8,
}
impl Slot_std_basic_string_char__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut Slot_std_basic_string_char__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut Vec<libc::c_char>)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_basic_string_char__;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Slot_std_basic_string_char__::get(LvalueRef::bind(this))).as_ptr()
                as *mut Vec<libc::c_char>,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *mut Slot_std_basic_string_char__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Vec<libc::c_char> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(vec![0]);
                __p
            }),
        );
    }
}
impl Default for Slot_std_basic_string_char__ {
    fn default() -> Self {
        unsafe {
            Slot_std_basic_string_char__ {
                buf: [0_u8; 32],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub buf: [u8; 32],
    pub guard: u8,
}
impl Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub unsafe fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this =  this.as_ptr() as *mut Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  ;
        return LvalueRef ::bind ( & mut ( * ( ( * this ) . buf .as_mut_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ) ;
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  ;
        <std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ as Destructible>::destroy ( LvalueRef::bind(&raw mut ( * ((Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::get ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ) , ) ;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this =  this.as_ptr() as *mut Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  ;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = (  ( * this ) . buf .as_mut_ptr() as *mut ::libc::c_void   ).cast();
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(__p) ;
                __p
            }),
        );
    }
}
impl Default for Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    fn default() -> Self {
        unsafe {
            Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
                buf: [0_u8; 32],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_vector_int__std_allocator_int___ {
    pub buf: [u8; 24],
    pub guard: u8,
}
impl Slot_std_vector_int__std_allocator_int___ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<CxxVector<i32>> {
        let this = this.as_ptr() as *mut Slot_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut CxxVector<i32>)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_vector_int__std_allocator_int___;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Slot_std_vector_int__std_allocator_int___::get(LvalueRef::bind(this))).as_ptr()
                as *mut CxxVector<i32>,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<CxxVector<i32>> {
        let this = this.as_ptr() as *mut Slot_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut CxxVector<i32> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                Constructor::construct(__p, ());
                __p
            }),
        );
    }
}
impl Default for Slot_std_vector_int__std_allocator_int___ {
    fn default() -> Self {
        unsafe {
            Slot_std_vector_int__std_allocator_int___ {
                buf: [0_u8; 24],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_vector_bool__std_allocator_bool___ {
    pub buf: [u8; 40],
    pub guard: u8,
}
impl Slot_std_vector_bool__std_allocator_bool___ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<CxxVector<bool>> {
        let this = this.as_ptr() as *mut Slot_std_vector_bool__std_allocator_bool___;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut CxxVector<bool>)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_vector_bool__std_allocator_bool___;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Slot_std_vector_bool__std_allocator_bool___::get(LvalueRef::bind(this))).as_ptr()
                as *mut CxxVector<bool>,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<CxxVector<bool>> {
        let this = this.as_ptr() as *mut Slot_std_vector_bool__std_allocator_bool___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut CxxVector<bool> =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                Constructor::construct(__p, ());
                __p
            }),
        );
    }
}
impl Default for Slot_std_vector_bool__std_allocator_bool___ {
    fn default() -> Self {
        unsafe {
            Slot_std_vector_bool__std_allocator_bool___ {
                buf: [0_u8; 40],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_function_void_____ {
    pub buf: [u8; 8],
    pub guard: u8,
}
impl Slot_std_function_void_____ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_function_void____> {
        let this = this.as_ptr() as *mut Slot_std_function_void_____;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_function_void____)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_function_void_____;
        <std_function_void____ as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*((Slot_std_function_void_____::get(LvalueRef::bind(this))).as_ptr()
                as *mut std_function_void____)),
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_function_void____> {
        let this = this.as_ptr() as *mut Slot_std_function_void_____;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_function_void____ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(<std_function_void____>::default());
                __p
            }),
        );
    }
}
impl Default for Slot_std_function_void_____ {
    fn default() -> Self {
        unsafe {
            Slot_std_function_void_____ {
                buf: [0_u8; 8],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_shared_ptr_int__ {
    pub buf: [u8; 16],
    pub guard: u8,
}
impl Slot_std_shared_ptr_int__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut Slot_std_shared_ptr_int__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_shared_ptr_int_)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_shared_ptr_int__;
        <std_shared_ptr_int_ as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*((Slot_std_shared_ptr_int__::get(LvalueRef::bind(this))).as_ptr()
                as *mut std_shared_ptr_int_)),
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_ptr() as *mut Slot_std_shared_ptr_int__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_shared_ptr_int_ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(<std_shared_ptr_int_>::default());
                __p
            }),
        );
    }
}
impl Default for Slot_std_shared_ptr_int__ {
    fn default() -> Self {
        unsafe {
            Slot_std_shared_ptr_int__ {
                buf: [0_u8; 16],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_weak_ptr_int__ {
    pub buf: [u8; 16],
    pub guard: u8,
}
impl Slot_std_weak_ptr_int__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_weak_ptr_int_> {
        let this = this.as_ptr() as *mut Slot_std_weak_ptr_int__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_weak_ptr_int_)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_weak_ptr_int__;
        <std_weak_ptr_int_ as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*((Slot_std_weak_ptr_int__::get(LvalueRef::bind(this))).as_ptr()
                as *mut std_weak_ptr_int_)),
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_weak_ptr_int_> {
        let this = this.as_ptr() as *mut Slot_std_weak_ptr_int__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_weak_ptr_int_ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(<std_weak_ptr_int_>::default());
                __p
            }),
        );
    }
}
impl Default for Slot_std_weak_ptr_int__ {
    fn default() -> Self {
        unsafe {
            Slot_std_weak_ptr_int__ {
                buf: [0_u8; 16],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_unique_ptr_int__std_default_delete_int___ {
    pub buf: [u8; 8],
    pub guard: u8,
}
impl Slot_std_unique_ptr_int__std_default_delete_int___ {
    pub unsafe fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_ptr() as *mut Slot_std_unique_ptr_int__std_default_delete_int___;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr() as *mut std_unique_ptr_int__std_default_delete_int__)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_unique_ptr_int__std_default_delete_int___;
        <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*((Slot_std_unique_ptr_int__std_default_delete_int___::get(LvalueRef::bind(
                this,
            )))
            .as_ptr()
                as *mut std_unique_ptr_int__std_default_delete_int__)),
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_ptr() as *mut Slot_std_unique_ptr_int__std_default_delete_int___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_unique_ptr_int__std_default_delete_int__ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_unique_ptr_int__std_default_delete_int__::construct(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_unique_ptr_int__std_default_delete_int___ {
    fn default() -> Self {
        unsafe {
            Slot_std_unique_ptr_int__std_default_delete_int___ {
                buf: [0_u8; 8],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ {
    pub buf: [u8; 24],
    pub guard: u8,
}
impl Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ {
    pub unsafe fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> {
        let this = this.as_ptr()
            as *mut Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr()
                as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get(
                LvalueRef::bind(this),
            ))
            .as_ptr()
                as *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> {
        let this = this.as_ptr()
            as *mut Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___  = (  ( * this ) . buf .as_mut_ptr() as *mut ::libc::c_void   ).cast();
                std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1(__p) ;
                __p
            }),
        );
    }
}
impl Default for Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ {
    fn default() -> Self {
        unsafe {
            Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ {
                buf: [0_u8; 24],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_set_int__std_less_int___std_allocator_int___ {
    pub buf: [u8; 24],
    pub guard: u8,
}
impl Slot_std_set_int__std_less_int___std_allocator_int___ {
    pub unsafe fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_set_int__std_less_int___std_allocator_int__> {
        let this = this.as_ptr() as *mut Slot_std_set_int__std_less_int___std_allocator_int___;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr()
                as *mut std_set_int__std_less_int___std_allocator_int__)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_set_int__std_less_int___std_allocator_int___;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Slot_std_set_int__std_less_int___std_allocator_int___::get(LvalueRef::bind(this)))
                .as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_set_int__std_less_int___std_allocator_int__> {
        let this = this.as_ptr() as *mut Slot_std_set_int__std_less_int___std_allocator_int___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_set_int__std_less_int___std_allocator_int__ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_set_int__std_less_int___std_allocator_int__::constructor_1(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_set_int__std_less_int___std_allocator_int___ {
    fn default() -> Self {
        unsafe {
            Slot_std_set_int__std_less_int___std_allocator_int___ {
                buf: [0_u8; 24],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____
{
    pub buf: [u8; 56],
    pub guard: u8,
}
impl Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____ { pub unsafe fn get ( this: LvalueRef<Self> , ) -> LvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ > { let this =  this.as_ptr() as *mut Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____  ; return LvalueRef ::bind ( & mut ( * ( ( * this ) . buf .as_mut_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ ) ) ) ;
} pub unsafe fn end ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____  ; Destructible::destroy(ReferenceBinding::bind_lvalue( (Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____::get ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___   )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn make_1 ( this: LvalueRef<Self> , ) -> LvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ > { let this =  this.as_ptr() as *mut Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____  ; return LvalueRef ::bind ( & mut ( * { let __p: *mut std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___  = (  ( * this ) . buf .as_mut_ptr() as *mut ::libc::c_void   ).cast(); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1(__p) ;
__p } ) ) ;
} }
impl Default for Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { unsafe { Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____ { buf : [0_u8; 56] , guard : 90_u8 , } } } }
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_optional_int__ {
    pub buf: [u8; 8],
    pub guard: u8,
}
impl Slot_std_optional_int__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_optional_int_> {
        let this = this.as_ptr() as *mut Slot_std_optional_int__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_optional_int_)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_optional_int__;
        _ = (Slot_std_optional_int__::get(LvalueRef::bind(this))).as_ptr()
            as *mut std_optional_int_;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_optional_int_> {
        let this = this.as_ptr() as *mut Slot_std_optional_int__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_optional_int_ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_optional_int_::constructor_1(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_optional_int__ {
    fn default() -> Self {
        unsafe {
            Slot_std_optional_int__ {
                buf: [0_u8; 8],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_optional_std_basic_string_char___ {
    pub buf: [u8; 40],
    pub guard: u8,
}
impl Slot_std_optional_std_basic_string_char___ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = this.as_ptr() as *mut Slot_std_optional_std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr() as *mut std_optional_std_basic_string_char__)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_optional_std_basic_string_char___;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Slot_std_optional_std_basic_string_char___::get(LvalueRef::bind(this))).as_ptr()
                as *mut std_optional_std_basic_string_char__,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = this.as_ptr() as *mut Slot_std_optional_std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_optional_std_basic_string_char__ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_optional_std_basic_string_char__::constructor_1(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_optional_std_basic_string_char___ {
    fn default() -> Self {
        unsafe {
            Slot_std_optional_std_basic_string_char___ {
                buf: [0_u8; 40],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_optional_double__ {
    pub buf: [u8; 16],
    pub guard: u8,
}
impl Slot_std_optional_double__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_optional_double_> {
        let this = this.as_ptr() as *mut Slot_std_optional_double__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_optional_double_)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_optional_double__;
        _ = (Slot_std_optional_double__::get(LvalueRef::bind(this))).as_ptr()
            as *mut std_optional_double_;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_optional_double_> {
        let this = this.as_ptr() as *mut Slot_std_optional_double__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_optional_double_ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_optional_double_::constructor_1(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_optional_double__ {
    fn default() -> Self {
        unsafe {
            Slot_std_optional_double__ {
                buf: [0_u8; 16],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_optional_char__ {
    pub buf: [u8; 2],
    pub guard: u8,
}
impl Slot_std_optional_char__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_optional_char_> {
        let this = this.as_ptr() as *mut Slot_std_optional_char__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_optional_char_)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_optional_char__;
        _ = (Slot_std_optional_char__::get(LvalueRef::bind(this))).as_ptr()
            as *mut std_optional_char_;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_optional_char_> {
        let this = this.as_ptr() as *mut Slot_std_optional_char__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_optional_char_ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_optional_char_::constructor_1(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_optional_char__ {
    fn default() -> Self {
        unsafe {
            Slot_std_optional_char__ {
                buf: [0_u8; 2],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_variant_int__std_basic_string_char___ {
    pub buf: [u8; 40],
    pub guard: u8,
}
impl Slot_std_variant_int__std_basic_string_char___ {
    pub unsafe fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char__> {
        let this = this.as_ptr() as *mut Slot_std_variant_int__std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr() as *mut std_variant_int__std_basic_string_char__)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_variant_int__std_basic_string_char___;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Slot_std_variant_int__std_basic_string_char___::get(LvalueRef::bind(this))).as_ptr()
                as *mut std_variant_int__std_basic_string_char__,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char__> {
        let this = this.as_ptr() as *mut Slot_std_variant_int__std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_variant_int__std_basic_string_char__ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_variant_int__std_basic_string_char__::construct(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_variant_int__std_basic_string_char___ {
    fn default() -> Self {
        unsafe {
            Slot_std_variant_int__std_basic_string_char___ {
                buf: [0_u8; 40],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(2))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_variant_char__short__ {
    pub buf: [u8; 4],
    pub guard: u8,
}
impl Slot_std_variant_char__short__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_variant_char__short_> {
        let this = this.as_ptr() as *mut Slot_std_variant_char__short__;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr() as *mut std_variant_char__short_)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_variant_char__short__;
        _ = (Slot_std_variant_char__short__::get(LvalueRef::bind(this))).as_ptr()
            as *mut std_variant_char__short_;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_variant_char__short_> {
        let this = this.as_ptr() as *mut Slot_std_variant_char__short__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_variant_char__short_ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_variant_char__short_::construct_1(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_variant_char__short__ {
    fn default() -> Self {
        unsafe {
            Slot_std_variant_char__short__ {
                buf: [0_u8; 4],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_pair_char__int__ {
    pub buf: [u8; 8],
    pub guard: u8,
}
impl Slot_std_pair_char__int__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<(libc::c_char, i32)> {
        let this = this.as_ptr() as *mut Slot_std_pair_char__int__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut (libc::c_char, i32))));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_pair_char__int__;
        _ = (Slot_std_pair_char__int__::get(LvalueRef::bind(this))).as_ptr()
            as *mut (libc::c_char, i32);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<(libc::c_char, i32)> {
        let this = this.as_ptr() as *mut Slot_std_pair_char__int__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut (libc::c_char, i32) =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write((0 as libc::c_char, 0_i32));
                __p
            }),
        );
    }
}
impl Default for Slot_std_pair_char__int__ {
    fn default() -> Self {
        unsafe {
            Slot_std_pair_char__int__ {
                buf: [0_u8; 8],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_pair_int__std_basic_string_char___ {
    pub buf: [u8; 40],
    pub guard: u8,
}
impl Slot_std_pair_int__std_basic_string_char___ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<(i32, Vec<libc::c_char>)> {
        let this = this.as_ptr() as *mut Slot_std_pair_int__std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr() as *mut (i32, Vec<libc::c_char>))),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_pair_int__std_basic_string_char___;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Slot_std_pair_int__std_basic_string_char___::get(LvalueRef::bind(this))).as_ptr()
                as *mut (i32, Vec<libc::c_char>),
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<(i32, Vec<libc::c_char>)> {
        let this = this.as_ptr() as *mut Slot_std_pair_int__std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut (i32, Vec<libc::c_char>) =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write((0_i32, vec![0]));
                __p
            }),
        );
    }
}
impl Default for Slot_std_pair_int__std_basic_string_char___ {
    fn default() -> Self {
        unsafe {
            Slot_std_pair_int__std_basic_string_char___ {
                buf: [0_u8; 40],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_tuple_char__int__char__ {
    pub buf: [u8; 12],
    pub guard: u8,
}
impl Slot_std_tuple_char__int__char__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_tuple_char__int__char_> {
        let this = this.as_ptr() as *mut Slot_std_tuple_char__int__char__;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr() as *mut std_tuple_char__int__char_)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_tuple_char__int__char__;
        _ = (Slot_std_tuple_char__int__char__::get(LvalueRef::bind(this))).as_ptr()
            as *mut std_tuple_char__int__char_;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_tuple_char__int__char_> {
        let this = this.as_ptr() as *mut Slot_std_tuple_char__int__char__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_tuple_char__int__char_ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_tuple_char__int__char_::construct(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_tuple_char__int__char__ {
    fn default() -> Self {
        unsafe {
            Slot_std_tuple_char__int__char__ {
                buf: [0_u8; 12],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_tuple_std_basic_string_char___int__ {
    pub buf: [u8; 40],
    pub guard: u8,
}
impl Slot_std_tuple_std_basic_string_char___int__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_tuple_std_basic_string_char___int_> {
        let this = this.as_ptr() as *mut Slot_std_tuple_std_basic_string_char___int__;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr() as *mut std_tuple_std_basic_string_char___int_)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_tuple_std_basic_string_char___int__;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Slot_std_tuple_std_basic_string_char___int__::get(LvalueRef::bind(this))).as_ptr()
                as *mut std_tuple_std_basic_string_char___int_,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_tuple_std_basic_string_char___int_> {
        let this = this.as_ptr() as *mut Slot_std_tuple_std_basic_string_char___int__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_tuple_std_basic_string_char___int_ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_tuple_std_basic_string_char___int_::construct(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_tuple_std_basic_string_char___int__ {
    fn default() -> Self {
        unsafe {
            Slot_std_tuple_std_basic_string_char___int__ {
                buf: [0_u8; 40],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_deque_int__std_allocator_int___ {
    pub buf: [u8; 40],
    pub guard: u8,
}
impl Slot_std_deque_int__std_allocator_int___ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut Slot_std_deque_int__std_allocator_int___;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr() as *mut std_deque_int__std_allocator_int__)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_deque_int__std_allocator_int___;
        <std_deque_int__std_allocator_int__ as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*((Slot_std_deque_int__std_allocator_int___::get(LvalueRef::bind(this)))
                .as_ptr() as *mut std_deque_int__std_allocator_int__)),
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut Slot_std_deque_int__std_allocator_int___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_deque_int__std_allocator_int__ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_deque_int__std_allocator_int__::constructor_1(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_deque_int__std_allocator_int___ {
    fn default() -> Self {
        unsafe {
            Slot_std_deque_int__std_allocator_int___ {
                buf: [0_u8; 40],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_list_int__std_allocator_int___ {
    pub buf: [u8; 24],
    pub guard: u8,
}
impl Slot_std_list_int__std_allocator_int___ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut Slot_std_list_int__std_allocator_int___;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr() as *mut std_list_int__std_allocator_int__)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_list_int__std_allocator_int___;
        <std_list_int__std_allocator_int__ as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*((Slot_std_list_int__std_allocator_int___::get(LvalueRef::bind(this)))
                .as_ptr() as *mut std_list_int__std_allocator_int__)),
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut Slot_std_list_int__std_allocator_int___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_list_int__std_allocator_int__ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_list_int__std_allocator_int__::constructor_1(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_list_int__std_allocator_int___ {
    fn default() -> Self {
        unsafe {
            Slot_std_list_int__std_allocator_int___ {
                buf: [0_u8; 24],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_any_ {
    pub buf: [u8; 8],
    pub guard: u8,
}
impl Slot_std_any_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_any> {
        let this = this.as_ptr() as *mut Slot_std_any_;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_any)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_any_;
        <std_any as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*((Slot_std_any_::get(LvalueRef::bind(this))).as_ptr() as *mut std_any)),
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_any> {
        let this = this.as_ptr() as *mut Slot_std_any_;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_any = ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(<std_any>::default());
                __p
            }),
        );
    }
}
impl Default for Slot_std_any_ {
    fn default() -> Self {
        unsafe {
            Slot_std_any_ {
                buf: [0_u8; 8],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_basic_string_view_char__std_char_traits_char___ {
    pub buf: [u8; 16],
    pub guard: u8,
}
impl Slot_std_basic_string_view_char__std_char_traits_char___ {
    pub unsafe fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_string_view_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut Slot_std_basic_string_view_char__std_char_traits_char___;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr()
                as *mut std_basic_string_view_char__std_char_traits_char__)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_basic_string_view_char__std_char_traits_char___;
        _ = (Slot_std_basic_string_view_char__std_char_traits_char___::get(LvalueRef::bind(this)))
            .as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_string_view_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut Slot_std_basic_string_view_char__std_char_traits_char___;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_basic_string_view_char__std_char_traits_char__ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(<std_basic_string_view_char__std_char_traits_char__>::default());
                __p
            }),
        );
    }
}
impl Default for Slot_std_basic_string_view_char__std_char_traits_char___ {
    fn default() -> Self {
        unsafe {
            Slot_std_basic_string_view_char__std_char_traits_char___ {
                buf: [0_u8; 16],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(4))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_complex_float__ {
    pub buf: [u8; 8],
    pub guard: u8,
}
impl Slot_std_complex_float__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_complex_float_> {
        let this = this.as_ptr() as *mut Slot_std_complex_float__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_complex_float_)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_complex_float__;
        _ = (Slot_std_complex_float__::get(LvalueRef::bind(this))).as_ptr()
            as *mut std_complex_float_;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_complex_float_> {
        let this = this.as_ptr() as *mut Slot_std_complex_float__;
        return LvalueRef::bind({
            temporary!(__tmp_48: f32 = ZeroInitialization::zero_init());
            temporary!(__tmp_49: f32 = ZeroInitialization::zero_init());
            &mut (*{
                let __p: *mut std_complex_float_ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_complex_float_::constructor_1(
                    __p,
                    LvalueRef::bind(temporary!(__tmp_48 = 0_f32)),
                    LvalueRef::bind(temporary!(__tmp_49 = 0_f32)),
                );
                __p
            })
        });
    }
}
impl Default for Slot_std_complex_float__ {
    fn default() -> Self {
        unsafe {
            Slot_std_complex_float__ {
                buf: [0_u8; 8],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_mutex_ {
    pub buf: [u8; 40],
    pub guard: u8,
}
impl Slot_std_mutex_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_mutex> {
        let this = this.as_ptr() as *mut Slot_std_mutex_;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_mutex)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_mutex_;
        <std_mutex as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*((Slot_std_mutex_::get(LvalueRef::bind(this))).as_ptr() as *mut std_mutex)),
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_mutex> {
        let this = this.as_ptr() as *mut Slot_std_mutex_;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_mutex = ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_mutex::constructor_1(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_mutex_ {
    fn default() -> Self {
        unsafe {
            Slot_std_mutex_ {
                buf: [0_u8; 40],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_thread_ {
    pub buf: [u8; 8],
    pub guard: u8,
}
impl Slot_std_thread_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_thread> {
        let this = this.as_ptr() as *mut Slot_std_thread_;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_thread)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_thread_;
        <std_thread as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*((Slot_std_thread_::get(LvalueRef::bind(this))).as_ptr()
                as *mut std_thread)),
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_thread> {
        let this = this.as_ptr() as *mut Slot_std_thread_;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_thread = ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(<std_thread>::default());
                __p
            }),
        );
    }
}
impl Default for Slot_std_thread_ {
    fn default() -> Self {
        unsafe {
            Slot_std_thread_ {
                buf: [0_u8; 8],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_future_int__ {
    pub buf: [u8; 16],
    pub guard: u8,
}
impl Slot_std_future_int__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_future_int_> {
        let this = this.as_ptr() as *mut Slot_std_future_int__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_future_int_)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_future_int__;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Slot_std_future_int__::get(LvalueRef::bind(this))).as_ptr() as *mut std_future_int_,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_future_int_> {
        let this = this.as_ptr() as *mut Slot_std_future_int__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_future_int_ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(<std_future_int_>::default());
                __p
            }),
        );
    }
}
impl Default for Slot_std_future_int__ {
    fn default() -> Self {
        unsafe {
            Slot_std_future_int__ {
                buf: [0_u8; 16],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_promise_int__ {
    pub buf: [u8; 16],
    pub guard: u8,
}
impl Slot_std_promise_int__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<std_promise_int_> {
        let this = this.as_ptr() as *mut Slot_std_promise_int__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut std_promise_int_)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_promise_int__;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Slot_std_promise_int__::get(LvalueRef::bind(this))).as_ptr() as *mut std_promise_int_,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_promise_int_> {
        let this = this.as_ptr() as *mut Slot_std_promise_int__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_promise_int_ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_promise_int_::constructor_1(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_promise_int__ {
    fn default() -> Self {
        unsafe {
            Slot_std_promise_int__ {
                buf: [0_u8; 16],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_optional_std_vector_int__std_allocator_int____ {
    pub buf: [u8; 32],
    pub guard: u8,
}
impl Slot_std_optional_std_vector_int__std_allocator_int____ {
    pub unsafe fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_optional_std_vector_int__std_allocator_int___> {
        let this = this.as_ptr() as *mut Slot_std_optional_std_vector_int__std_allocator_int____;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr()
                as *mut std_optional_std_vector_int__std_allocator_int___)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_optional_std_vector_int__std_allocator_int____;
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Slot_std_optional_std_vector_int__std_allocator_int____::get(LvalueRef::bind(this)))
                .as_ptr() as *mut std_optional_std_vector_int__std_allocator_int___,
        ));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_optional_std_vector_int__std_allocator_int___> {
        let this = this.as_ptr() as *mut Slot_std_optional_std_vector_int__std_allocator_int____;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_optional_std_vector_int__std_allocator_int___ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_optional_std_vector_int__std_allocator_int___::constructor_1(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_optional_std_vector_int__std_allocator_int____ {
    fn default() -> Self {
        unsafe {
            Slot_std_optional_std_vector_int__std_allocator_int____ {
                buf: [0_u8; 32],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_Small_ {
    pub buf: [u8; 16],
    pub guard: u8,
}
impl Slot_Small_ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<Small> {
        let this = this.as_ptr() as *mut Slot_Small_;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut Small)));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_Small_;
        _ = (Slot_Small_::get(LvalueRef::bind(this))).as_ptr() as *mut Small;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<Small> {
        let this = this.as_ptr() as *mut Slot_Small_;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Small = ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(<Small>::default());
                __p
            }),
        );
    }
}
impl Default for Slot_Small_ {
    fn default() -> Self {
        unsafe {
            Slot_Small_ {
                buf: [0_u8; 16],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_array_char__3__ {
    pub buf: [u8; 3],
    pub guard: u8,
}
impl Slot_std_array_char__3__ {
    pub unsafe fn get(this: LvalueRef<Self>) -> LvalueRef<[libc::c_char; 3]> {
        let this = this.as_ptr() as *mut Slot_std_array_char__3__;
        return LvalueRef::bind(&mut (*((*this).buf.as_mut_ptr() as *mut [libc::c_char; 3])));
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_array_char__3__;
        _ = (Slot_std_array_char__3__::get(LvalueRef::bind(this))).as_ptr()
            as *mut [libc::c_char; 3];
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(this: LvalueRef<Self>) -> LvalueRef<[libc::c_char; 3]> {
        let this = this.as_ptr() as *mut Slot_std_array_char__3__;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut [libc::c_char; 3] =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                (__p).write(std::array::from_fn::<_, 3, _>(|_| (0 as libc::c_char)));
                __p
            }),
        );
    }
}
impl Default for Slot_std_array_char__3__ {
    fn default() -> Self {
        unsafe {
            Slot_std_array_char__3__ {
                buf: [0_u8; 3],
                guard: 90_u8,
            }
        }
    }
}
#[repr(C, align(8))]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Slot_std_unique_ptr_int__std_function_void__int_ptr____ {
    pub buf: [u8; 16],
    pub guard: u8,
}
impl Slot_std_unique_ptr_int__std_function_void__int_ptr____ {
    pub unsafe fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_function_void__int_ptr___> {
        let this = this.as_ptr() as *mut Slot_std_unique_ptr_int__std_function_void__int_ptr____;
        return LvalueRef::bind(
            &mut (*((*this).buf.as_mut_ptr()
                as *mut std_unique_ptr_int__std_function_void__int_ptr___)),
        );
    }
    pub unsafe fn end(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Slot_std_unique_ptr_int__std_function_void__int_ptr____;
        <std_unique_ptr_int__std_function_void__int_ptr___ as Destructible>::destroy(
            LvalueRef::bind(
                &raw mut (*((Slot_std_unique_ptr_int__std_function_void__int_ptr____::get(
                    LvalueRef::bind(this),
                ))
                .as_ptr()
                    as *mut std_unique_ptr_int__std_function_void__int_ptr___)),
            ),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_function_void__int_ptr___> {
        let this = this.as_ptr() as *mut Slot_std_unique_ptr_int__std_function_void__int_ptr____;
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut std_unique_ptr_int__std_function_void__int_ptr___ =
                    ((*this).buf.as_mut_ptr() as *mut ::libc::c_void).cast();
                std_unique_ptr_int__std_function_void__int_ptr___::construct(__p);
                __p
            }),
        );
    }
}
impl Default for Slot_std_unique_ptr_int__std_function_void__int_ptr____ {
    fn default() -> Self {
        unsafe {
            Slot_std_unique_ptr_int__std_function_void__int_ptr____ {
                buf: [0_u8; 16],
                guard: 90_u8,
            }
        }
    }
}
pub unsafe fn check_182(mut name: *const libc::c_char) {
    let mut s: [Slot_std_basic_string_char__; 2] = [<Slot_std_basic_string_char__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_basic_string_char__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_basic_string_char__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_184(mut name: *const libc::c_char) {
    let mut s : [ Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ ; 2] = [<Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default(); 2] ;
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::make_1(
        LvalueRef::bind(&raw mut s[(0) as usize]),
    );
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::end(
        LvalueRef::bind(&raw mut s[(0) as usize]),
    );
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_186(mut name: *const libc::c_char) {
    let mut s: [Slot_std_vector_int__std_allocator_int___; 2] =
        [<Slot_std_vector_int__std_allocator_int___>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_vector_int__std_allocator_int___::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_vector_int__std_allocator_int___::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_188(mut name: *const libc::c_char) {
    let mut s: [Slot_std_vector_bool__std_allocator_bool___; 2] =
        [<Slot_std_vector_bool__std_allocator_bool___>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_vector_bool__std_allocator_bool___::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_vector_bool__std_allocator_bool___::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_190(mut name: *const libc::c_char) {
    let mut s: [Slot_std_function_void_____; 2] = [<Slot_std_function_void_____>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_function_void_____::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_function_void_____::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_192(mut name: *const libc::c_char) {
    let mut s: [Slot_std_shared_ptr_int__; 2] = [<Slot_std_shared_ptr_int__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_shared_ptr_int__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_shared_ptr_int__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_194(mut name: *const libc::c_char) {
    let mut s: [Slot_std_weak_ptr_int__; 2] = [<Slot_std_weak_ptr_int__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_weak_ptr_int__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_weak_ptr_int__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_196(mut name: *const libc::c_char) {
    let mut s: [Slot_std_unique_ptr_int__std_default_delete_int___; 2] =
        [<Slot_std_unique_ptr_int__std_default_delete_int___>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_unique_ptr_int__std_default_delete_int___::make_1(LvalueRef::bind(
        &raw mut s[(0) as usize],
    ));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_unique_ptr_int__std_default_delete_int___::end(LvalueRef::bind(
        &raw mut s[(0) as usize],
    ));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_198(mut name: *const libc::c_char) {
    let mut s: [Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____;
        2] =
        [<Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____>::default(
        ); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::make_1(
        LvalueRef::bind(&raw mut s[(0) as usize]),
    );
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::end(
        LvalueRef::bind(&raw mut s[(0) as usize]),
    );
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_200(mut name: *const libc::c_char) {
    let mut s: [Slot_std_set_int__std_less_int___std_allocator_int___; 2] =
        [<Slot_std_set_int__std_less_int___std_allocator_int___>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_set_int__std_less_int___std_allocator_int___::make_1(LvalueRef::bind(
        &raw mut s[(0) as usize],
    ));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_set_int__std_less_int___std_allocator_int___::end(LvalueRef::bind(
        &raw mut s[(0) as usize],
    ));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_202(mut name: *const libc::c_char) {
    let mut s : [ Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____ ; 2] = [<Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____ >::default(); 2] ;
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____::make_1 ( LvalueRef::bind(&raw mut s [ ( 0 ) as usize ] ) , ) ;
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____::end ( LvalueRef::bind(&raw mut s [ ( 0 ) as usize ] ) , ) ;
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_204(mut name: *const libc::c_char) {
    let mut s: [Slot_std_optional_int__; 2] = [<Slot_std_optional_int__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_optional_int__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_optional_int__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_206(mut name: *const libc::c_char) {
    let mut s: [Slot_std_optional_std_basic_string_char___; 2] =
        [<Slot_std_optional_std_basic_string_char___>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_optional_std_basic_string_char___::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_optional_std_basic_string_char___::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_208(mut name: *const libc::c_char) {
    let mut s: [Slot_std_optional_double__; 2] = [<Slot_std_optional_double__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_optional_double__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_optional_double__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_210(mut name: *const libc::c_char) {
    let mut s: [Slot_std_optional_char__; 2] = [<Slot_std_optional_char__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_optional_char__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_optional_char__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_212(mut name: *const libc::c_char) {
    let mut s: [Slot_std_variant_int__std_basic_string_char___; 2] =
        [<Slot_std_variant_int__std_basic_string_char___>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_variant_int__std_basic_string_char___::make_1(LvalueRef::bind(
        &raw mut s[(0) as usize],
    ));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_variant_int__std_basic_string_char___::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_214(mut name: *const libc::c_char) {
    let mut s: [Slot_std_variant_char__short__; 2] =
        [<Slot_std_variant_char__short__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_variant_char__short__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_variant_char__short__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_216(mut name: *const libc::c_char) {
    let mut s: [Slot_std_pair_char__int__; 2] = [<Slot_std_pair_char__int__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_pair_char__int__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_pair_char__int__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_218(mut name: *const libc::c_char) {
    let mut s: [Slot_std_pair_int__std_basic_string_char___; 2] =
        [<Slot_std_pair_int__std_basic_string_char___>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_pair_int__std_basic_string_char___::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_pair_int__std_basic_string_char___::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_220(mut name: *const libc::c_char) {
    let mut s: [Slot_std_tuple_char__int__char__; 2] =
        [<Slot_std_tuple_char__int__char__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_tuple_char__int__char__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_tuple_char__int__char__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_222(mut name: *const libc::c_char) {
    let mut s: [Slot_std_tuple_std_basic_string_char___int__; 2] =
        [<Slot_std_tuple_std_basic_string_char___int__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_tuple_std_basic_string_char___int__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_tuple_std_basic_string_char___int__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_224(mut name: *const libc::c_char) {
    let mut s: [Slot_std_deque_int__std_allocator_int___; 2] =
        [<Slot_std_deque_int__std_allocator_int___>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_deque_int__std_allocator_int___::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_deque_int__std_allocator_int___::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_226(mut name: *const libc::c_char) {
    let mut s: [Slot_std_list_int__std_allocator_int___; 2] =
        [<Slot_std_list_int__std_allocator_int___>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_list_int__std_allocator_int___::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_list_int__std_allocator_int___::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_228(mut name: *const libc::c_char) {
    let mut s: [Slot_std_any_; 2] = [<Slot_std_any_>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_any_::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_any_::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_230(mut name: *const libc::c_char) {
    let mut s: [Slot_std_basic_string_view_char__std_char_traits_char___; 2] =
        [<Slot_std_basic_string_view_char__std_char_traits_char___>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_basic_string_view_char__std_char_traits_char___::make_1(LvalueRef::bind(
        &raw mut s[(0) as usize],
    ));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_basic_string_view_char__std_char_traits_char___::end(LvalueRef::bind(
        &raw mut s[(0) as usize],
    ));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_232(mut name: *const libc::c_char) {
    let mut s: [Slot_std_complex_float__; 2] = [<Slot_std_complex_float__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_complex_float__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_complex_float__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_234(mut name: *const libc::c_char) {
    let mut s: [Slot_std_mutex_; 2] = [<Slot_std_mutex_>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_mutex_::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_mutex_::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_236(mut name: *const libc::c_char) {
    let mut s: [Slot_std_thread_; 2] = [<Slot_std_thread_>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_thread_::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_thread_::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_238(mut name: *const libc::c_char) {
    let mut s: [Slot_std_future_int__; 2] = [<Slot_std_future_int__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_future_int__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_future_int__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_240(mut name: *const libc::c_char) {
    let mut s: [Slot_std_promise_int__; 2] = [<Slot_std_promise_int__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_promise_int__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_promise_int__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_242(mut name: *const libc::c_char) {
    let mut s: [Slot_std_optional_std_vector_int__std_allocator_int____; 2] =
        [<Slot_std_optional_std_vector_int__std_allocator_int____>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_optional_std_vector_int__std_allocator_int____::make_1(LvalueRef::bind(
        &raw mut s[(0) as usize],
    ));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_optional_std_vector_int__std_allocator_int____::end(LvalueRef::bind(
        &raw mut s[(0) as usize],
    ));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_244(mut name: *const libc::c_char) {
    let mut s: [Slot_Small_; 2] = [<Slot_Small_>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_Small_::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_Small_::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_246(mut name: *const libc::c_char) {
    let mut s: [Slot_std_array_char__3__; 2] = [<Slot_std_array_char__3__>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_array_char__3__::make_1(LvalueRef::bind(&raw mut s[(0) as usize]));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_array_char__3__::end(LvalueRef::bind(&raw mut s[(0) as usize]));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
pub unsafe fn check_248(mut name: *const libc::c_char) {
    let mut s: [Slot_std_unique_ptr_int__std_function_void__int_ptr____; 2] =
        [<Slot_std_unique_ptr_int__std_function_void__int_ptr____>::default(); 2];
    s[(1) as usize].buf[(0) as usize] = 7_u8;
    Slot_std_unique_ptr_int__std_function_void__int_ptr____::make_1(LvalueRef::bind(
        &raw mut s[(0) as usize],
    ));
    let mut ok: i32 = (((s[(0) as usize].guard as i32) == (90))
        && ((s[(1) as usize].buf[(0) as usize] as i32) == (7))) as i32;
    Slot_std_unique_ptr_int__std_function_void__int_ptr____::end(LvalueRef::bind(
        &raw mut s[(0) as usize],
    ));
    libc::printf(c"%s %d\n".as_ptr() as *const libc::c_char, name, ok);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_183 {
    pub v: Vec<libc::c_char>,
}
impl W_183 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_183>) {
        let _a0 = _a0.as_ptr() as *mut W_183;
        (&raw mut (*this).v).write(std::mem::replace(&mut (*_a0).v, vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(vec![0]);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_185 {
    pub v: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
}
impl W_185 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_185>>) {
        let _a0 = _a0.as_ptr() as *const W_185;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            &raw mut (*this).v,
            LvalueRef::bind(&(*_a0).v),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_185>) {
        let _a0 = _a0.as_ptr() as *mut W_185;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            &raw mut (*this).v,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_187 {
    pub v: CxxVector<i32>,
}
impl W_187 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_187>) {
        let _a0 = _a0.as_ptr() as *mut W_187;
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).v, ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_189 {
    pub v: CxxVector<bool>,
}
impl W_189 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_189>) {
        let _a0 = _a0.as_ptr() as *mut W_189;
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).v, ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_191 {
    pub v: std_function_void____,
}
impl W_191 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_191>>) {
        let _a0 = _a0.as_ptr() as *const W_191;
        std_function_void____::constructor_3(&raw mut (*this).v, LvalueRef::bind(&(*_a0).v));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_191>) {
        let _a0 = _a0.as_ptr() as *mut W_191;
        std_function_void____::constructor_4(&raw mut (*this).v, RvalueRef::bind(&mut (*_a0).v));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_191 {
    fn default() -> Self {
        unsafe {
            W_191 {
                v: <std_function_void____>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_193 {
    pub v: std_shared_ptr_int_,
}
impl W_193 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_193>>) {
        let _a0 = _a0.as_ptr() as *const W_193;
        std_shared_ptr_int_::constructor_9(&raw mut (*this).v, LvalueRef::bind(&(*_a0).v));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_193>) {
        let _a0 = _a0.as_ptr() as *mut W_193;
        std_shared_ptr_int_::constructor_11(&raw mut (*this).v, RvalueRef::bind(&mut (*_a0).v));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_193 {
    fn default() -> Self {
        unsafe {
            W_193 {
                v: <std_shared_ptr_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_195 {
    pub v: std_weak_ptr_int_,
}
impl W_195 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_195>>) {
        let _a0 = _a0.as_ptr() as *const W_195;
        std_weak_ptr_int_::constructor_2(&raw mut (*this).v, LvalueRef::bind(&(*_a0).v));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_195>) {
        let _a0 = _a0.as_ptr() as *mut W_195;
        std_weak_ptr_int_::constructor_5(&raw mut (*this).v, RvalueRef::bind(&mut (*_a0).v));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_195 {
    fn default() -> Self {
        unsafe {
            W_195 {
                v: <std_weak_ptr_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct W_197 {
    pub v: std_unique_ptr_int__std_default_delete_int__,
}
impl W_197 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_197>) {
        let _a0 = _a0.as_ptr() as *mut W_197;
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_int__std_default_delete_int__::construct(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_199 {
    pub v: std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
}
impl W_199 {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1(
            &raw mut (*this).v,
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_199>>) {
        let _a0 = _a0.as_ptr() as *const W_199;
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_3(
            &raw mut (*this).v,
            LvalueRef::bind(&(*_a0).v),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_199>) {
        let _a0 = _a0.as_ptr() as *mut W_199;
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_4(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_201 {
    pub v: std_set_int__std_less_int___std_allocator_int__,
}
impl W_201 {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_set_int__std_less_int___std_allocator_int__::constructor_1(&raw mut (*this).v);
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_201>>) {
        let _a0 = _a0.as_ptr() as *const W_201;
        std_set_int__std_less_int___std_allocator_int__::constructor_3(
            &raw mut (*this).v,
            LvalueRef::bind(&(*_a0).v),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_201>) {
        let _a0 = _a0.as_ptr() as *mut W_201;
        std_set_int__std_less_int___std_allocator_int__::constructor_4(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_203 { pub v : std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ , }
impl W_203 {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1(&raw mut (*this).v) ;
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_203>>) {
        let _a0 = _a0.as_ptr() as *const W_203;
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_3(&raw mut (*this).v, LvalueRef::bind(& ( * _a0 ) . v )) ;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_203>) {
        let _a0 = _a0.as_ptr() as *mut W_203;
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_4(&raw mut (*this).v, RvalueRef::bind(& mut ( * _a0 ) . v )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct W_205 {
    pub v: std_optional_int_,
}
impl W_205 {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_optional_int_::constructor_1(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_207 {
    pub v: std_optional_std_basic_string_char__,
}
impl W_207 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_207>>) {
        let _a0 = _a0.as_ptr() as *const W_207;
        std_optional_std_basic_string_char__::constructor_4(
            &raw mut (*this).v,
            LvalueRef::bind(&(*_a0).v),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_207>) {
        let _a0 = _a0.as_ptr() as *mut W_207;
        std_optional_std_basic_string_char__::constructor_5(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_optional_std_basic_string_char__::constructor_1(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct W_209 {
    pub v: std_optional_double_,
}
impl W_209 {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_optional_double_::constructor_1(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct W_211 {
    pub v: std_optional_char_,
}
impl W_211 {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_optional_char_::constructor_1(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_213 {
    pub v: std_variant_int__std_basic_string_char__,
}
impl W_213 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_213>>) {
        let _a0 = _a0.as_ptr() as *const W_213;
        std_variant_int__std_basic_string_char__::constructor_2(
            &raw mut (*this).v,
            LvalueRef::bind(&(*_a0).v),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_213>) {
        let _a0 = _a0.as_ptr() as *mut W_213;
        std_variant_int__std_basic_string_char__::constructor_3(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_variant_int__std_basic_string_char__::construct(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct W_215 {
    pub v: std_variant_char__short_,
}
impl W_215 {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_variant_char__short_::construct_1(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
pub struct W_217 {
    pub v: (libc::c_char, i32),
}
impl W_217 {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write((0 as libc::c_char, 0_i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_219 {
    pub v: (i32, Vec<libc::c_char>),
}
impl W_219 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_219>) {
        let _a0 = _a0.as_ptr() as *mut W_219;
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write((0_i32, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct W_221 {
    pub v: std_tuple_char__int__char_,
}
impl W_221 {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_tuple_char__int__char_::construct(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_223 {
    pub v: std_tuple_std_basic_string_char___int_,
}
impl W_223 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_223>) {
        let _a0 = _a0.as_ptr() as *mut W_223;
        std_tuple_std_basic_string_char___int_::constructor_5(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_tuple_std_basic_string_char___int_::construct(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_225 {
    pub v: std_deque_int__std_allocator_int__,
}
impl W_225 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_225>>) {
        let _a0 = _a0.as_ptr() as *const W_225;
        std_deque_int__std_allocator_int__::constructor_7(
            &raw mut (*this).v,
            LvalueRef::bind(&(*_a0).v),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_225>) {
        let _a0 = _a0.as_ptr() as *mut W_225;
        std_deque_int__std_allocator_int__::constructor_9(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_deque_int__std_allocator_int__::constructor_1(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_227 {
    pub v: std_list_int__std_allocator_int__,
}
impl W_227 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_227>>) {
        let _a0 = _a0.as_ptr() as *const W_227;
        std_list_int__std_allocator_int__::constructor_7(
            &raw mut (*this).v,
            LvalueRef::bind(&(*_a0).v),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_227>) {
        let _a0 = _a0.as_ptr() as *mut W_227;
        std_list_int__std_allocator_int__::constructor_9(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_list_int__std_allocator_int__::constructor_1(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_229 {
    pub v: std_any,
}
impl W_229 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_229>>) {
        let _a0 = _a0.as_ptr() as *const W_229;
        std_any::constructor_2(&raw mut (*this).v, LvalueRef::bind(&(*_a0).v));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_229>) {
        let _a0 = _a0.as_ptr() as *mut W_229;
        std_any::constructor_3(&raw mut (*this).v, RvalueRef::bind(&mut (*_a0).v));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_229 {
    fn default() -> Self {
        unsafe {
            W_229 {
                v: <std_any>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct W_231 {
    pub v: std_basic_string_view_char__std_char_traits_char__,
}
impl W_231 {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_231 {
    fn default() -> Self {
        unsafe {
            W_231 {
                v: <std_basic_string_view_char__std_char_traits_char__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct W_233 {
    pub v: std_complex_float_,
}
impl W_233 {
    pub unsafe fn constructor_1(this: *mut Self) {
        {
            temporary!(__tmp_50: f32 = ZeroInitialization::zero_init());
            temporary!(__tmp_51: f32 = ZeroInitialization::zero_init());
            std_complex_float_::constructor_1(
                &raw mut (*this).v,
                LvalueRef::bind(temporary!(__tmp_50 = 0_f32)),
                LvalueRef::bind(temporary!(__tmp_51 = 0_f32)),
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub struct W_235 {
    pub v: std_mutex,
}
impl W_235 {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_mutex::constructor_1(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct W_237 {
    pub v: std_thread,
}
impl W_237 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_237>) {
        let _a0 = _a0.as_ptr() as *mut W_237;
        std_thread::constructor_4(&raw mut (*this).v, RvalueRef::bind(&mut (*_a0).v));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_237 {
    fn default() -> Self {
        unsafe {
            W_237 {
                v: <std_thread>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct W_239 {
    pub v: std_future_int_,
}
impl W_239 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_239>) {
        let _a0 = _a0.as_ptr() as *mut W_239;
        std_future_int_::constructor_3(&raw mut (*this).v, RvalueRef::bind(&mut (*_a0).v));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_239 {
    fn default() -> Self {
        unsafe {
            W_239 {
                v: <std_future_int_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct W_241 {
    pub v: std_promise_int_,
}
impl W_241 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_241>) {
        let _a0 = _a0.as_ptr() as *mut W_241;
        std_promise_int_::constructor_2(&raw mut (*this).v, RvalueRef::bind(&mut (*_a0).v));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_promise_int_::constructor_1(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct W_243 {
    pub v: std_optional_std_vector_int__std_allocator_int___,
}
impl W_243 {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<W_243>>) {
        let _a0 = _a0.as_ptr() as *const W_243;
        std_optional_std_vector_int__std_allocator_int___::constructor_4(
            &raw mut (*this).v,
            LvalueRef::bind(&(*_a0).v),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_243>) {
        let _a0 = _a0.as_ptr() as *mut W_243;
        std_optional_std_vector_int__std_allocator_int___::constructor_5(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_optional_std_vector_int__std_allocator_int___::constructor_1(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct W_245 {
    pub v: Small,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Trivial)]
pub struct W_247 {
    pub v: [libc::c_char; 3],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct W_249 {
    pub v: std_unique_ptr_int__std_function_void__int_ptr___,
}
impl W_249 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<W_249>) {
        let _a0 = _a0.as_ptr() as *mut W_249;
        std_unique_ptr_int__std_function_void__int_ptr___::constructor_6(
            &raw mut (*this).v,
            RvalueRef::bind(&mut (*_a0).v),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_int__std_function_void__int_ptr___::construct(&raw mut (*this).v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Small {
    pub a: libc::c_char,
    pub b: i16,
    pub c: i32,
    pub d: f64,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    check_182(c"std::string".as_ptr());
    check_184(c"std::wstring".as_ptr());
    check_186(c"std::vector<int>".as_ptr());
    check_188(c"std::vector<bool>".as_ptr());
    check_190(c"std::function<void()>".as_ptr());
    check_192(c"std::shared_ptr<int>".as_ptr());
    check_194(c"std::weak_ptr<int>".as_ptr());
    check_196(c"std::unique_ptr<int>".as_ptr());
    check_198(c"std::map<int, int>".as_ptr());
    check_200(c"std::set<int>".as_ptr());
    check_202(c"std::unordered_map<int, int>".as_ptr());
    check_204(c"std::optional<int>".as_ptr());
    check_206(c"std::optional<std::string>".as_ptr());
    check_208(c"std::optional<double>".as_ptr());
    check_210(c"std::optional<char>".as_ptr());
    check_212(c"std::variant<int, std::string>".as_ptr());
    check_214(c"std::variant<char, short>".as_ptr());
    check_216(c"std::pair<char, int>".as_ptr());
    check_218(c"std::pair<int, std::string>".as_ptr());
    check_220(c"std::tuple<char, int, char>".as_ptr());
    check_222(c"std::tuple<std::string, int>".as_ptr());
    check_224(c"std::deque<int>".as_ptr());
    check_226(c"std::list<int>".as_ptr());
    check_228(c"std::any".as_ptr());
    check_230(c"std::string_view".as_ptr());
    check_232(c"std::complex<float>".as_ptr());
    check_234(c"std::mutex".as_ptr());
    check_236(c"std::thread".as_ptr());
    check_238(c"std::future<int>".as_ptr());
    check_240(c"std::promise<int>".as_ptr());
    check_242(c"std::optional<std::vector<int>>".as_ptr());
    check_244(c"Small".as_ptr());
    check_246(c"std::array<char, 3>".as_ptr());
    check_248(c"std::unique_ptr<int, std::function<void(int *)>>".as_ptr());
    let mut cap: FnPtr<fn() -> f64> = lambda!(
        {
            let x: i32 = 1;
            let y: f64 = 2_f64;
        },
        || -> f64 {
            return (x as f64) + (y);
        }
    );
    let mut sl: [Slot__lambda_at_sizes_of_library_objects_cpp_87_14__; 2] =
        [<Slot__lambda_at_sizes_of_library_objects_cpp_87_14__>::default(); 2];
    Slot__lambda_at_sizes_of_library_objects_cpp_87_14__::make_1_class__lambda_at_sizes_of_library_objects_cpp_87_14__ref ( LvalueRef::bind(&raw mut sl [ ( 0 ) as usize ] ) , LvalueRef ::bind ( & mut cap ) , ) ;
    libc::printf(
        c"%g %d\n".as_ptr() as *const libc::c_char,
        (*((Slot__lambda_at_sizes_of_library_objects_cpp_87_14__::get(LvalueRef::bind(
            &raw mut sl[(0) as usize],
        )))
        .as_ptr() as *mut FnPtr<fn() -> f64>))
            .call(),
        sl[(0) as usize].guard as i32,
    );
    Slot__lambda_at_sizes_of_library_objects_cpp_87_14__::end(LvalueRef::bind(
        &raw mut sl[(0) as usize],
    ));
    let mut k: i32 = 3;
    let mut r: FnPtr<fn() -> i32> = lambda!(
        {
            let k: *mut i32 = &mut k;
        },
        || -> i32 {
            return *k;
        }
    );
    let mut rl: Slot__lambda_at_sizes_of_library_objects_cpp_93_12__ =
        <Slot__lambda_at_sizes_of_library_objects_cpp_93_12__>::default();
    Slot__lambda_at_sizes_of_library_objects_cpp_93_12__::make_1_class__lambda_at_sizes_of_library_objects_cpp_93_12__ref ( LvalueRef::bind(&raw mut rl ) , LvalueRef ::bind ( & mut r ) , ) ;
    libc:: printf ( c"%d %d\n" .as_ptr() as *const libc::c_char ,   ( * ((Slot__lambda_at_sizes_of_library_objects_cpp_93_12__::get ( LvalueRef::bind(&raw mut rl ) , ) ).as_ptr() as *mut FnPtr<fn() -> i32 > ) ) .call ( )   ,     rl . guard as i32     , ) ;
    Slot__lambda_at_sizes_of_library_objects_cpp_93_12__::end(LvalueRef::bind(&raw mut rl));
    0
}
pub unsafe fn make_exception_ptr_70(object: ParameterObject<std_future_error>) -> ExceptionPtr {
    let object = object.as_ptr() as *mut std_future_error;
    match ::libcc2rs::catch::<()>(&["..."], || unsafe {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_future_error =
                    Box::leak(Box::new(<std_future_error>::zero_init()));
                std_future_error::constructor_3(__p, LvalueRef::bind(object));
                __p
            },
            "std::future_error",
            [
                ("St12future_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            return libcc2rs::current_exception();
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn type_info_of_1(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: *mut Node_250 = *libcc2rs::LazyStatic::get(&raw mut first_251);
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
    (*libcc2rs::LazyStatic::get(&raw mut first_251)) = {
        let __p: *mut Node_250 = Box::leak(Box::new(<Node_250>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*libcc2rs::LazyStatic::get(&raw mut first_251));
        };
        __p
    };
    return LvalueRef::bind(&(*(*libcc2rs::LazyStatic::get(&raw mut first_251))).info);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_250 {
    pub info: std_type_info,
    pub next: *mut Node_250,
}
static mut first_251: libcc2rs::LazyStatic<*mut Node_250> =
    libcc2rs::LazyStatic::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn allocator_allocate_252(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_253(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut bool {
    let self_ = self_.as_ptr() as *mut CxxAllocator<bool>;
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_254(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_255(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub unsafe fn allocator_construct_256(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_257(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *const bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_258(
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
pub unsafe fn allocator_construct_259(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *mut bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_260(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_261(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn allocator_operator_EqualEqual_262(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_263(
    _a0: LvalueRef<Const<CxxAllocator<bool>>>,
    _a1: LvalueRef<Const<CxxAllocator<bool>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<bool>;
    return true;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = a.as_ptr() as *const Self;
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
        let a = a.as_ptr() as *mut Self;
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
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(i32, i32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Swappable for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__true_ {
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std___cpp2rust_future_state_int__ {
    __empty: EmptyObject,
}
impl Destructible for std___cpp2rust_union_false__std_basic_string_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__std_basic_string_char__::destroy is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_char__int__char_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_char__int__char_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_char__int__char_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_char__int__char_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_mutex_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_mutex_::move_assign is never defined")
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
    libcc2rs::LazyStatic::get(&raw mut in_place_index_0);
    libcc2rs::LazyStatic::get(&raw mut npos_44);
    libcc2rs::LazyStatic::get(&raw mut trivial__89);
    libcc2rs::LazyStatic::get(&raw mut trivial__92);
    libcc2rs::LazyStatic::get(&raw mut trivial__95);
    libcc2rs::LazyStatic::get(&raw mut trivial__98);
    libcc2rs::LazyStatic::get(&raw mut trivial__101);
    libcc2rs::LazyStatic::get(&raw mut cpp2rust_is_trivial_optional_90);
    libcc2rs::LazyStatic::get(&raw mut cpp2rust_is_trivial_optional_93);
    libcc2rs::LazyStatic::get(&raw mut cpp2rust_is_trivial_optional_96);
    libcc2rs::LazyStatic::get(&raw mut cpp2rust_is_trivial_optional_99);
    libcc2rs::LazyStatic::get(&raw mut cpp2rust_is_trivial_optional_102);
    libcc2rs::LazyStatic::get(&raw mut variant_npos_128);
    libcc2rs::LazyStatic::get(&raw mut __trivial_129);
    libcc2rs::LazyStatic::get(&raw mut __copies_132);
    libcc2rs::LazyStatic::get(&raw mut __moves_135);
    libcc2rs::LazyStatic::get(&raw mut __copy_assigns_138);
    libcc2rs::LazyStatic::get(&raw mut __move_assigns_141);
    libcc2rs::LazyStatic::get(&raw mut __trivial_148);
    libcc2rs::LazyStatic::get(&raw mut __copies_151);
    libcc2rs::LazyStatic::get(&raw mut __moves_154);
    libcc2rs::LazyStatic::get(&raw mut __copy_assigns_157);
    libcc2rs::LazyStatic::get(&raw mut __move_assigns_160);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_moves_into_variant_163);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_moves_into_variant_165);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_is_made_first_167);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_is_made_first_171);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_is_trivial_alternative_131);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_is_trivial_alternative_130);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_is_trivial_alternative_150);
    libcc2rs::LazyStatic::get(&raw mut __cpp2rust_is_trivial_alternative_149);
}
