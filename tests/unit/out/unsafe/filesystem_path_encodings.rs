#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut __is_ratio_v_0: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_1: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __is_ratio_v_2: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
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
pub static mut in_place_index_3: std::cell::LazyCell<std_in_place_index_t_0_> =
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
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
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
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).data_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    unsafe fn __length(mut chars: *const u16) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: u16 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_0 = 0_u16);
                char_traits_eq_7(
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
    unsafe fn __length(mut chars: *const u32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_1: u32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_1 = 0_u32);
                char_traits_eq_9(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_1),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( chars ) , ) ;
    }
}
pub static mut npos_10: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_11 = usize;
pub const anon_11___local: anon_11 = 3;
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
        return if ((*this).capacity_) > (anon_11___local as usize) {
            (*this).capacity_
        } else {
            anon_11___local as usize
        };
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
            temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_2 = 0_i32);
                char_traits_eq_12(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_2),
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
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if   ( n ) > ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_11___local as usize))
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
pub static mut npos_13: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_14 = usize;
pub const anon_14___local: anon_14 = 7;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u16>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let other = other.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(Default::default());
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
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn to_std_basic_string_view_char16_t__std_char_traits_char16_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char16_t__std_char_traits_char16_t__ {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return {
            let mut __v: std_basic_string_view_char16_t__std_char_traits_char16_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_3(&raw mut __v, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return if ((*this).capacity_) > (anon_14___local as usize) {
            (*this).capacity_
        } else {
            anon_14___local as usize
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
                (0..(n).wrapping_add(1_usize))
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
        if   ( n ) > ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if (   ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) )   ) && (   ( n ) > (   anon_14___local as usize   )   ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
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
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_15: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_16 = usize;
pub const anon_16___local: anon_16 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u32);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const u32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn to_std_basic_string_view_char32_t__std_char_traits_char32_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char32_t__std_char_traits_char32_t__ {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return {
            let mut __v: std_basic_string_view_char32_t__std_char_traits_char32_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_3(&raw mut __v, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return if ((*this).capacity_) > (anon_16___local as usize) {
            (*this).capacity_
        } else {
            anon_16___local as usize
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
                (0..(n).wrapping_add(1_usize))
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
        if   ( n ) > ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if (   ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) )   ) && (   ( n ) > (   anon_16___local as usize   )   ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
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
            LvalueRef::bind((generic_category_18()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_18()).as_ptr() as *const std_error_category),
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
            LvalueRef::bind((system_category_19()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_19()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn make_error_code_20(mut e: std_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            e as i32,
            LvalueRef::bind((generic_category_18()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
pub unsafe fn operator_eq_21(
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
            temporary!(__tmp_3: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_3 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_21(LvalueRef::bind(&mut __tmp_3), LvalueRef::bind(condition))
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
            let mut __tmp_4 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_4,
                (0..).take_while(|&i| *(__tmp_4).add(i) != 0).count() + 1,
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
            let mut __tmp_5 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_5,
                (0..).take_while(|&i| *(__tmp_5).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_18()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_18() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_22);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_22)).__base);
}
pub unsafe fn system_category_19() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_23);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_23)).__base);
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
            temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_6,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_6,)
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
            temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_7 = {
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
                                __tmp_8,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_8,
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
            temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_9 = std::slice::from_raw_parts(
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
            temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_10 = std::slice::from_raw_parts(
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
static mut category_22: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_22),
                ))
            });
            __static
        }
    });
static mut category_23: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_23),
                ))
            });
            __static
        }
    });
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_12_1(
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
#[derive(CppRecord)]
pub struct std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pointer_: *const std_filesystem_filesystem_error___state,
    block_: *mut std___control_block,
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_9(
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
            temporary!(__tmp_11: std_shared_ptr_const_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_11, std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_9(&raw mut __tmp_11, LvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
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
        (&raw mut (*this).block_).write(std_shared_ptr_std_filesystem_filesystem_error___state_::__new_block_39_struct_std_filesystem_filesystem_error___state ( p , FalseType , ) );
        std_shared_ptr_std_filesystem_filesystem_error___state_::__share_this_43_struct_std_filesystem_filesystem_error___state ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_filesystem_filesystem_error___state_ {
    pointer_: *mut std_filesystem_filesystem_error___state,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn __new_block_39_struct_std_filesystem_filesystem_error___state(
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
    unsafe fn __share_42_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std_filesystem_filesystem_error___state,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
    }
    unsafe fn __share_this_43_struct_std_filesystem_filesystem_error___state(
        this: LvalueRef<Self>,
        mut p: *mut std_filesystem_filesystem_error___state,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
        std_shared_ptr_std_filesystem_filesystem_error___state_::__share_42_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
        std___control_block::release((*this).block_);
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {}
pub unsafe fn make_shared_24(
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
pub unsafe fn make_shared_25(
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
pub unsafe fn make_shared_26(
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
pub static mut preferred_separator_27: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { '/' as libc::c_char });
pub type std_filesystem_path_format = u8;
pub const std_filesystem_path_format_native_format: std_filesystem_path_format = 0;
pub const std_filesystem_path_format_generic_format: std_filesystem_path_format = 1;
pub const std_filesystem_path_format_auto_format: std_filesystem_path_format = 2;
pub unsafe fn operator_div_28(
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
pub unsafe fn operator_eq_29(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        == (0);
}
pub unsafe fn operator_ne_30(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        != (0);
}
pub unsafe fn operator_lt_31(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        < (0);
}
pub unsafe fn operator_le_32(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        <= (0);
}
pub unsafe fn operator_gt_33(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        > (0);
}
pub unsafe fn operator_ge_34(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        >= (0);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct std_filesystem_path {
    pathname_: Vec<libc::c_char>,
}
impl std_filesystem_path {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).pathname_).write(vec![0]);
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_filesystem_path>) {
        let other = other.as_ptr() as *mut std_filesystem_path;
        (&raw mut (*this).pathname_).write(std::mem::replace(&mut (*other).pathname_, vec![0]));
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
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).pathname_).write((*s).clone());
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut s: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_12: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_12 = CxxAllocator::zero_init());
                basic_string_construct_35(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&s),
                    LvalueRef::bind(&mut __tmp_12),
                )
            }
        };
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
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        mut s: *const i32,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_14: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_13: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_13, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_13, s , LvalueRef::bind(temporary!(__tmp_14 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_13),
                )
            }
        };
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
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut s: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_16: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_15: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_15, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_14_3(&raw mut __tmp_15, LvalueRef::bind(& s ), LvalueRef::bind(temporary!(__tmp_16 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_15),
                )
            }
        };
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
    }
    pub unsafe fn constructor_13(
        this: *mut Self,
        mut s: std_basic_string_view_char16_t__std_char_traits_char16_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        (&raw mut (*this).pathname_).write(vec![0]);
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
            temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (*this).pathname_ = std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_17,
                        std_filesystem_path::__cpp2rust_encode(
                            &raw mut __tmp_17,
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
    }
    pub unsafe fn constructor_16(
        this: *mut Self,
        mut s: std_basic_string_view_char32_t__std_char_traits_char32_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_19: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_18: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_18, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(&raw mut __tmp_18, std_basic_string_view_char32_t__std_char_traits_char32_t__::begin ( LvalueRef::bind(&raw const s ) , ) , std_basic_string_view_char32_t__std_char_traits_char32_t__::end ( LvalueRef::bind(&raw const s ) , ) , LvalueRef::bind(temporary!(__tmp_19 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_18),
                )
            }
        };
    }
    pub unsafe fn operator_assign_20(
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
    pub unsafe fn operator_assign_21(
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
    pub unsafe fn operator_assign_22(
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
    pub unsafe fn assign_23(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_20(
                LvalueRef::bind(&raw mut (*this)),
                RvalueRef::bind(s),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn assign_24(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_21(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(s),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn assign_25(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_22(LvalueRef::bind(&raw mut (*this)), s))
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
    pub unsafe fn operator_add_assign_30(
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
    pub unsafe fn operator_add_assign_31(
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
    pub unsafe fn operator_add_assign_32(
        this: LvalueRef<Self>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        basic_string_operator_PlusEqual_36(
            LvalueRef::bind(&mut (*this).pathname_),
            LvalueRef::bind(&s),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_33(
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
    pub unsafe fn operator_add_assign_34(
        this: LvalueRef<Self>,
        mut c: libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let mut __tmp_20 = { c };
            ((*this).pathname_).pop();
            ((*this).pathname_).push(__tmp_20);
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
            &mut (*((std_filesystem_path::operator_add_assign_30(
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
            let mut __tmp_21 =
                { std_filesystem_path::filename_position(LvalueRef::bind((this).cast_const())) };
            ((*this).pathname_).replace_chars(__tmp_21, usize::MAX, &[]);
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
            {
                ((*this).pathname_).replace_chars(position, usize::MAX, &[]);
            };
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
        let this = this.as_ptr() as *mut std_filesystem_path;
        let other = other.as_ptr() as *mut std_filesystem_path;
        {
            let _self_: *mut Vec<libc::c_char> = &mut (*this).pathname_;
            let _other: *mut Vec<libc::c_char> = &mut (*other).pathname_;
            basic_string_swap_37(LvalueRef::bind(_self_), LvalueRef::bind(_other))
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
            temporary!(__tmp_22: std_filesystem_path = ZeroInitialization::zero_init());
            std::mem::replace(
                &mut (*(temporary!(
                    __tmp_22,
                    std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_22,)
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
            temporary!(__tmp_23: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::wstring(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_23,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_23,)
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
            temporary!(__tmp_24: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            let __range2 : *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = temporary!(__tmp_24, std_filesystem_path::wstring ( LvalueRef::bind(this ) , &raw mut __tmp_24 , ) ) ;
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
            temporary!(__tmp_25: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::u16string(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_25,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_25,)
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
            temporary!(__tmp_26: CxxAllocator<u32> = ZeroInitialization::zero_init());
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_12_1(__return, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const wide ) , ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const wide ) , ) , LvalueRef::bind(temporary!(__tmp_26 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn generic_u32string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_27: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::u32string(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_27,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_27,)
                    ))),
                ),
                __return,
            )
        };
        return;
    }
    pub unsafe fn u8string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn generic_u8string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write({
            temporary!(__tmp_28: std_filesystem_path = ZeroInitialization::zero_init());
            std::mem::replace(
                &mut (*(temporary!(
                    __tmp_28,
                    std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_28,)
                )))
                .pathname_,
                vec![0],
            )
        });
        return;
    }
    pub unsafe fn compare_59(
        this: LvalueRef<Const<Self>>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        return {
            temporary!(__tmp_29: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_29,
                    std_filesystem_path::constructor_5(
                        &raw mut __tmp_29,
                        LvalueRef::bind(s),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_29),
                )
            }
        };
    }
    pub unsafe fn compare_60(
        this: LvalueRef<Const<Self>>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_30: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_30,
                    std_filesystem_path::constructor_6(
                        &raw mut __tmp_30,
                        s,
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_30),
                )
            }
        };
    }
    pub unsafe fn compare_61(this: LvalueRef<Const<Self>>, mut s: *const libc::c_char) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_31: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_31,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_31,
                        s,
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_31),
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
            temporary!(__tmp_32: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_32 = {
                        let mut __tmp_33 =
                            { std_filesystem_path::relative_position(LvalueRef::bind(this)) };
                        let __range = (__tmp_33)
                            ..::std::cmp::min(
                                (__tmp_33).saturating_add(usize::MAX),
                                ((*this).pathname_).len() - 1,
                            );
                        let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                )),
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
            temporary!(__tmp_34: Vec<libc::c_char> = ZeroInitialization::zero_init());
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
                        __tmp_34 = {
                            let __range = (0_usize)
                                ..::std::cmp::min(
                                    (0_usize).saturating_add(end),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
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
            temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_35 = {
                        let mut __tmp_36 =
                            { std_filesystem_path::filename_position(LvalueRef::bind(this)) };
                        let __range = (__tmp_36)
                            ..::std::cmp::min(
                                (__tmp_36).saturating_add(usize::MAX),
                                ((*this).pathname_).len() - 1,
                            );
                        let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                )),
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
            temporary!(__tmp_37: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_37 = if (end) == (usize::MAX) {
                        {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    } else {
                        {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add((end).wrapping_sub(start)),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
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
            temporary!(__tmp_38: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if (start) == (usize::MAX) {
                std_filesystem_path::constructor_1(__return);
            } else {
                std_filesystem_path::constructor_4(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_38 = {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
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
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_39: std_filesystem_path = ZeroInitialization::zero_init());
            !(std_filesystem_path::empty(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_39,
                    std_filesystem_path::parent_path(LvalueRef::bind(this), &raw mut __tmp_39,)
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
                        let mut __tmp_40 = { (&(*this)).pathname_[i] };
                        (result).pop();
                        (result).push(__tmp_40);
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
pub unsafe fn operator_eq_38(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path_iterator;
    let b = b.as_ptr() as *const std_filesystem_path_iterator;
    return (((*a).path_) == ((*b).path_)) && (((*a).position_) == ((*b).position_));
}
pub unsafe fn operator_ne_39(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path_iterator;
    let b = b.as_ptr() as *const std_filesystem_path_iterator;
    return !({
        let _a: *const std_filesystem_path_iterator = a;
        operator_eq_38(LvalueRef::bind(_a), LvalueRef::bind(b))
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
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut p: *const std_filesystem_path,
        mut position: usize,
    ) {
        (&raw mut (*this).path_).write(p);
        (&raw mut (*this).position_).write(position);
        std_filesystem_path::constructor_1(&raw mut (*this).element_);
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
            std_filesystem_path::operator_assign_22(
                LvalueRef::bind(&raw mut (*this).element_),
                c"/".as_ptr(),
            );
        } else {
            let mut end: usize = (*s).find_chars(&['/' as libc::c_char], (*this).position_);
            if (end) == (usize::MAX) {
                end = (*s).len() - 1;
            }
            {
                temporary!(__tmp_41: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_41 = {
                            let mut __tmp_42 = { (*this).position_ };
                            let __range = (__tmp_42)
                                ..::std::cmp::min(
                                    (__tmp_42)
                                        .saturating_add((end).wrapping_sub((*this).position_)),
                                    (*s).len() - 1,
                                );
                            let mut __tmp1 = (&(*s))[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    );
                    std_filesystem_path::operator_assign_20(
                        LvalueRef::bind(&raw mut (*this).element_),
                        RvalueRef::bind(&mut __tmp_41),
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
    pub unsafe fn compare_58(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> i32 {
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
            operator_ne_39(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_39(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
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
            operator_ne_39(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        } {
            1
        } else {
            if {
                let _a: *const std_filesystem_path_iterator = &b;
                operator_ne_39(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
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
                temporary!(__tmp_43: std_filesystem_path_iterator = ZeroInitialization::zero_init());
                {
                    let _a: *const std_filesystem_path_iterator = &it;
                    temporary!(
                        __tmp_43,
                        std_filesystem_path::end(LvalueRef::bind(this), &raw mut __tmp_43,)
                    );
                    operator_ne_39(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_43))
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
                    } else if (*name) != {
                        std::slice::from_raw_parts(
                            c"..".as_ptr(),
                            (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    } {
                        CxxVector::push_back(
                            (&mut names).bind_lvalue(),
                            (name).bind_lvalue_const(),
                        );
                        is_directory = false;
                    } else if (!((names).empty()))
                        && ((*(names).back()) != {
                            std::slice::from_raw_parts(
                                c"..".as_ptr(),
                                (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        })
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
            let mut __tmp_44 = {
                if absolute {
                    c"/".as_ptr()
                } else {
                    c"".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_44,
                (0..).take_while(|&i| *(__tmp_44).add(i) != 0).count() + 1,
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
            && ((*(names).back()) != {
                std::slice::from_raw_parts(
                    c"..".as_ptr(),
                    (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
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
            operator_ne_39(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_39(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) && ({
            let _a: *const std_filesystem_path =
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const a)))
                    .as_ptr() as *const std_filesystem_path));
            let _b: *const std_filesystem_path =
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const b)))
                    .as_ptr() as *const std_filesystem_path));
            operator_eq_29(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        if ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_eq_38(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_eq_38(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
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
            operator_ne_39(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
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
                )))) && ((*((std_filesystem_path::native(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))
                .as_ptr() as *const Vec<libc::c_char>))
                    != {
                        std::slice::from_raw_parts(
                            c".".as_ptr(),
                            (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    })
                {
                    depth.prefix_inc();
                }
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        if ((depth) == (0))
            && (({
                let _a: *const std_filesystem_path_iterator = &a;
                operator_eq_38(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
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
                        temporary!(__tmp_45: std_filesystem_path = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_45,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_45,
                                    c"..".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std_filesystem_path::operator_div_assign(
                                LvalueRef::bind(&raw mut (*result)),
                                LvalueRef::bind(&mut __tmp_45),
                            )
                        }
                    };
                }
                depth.prefix_dec();
            }
            'loop_: while {
                let _a: *const std_filesystem_path_iterator = &a;
                operator_ne_39(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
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
pub unsafe fn u8path_40(__return: *mut std_filesystem_path, source: *const [libc::c_char; 4]) {
    std_filesystem_path::constructor_7(
        __return,
        (*source).as_ptr(),
        std_filesystem_path_format_auto_format,
    );
    return;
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
        (&raw mut (*this).path2).write((*p2).clone());
        (&raw mut (*this).what).write((*text).clone());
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
        std_filesystem_path::constructor_3(
            &raw mut (*this).path2,
            RvalueRef::bind(&mut (*_a0).path2),
        );
        (&raw mut (*this).what).write(std::mem::replace(&mut (*_a0).what, vec![0]));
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
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_47: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(__tmp_48: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(__tmp_51: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_49: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_46: std_shared_ptr_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                &raw mut (*this).state_,
                RvalueRef::bind(temporary!(__tmp_46, {
                    temporary!(
                        __tmp_47,
                        std_filesystem_path::constructor_1(&raw mut __tmp_47)
                    );
                    temporary!(
                        __tmp_48,
                        std_filesystem_path::constructor_1(&raw mut __tmp_48)
                    );
                    temporary!(
                        __tmp_49 = match (
                            temporary!(
                                __tmp_51 = std::slice::from_raw_parts(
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
                            (__tmp_50, mut __tmp_52) => {
                                {
                                    let mut __tmp2 = std::mem::replace(&mut (*__tmp_50), vec![0]);
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        __tmp_52,
                                        (0..).position(|i| *(__tmp_52).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                }
                            }
                        }
                    );
                    make_shared_24(
                        &raw mut __tmp_46,
                        RvalueRef::bind(&mut __tmp_47),
                        RvalueRef::bind(&mut __tmp_48),
                        RvalueRef::bind(&mut __tmp_49),
                    )
                })),
            )
        };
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
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_54: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(__tmp_57: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_55: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_53: std_shared_ptr_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                &raw mut (*this).state_,
                RvalueRef::bind(temporary!(__tmp_53, {
                    let _args_0: *const std_filesystem_path = p1;
                    temporary!(
                        __tmp_54,
                        std_filesystem_path::constructor_1(&raw mut __tmp_54)
                    );
                    temporary!(
                        __tmp_55 = {
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = match (
                                        temporary!(
                                            __tmp_57 = std::slice::from_raw_parts(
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
                                        (__tmp_56, mut __tmp_58) => {
                                            let mut __tmp2 =
                                                std::mem::replace(&mut (*__tmp_56), vec![0]);
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                __tmp_58,
                                                (0..)
                                                    .position(|i| *(__tmp_58).add(i) == 0)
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
                    make_shared_25(
                        &raw mut __tmp_53,
                        LvalueRef::bind(_args_0),
                        RvalueRef::bind(&mut __tmp_54),
                        RvalueRef::bind(&mut __tmp_55),
                    )
                })),
            )
        };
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
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_62: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_60: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_59: std_shared_ptr_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                &raw mut (*this).state_,
                RvalueRef::bind(temporary!(__tmp_59, {
                    let _args_0: *const std_filesystem_path = p1;
                    let _args_1: *const std_filesystem_path = p2;
                    temporary!(
                        __tmp_60 = {
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __s = {
                                            let mut __tmp2 = match (
                                                temporary!(
                                                    __tmp_62 = std::slice::from_raw_parts(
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
                                                (__tmp_61, mut __tmp_63) => {
                                                    let mut __tmp2 = std::mem::replace(
                                                        &mut (*__tmp_61),
                                                        vec![0],
                                                    );
                                                    __tmp2.pop();
                                                    __tmp2.extend_from_slice(
                                                        ::std::slice::from_raw_parts(
                                                            __tmp_63,
                                                            (0..)
                                                                .position(|i| {
                                                                    *(__tmp_63).add(i) == 0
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
                    make_shared_26(
                        &raw mut __tmp_59,
                        LvalueRef::bind(_args_0),
                        LvalueRef::bind(_args_1),
                        RvalueRef::bind(&mut __tmp_60),
                    )
                })),
            )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std_filesystem_filesystem_error>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_filesystem_filesystem_error;
        std_system_error::constructor_8(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_9(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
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
                    temporary!(__tmp_64: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_filesystem_filesystem_error =
                                Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                            std_filesystem_filesystem_error::constructor_1(
                                __p,
                                LvalueRef::bind(temporary!(
                                    __tmp_64 = std::slice::from_raw_parts(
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
                                make_error_code_20(std_errc_illegal_byte_sequence),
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
pub unsafe fn encodings_41() {
    object!(p, std_filesystem_path, |p| u8path_40(
        p,
        &std::mem::transmute(*b"a/b\0"),
    ));
    {
        temporary!(__tmp_65: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        temporary!(__tmp_66: std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu %zu\n".as_ptr() as *const libc::c_char,
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::size(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_65,
                        std_filesystem_path::u16string(
                            LvalueRef::bind(&raw const p),
                            &raw mut __tmp_65,
                        )
                    ))),
                ),
            ),
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::size(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_66,
                        std_filesystem_path::u32string(
                            LvalueRef::bind(&raw const p),
                            &raw mut __tmp_66,
                        )
                    ))),
                ),
            ),
        )
    };
    {
        temporary!(__tmp_67: Vec<libc::c_char> = ZeroInitialization::zero_init());
        libc::printf(
            c"%s\n".as_ptr() as *const libc::c_char,
            (*temporary!(
                __tmp_67,
                std_filesystem_path::generic_string(
                    LvalueRef::bind(&raw const p),
                    &raw mut __tmp_67,
                )
            ))
            .as_ptr(),
        )
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    encodings_41();
    0
}
pub unsafe fn basic_string_swap_37(
    self_: LvalueRef<Vec<libc::c_char>>,
    other: LvalueRef<Vec<libc::c_char>>,
) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *mut Vec<libc::c_char>;
    swap((self_).bind_lvalue(), (other).bind_lvalue());
}
pub unsafe fn basic_string_construct_35(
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
pub unsafe fn basic_string_operator_PlusEqual_36(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    return LvalueRef::bind({
        let mut __tmp_68 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_69 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts(__tmp_68, __tmp_69).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn char_traits_eq_7(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.as_ptr() as *const u16;
    let b = b.as_ptr() as *const u16;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_eq_9(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.as_ptr() as *const u32;
    let b = b.as_ptr() as *const u32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_12(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_filesystem_path::constructor_3(__return, RvalueRef::bind(args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std_filesystem_filesystem_error___state_ {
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
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_0);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_1);
    std::cell::LazyCell::force(&*&raw const __is_ratio_v_2);
    std::cell::LazyCell::force(&*&raw const in_place_index_3);
    std::cell::LazyCell::force(&*&raw const npos_10);
    std::cell::LazyCell::force(&*&raw const npos_13);
    std::cell::LazyCell::force(&*&raw const npos_15);
    std::cell::LazyCell::force(&*&raw const preferred_separator_27);
}
